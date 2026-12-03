//! How a scan is run, and the daemon's limits.

use serde::{Deserialize, Serialize};

/// How a scan is run. [`Default`] is what the host normally sends. Every
/// scheduling detail is the daemon's own: the host only picks the worker
/// count.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanOpts {
    /// Worker threads. `None` uses the daemon's default, `clamp(2 × cores,
    /// 4, 8)`.
    pub workers: Option<u8>,
}

/// The daemon's limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Most workers [`ScanOpts::workers`] may ask for.
    pub max_workers: u8,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { max_workers: 16 }
    }
}
