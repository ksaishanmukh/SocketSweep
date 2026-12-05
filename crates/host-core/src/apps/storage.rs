//! What the phone said each app occupies in its own storage.

use std::collections::HashMap;

use socketsweep_gui_contract::AppStatsStatus;
use socketsweep_wire::apps::AppStats;

/// Per-package internal storage, fetched once per scan.
#[derive(Debug, Clone)]
pub struct AppStorage {
    status: AppStatsStatus,
    stats: HashMap<String, AppStats>,
}

impl Default for AppStorage {
    /// Nothing asked yet.
    fn default() -> Self {
        AppStorage {
            status: AppStatsStatus::Pending,
            stats: HashMap::new(),
        }
    }
}

impl AppStorage {
    /// The phone listed `apps` packages and gave figures for `stats` of them.
    /// None at all from a non-empty list means the helper was refused, not
    /// that every app is empty.
    pub fn answered(apps: usize, stats: HashMap<String, AppStats>) -> Self {
        let status = if apps > 0 && stats.is_empty() {
            AppStatsStatus::Denied
        } else {
            AppStatsStatus::Ready
        };
        AppStorage { status, stats }
    }

    /// The helper could not be asked.
    pub fn unavailable() -> Self {
        AppStorage {
            status: AppStatsStatus::Unavailable,
            stats: HashMap::new(),
        }
    }

    pub fn status(&self) -> AppStatsStatus {
        self.status
    }

    pub fn get(&self, package: &str) -> Option<AppStats> {
        self.stats.get(package).copied()
    }

    /// Every package the phone gave figures for.
    pub fn packages(&self) -> impl Iterator<Item = &str> {
        self.stats.keys().map(String::as_str)
    }
}
