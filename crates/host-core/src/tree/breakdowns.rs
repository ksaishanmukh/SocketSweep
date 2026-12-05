//! Storage broken down by content category and by app package.

use std::collections::HashMap;

use socketsweep_gui_contract::{
    AppUsage, Category, CategoryUsage, InternalUsage, NodeId, Size, SizeMetric,
};
use socketsweep_wire::apps::AppStats;
use socketsweep_wire::ROOT_DIR;

use super::apps::add_size;
use super::{metric, Tree};

impl Tree {
    /// Bytes per category over the whole tree, largest first by `by`, empty
    /// ones left out. Folders' own sizes count as [`Category::Other`].
    pub fn categories(&self, by: SizeMetric) -> Vec<CategoryUsage> {
        let Some(Some(root)) = self.dirs.get(ROOT_DIR as usize) else {
            return Vec::new();
        };
        let mut out: Vec<CategoryUsage> = Category::ALL
            .iter()
            .map(|c| CategoryUsage {
                category: *c,
                size: root.cats[c.index()],
            })
            .filter(|u| metric(u.size, by) > 0)
            .collect();
        out.sort_by(|a, b| {
            metric(b.size, by)
                .cmp(&metric(a.size, by))
                .then_with(|| a.category.index().cmp(&b.category.index()))
        });
        out
    }

    /// Storage per app package, largest first: its folders on shared storage
    /// plus, once the phone has said, its internal storage. An app with no
    /// folders is listed too, when the phone gave figures for it.
    pub fn app_breakdown(&self, limit: u32, by: SizeMetric) -> Vec<AppUsage> {
        let mut shared: HashMap<&str, Shared> = HashMap::new();
        for (package, id) in self.app_folders() {
            shared.entry(package).or_default().add(self, id, by);
        }
        for package in self.app_storage.packages() {
            shared.entry(package).or_default();
        }
        let mut rows: Vec<AppUsage> = shared
            .into_iter()
            .map(|(package, shared)| self.app_usage(package, &shared))
            .filter(|usage| metric(usage.size, by) > 0)
            .collect();
        rows.sort_by(|a, b| {
            metric(b.size, by)
                .cmp(&metric(a.size, by))
                .then_with(|| a.package.cmp(&b.package))
        });
        rows.truncate(limit as usize);
        rows
    }

    fn app_usage(&self, package: &str, shared: &Shared) -> AppUsage {
        let tag = self.apps.tag(package);
        let internal = self
            .app_storage
            .get(package)
            .map(|stats| shared.without_overlap(stats));
        let size = internal.map_or(shared.size, |i| {
            // Internal figures are allocated bytes: both measures agree.
            let bytes = i.app.saturating_add(i.data).saturating_add(i.cache);
            add_size(
                shared.size,
                Size {
                    apparent: bytes,
                    disk: bytes,
                },
            )
        });
        AppUsage {
            package: tag.package,
            label: tag.label,
            installed: tag.installed,
            has_icon: tag.has_icon,
            size,
            files: shared.files,
            node: shared.largest.map(|(id, _)| self.node_ref(id)),
            folders: shared.size,
            internal,
        }
    }
}

/// What one package owns on shared storage.
#[derive(Default)]
struct Shared {
    size: Size,
    files: u32,
    /// The largest folder and its size by the requested metric.
    largest: Option<(NodeId, u64)>,
    /// Disk bytes in `Android/data/<pkg>`, and of those in its `cache`.
    data: u64,
    data_cache: u64,
    /// Disk bytes in `Android/obb/<pkg>`.
    obb: u64,
}

impl Shared {
    fn add(&mut self, tree: &Tree, id: NodeId, by: SizeMetric) {
        let n = &tree.nodes[id as usize];
        let size = n.size();
        self.size = add_size(self.size, size);
        self.files += n.sub.files;
        if self.largest.is_none_or(|(_, best)| metric(size, by) > best) {
            self.largest = Some((id, metric(size, by)));
        }
        match &*tree.nodes[n.parent as usize].name {
            b"data" => {
                self.data += size.disk;
                let cache = tree.child_named(id, b"cache");
                self.data_cache += cache.map_or(0, |c| tree.nodes[c as usize].size().disk);
            }
            b"obb" => self.obb += size.disk,
            _ => {}
        }
    }

    /// The phone counts an app's `Android/data` folder in its data and cache
    /// figures (the folder's own `cache` in the cache one) and `Android/obb`
    /// in the app figure. The tree already has those as folders, so take
    /// them out of the internal figures rather than count them twice.
    fn without_overlap(&self, stats: AppStats) -> InternalUsage {
        InternalUsage {
            app: stats.app.saturating_sub(self.obb),
            data: stats
                .data
                .saturating_sub(self.data.saturating_sub(self.data_cache)),
            cache: stats.cache.saturating_sub(self.data_cache),
        }
    }
}
