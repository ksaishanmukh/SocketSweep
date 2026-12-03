//! `time`: full scans of the phone's storage, timed from the host, and
//! optionally one folder opened mid-scan to time the answer. This is the
//! tool for the cold click (first run after a reboot): the phone is the
//! test bench, so there is no baseline mode to compare against.

mod once;
mod report;

use std::time::Duration;

use socketsweep_host_core::Client;
use socketsweep_wire::ScanOpts;

pub use once::run_once;
pub use report::{ClickRecord, Median, Report, RunRecord};

/// A folder to open at a time after `StartScan`.
#[derive(Debug, Clone)]
pub struct Open {
    /// Absolute, or relative to the scan root.
    pub path: Vec<u8>,
    pub at: Duration,
}

impl Open {
    pub fn display(&self) -> String {
        String::from_utf8_lossy(&self.path).into_owned()
    }
}

/// How to run `time`.
#[derive(Debug, Clone)]
pub struct Config {
    /// The scan root on the phone.
    pub root: Vec<u8>,
    pub workers: Option<u8>,
    pub runs: usize,
    pub open: Option<Open>,
    /// Longest one scan may take.
    pub timeout: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            root: b"/sdcard".to_vec(),
            workers: None,
            runs: 3,
            open: None,
            timeout: Duration::from_secs(600),
        }
    }
}

/// Run `cfg.runs` full scans on `client`. `log` gets one line per scan.
pub fn run(
    client: &Client,
    device: &str,
    cfg: &Config,
    log: &mut dyn FnMut(&str),
) -> Result<Report, String> {
    let opts = ScanOpts {
        workers: cfg.workers,
    };
    let mut report = Report {
        device: device.to_string(),
        daemon_build: client.welcome().daemon_build.clone(),
        root: String::from_utf8_lossy(&cfg.root).into_owned(),
        workers: cfg.workers,
        runs: Vec::with_capacity(cfg.runs),
        median: Median::of(&[]),
    };
    log(&report.header());
    for i in 1..=cfg.runs {
        let r = run_once(client, &cfg.root, &opts, cfg.open.as_ref(), cfg.timeout)?;
        log(&r.text(i));
        report.runs.push(r);
    }
    report.median = Median::of(&report.runs);
    log(&report.median_line());
    Ok(report)
}
