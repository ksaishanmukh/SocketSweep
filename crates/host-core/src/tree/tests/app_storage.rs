//! Apps' internal storage in the overview breakdown.

use std::collections::HashMap;

use socketsweep_gui_contract::{AppStatsStatus, InternalUsage, Size, SizeMetric};
use socketsweep_wire::apps::AppStats;

use super::super::*;
use super::support::*;
use crate::apps::AppStorage;

/// `com.game` has 1024 bytes in `Android/data` plus a 512-byte `cache`
/// inside it, and a 2048-byte file in `Android/obb`.
fn game() -> Tree {
    let mut t = tree();
    apply(
        &mut t,
        &[
            listing(0, vec![dir("Android", 1)]),
            listing(1, vec![dir("data", 2), dir("obb", 3)]),
            listing(2, vec![dir("com.game", 4)]),
            listing(3, vec![dir("com.game", 6)]),
            listing(4, vec![file("save", 1024), dir("cache", 5)]),
            listing(5, vec![file("c", 512)]),
            listing(6, vec![file("assets.obb", 2048)]),
        ],
    );
    t
}

fn stats(app: u64, data: u64, cache: u64) -> AppStats {
    AppStats { app, data, cache }
}

fn storage(listed: usize, entries: &[(&str, AppStats)]) -> AppStorage {
    let map: HashMap<String, AppStats> = entries.iter().map(|(p, s)| (p.to_string(), *s)).collect();
    AppStorage::answered(listed, map)
}

fn bytes(n: u64) -> Size {
    Size {
        apparent: n,
        disk: n,
    }
}

#[test]
fn without_figures_an_app_is_just_its_folders() {
    let t = game();
    assert_eq!(t.app_storage().status(), AppStatsStatus::Pending);
    let apps = t.app_breakdown(10, SizeMetric::Disk);
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].internal, None);
    assert_eq!(apps[0].size, bytes(3584));
    assert_eq!(apps[0].folders, bytes(3584));
}

#[test]
fn internal_storage_is_added_once_what_the_folders_already_hold_is_taken_out() {
    let mut t = game();
    // The phone's data figure holds Android/data apart from its cache, its
    // cache figure holds that cache, and the app figure holds the obb.
    t.set_app_storage(storage(1, &[("com.game", stats(10_000, 5_000, 2_000))]));
    let apps = t.app_breakdown(10, SizeMetric::Disk);
    let game = &apps[0];
    assert_eq!(
        game.internal,
        Some(InternalUsage {
            app: 10_000 - 2048,
            data: 5_000 - 1024,
            cache: 2_000 - 512,
        })
    );
    assert_eq!(game.folders, bytes(3584));
    assert_eq!(game.size, bytes(3584 + 7952 + 3976 + 1488));
    assert_eq!(t.app_storage().status(), AppStatsStatus::Ready);
}

#[test]
fn an_overlap_larger_than_the_figure_never_goes_negative() {
    let mut t = game();
    t.set_app_storage(storage(1, &[("com.game", stats(100, 100, 100))]));
    let internal = t.app_breakdown(10, SizeMetric::Disk)[0].internal.unwrap();
    assert_eq!(
        internal,
        InternalUsage {
            app: 0,
            data: 0,
            cache: 0
        }
    );
}

#[test]
fn an_app_with_only_internal_storage_is_listed_and_ranked_by_its_total() {
    let mut t = game();
    t.set_app_storage(storage(
        2,
        &[
            ("com.game", stats(10_000, 5_000, 2_000)),
            ("com.inside", stats(30_000, 1, 2)),
            ("com.empty", stats(0, 0, 0)),
        ],
    ));
    let apps = t.app_breakdown(10, SizeMetric::Apparent);
    let packages: Vec<_> = apps.iter().map(|a| a.package.as_str()).collect();
    assert_eq!(
        packages,
        ["com.inside", "com.game"],
        "empty ones are left out"
    );
    let inside = &apps[0];
    assert_eq!(inside.node, None);
    assert_eq!(inside.files, 0);
    assert_eq!(inside.folders, Size::default());
    assert_eq!(inside.size, bytes(30_003));
    assert!(apps[1].node.is_some());
    assert_eq!(t.app_breakdown(1, SizeMetric::Apparent).len(), 1);
}

#[test]
fn a_phone_that_gave_nothing_is_denied_and_one_with_no_apps_is_not() {
    assert_eq!(
        storage(5, &[]).status(),
        AppStatsStatus::Denied,
        "apps listed, no figures"
    );
    assert_eq!(storage(0, &[]).status(), AppStatsStatus::Ready);
    assert_eq!(
        AppStorage::unavailable().status(),
        AppStatsStatus::Unavailable
    );

    let mut t = game();
    t.set_app_storage(storage(5, &[]));
    let apps = t.app_breakdown(10, SizeMetric::Disk);
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].internal, None);
}
