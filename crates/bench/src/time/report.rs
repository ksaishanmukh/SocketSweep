//! What `time` records and prints.

use std::fmt::Write;
use std::time::Duration;

use serde::Serialize;

pub(super) fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// The folder opened during a scan, as it went.
#[derive(Debug, Clone, Serialize)]
pub struct ClickRecord {
    pub path: String,
    pub at_ms: f64,
    /// When `Focus` was sent: at `at`, or as soon as the folder was
    /// introduced if it was not yet.
    pub sent_ms: Option<f64>,
    /// From the click to the folder's `SubtreeDone`: 0 if it was final
    /// already.
    pub final_ms: f64,
    pub already_final: bool,
}

/// One full scan.
#[derive(Debug, Clone, Serialize)]
pub struct RunRecord {
    /// From sending `StartScan` to receiving `Finished`.
    pub total_ms: f64,
    /// The daemon's own `Finished.elapsed_ms`.
    pub daemon_ms: u32,
    pub skeleton_ms: Option<f64>,
    pub first_listing_ms: Option<f64>,
    pub files: u32,
    pub dirs: u32,
    pub apparent: u64,
    pub disk: u64,
    pub errors: u32,
    pub click: Option<ClickRecord>,
}

/// Medians over the runs; `None` where no run has the figure.
#[derive(Debug, Clone, Serialize)]
pub struct Median {
    pub total_ms: f64,
    pub skeleton_ms: Option<f64>,
    pub first_listing_ms: Option<f64>,
    pub click_final_ms: Option<f64>,
}

/// Everything `time` produced; also written as JSON.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub device: String,
    pub daemon_build: String,
    pub root: String,
    /// `None`: the daemon's default.
    pub workers: Option<u8>,
    pub runs: Vec<RunRecord>,
    pub median: Median,
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(v[n / 2]),
        _ => Some((v[n / 2 - 1] + v[n / 2]) / 2.0),
    }
}

impl Median {
    pub fn of(runs: &[RunRecord]) -> Median {
        let col = |f: fn(&RunRecord) -> Option<f64>| median(runs.iter().filter_map(f).collect());
        Median {
            total_ms: col(|r| Some(r.total_ms)).unwrap_or(0.0),
            skeleton_ms: col(|r| r.skeleton_ms),
            first_listing_ms: col(|r| r.first_listing_ms),
            click_final_ms: col(|r| r.click.as_ref().map(|c| c.final_ms)),
        }
    }
}

fn opt(v: Option<f64>) -> String {
    v.map_or("-".into(), |v| format!("{v:.0} ms"))
}

fn gib(bytes: u64) -> String {
    format!("{:.2} GiB", bytes as f64 / (1u64 << 30) as f64)
}

impl RunRecord {
    /// One line, and a second for the click.
    pub fn text(&self, run: usize) -> String {
        let mut s = format!(
            "run {run}: total {:.0} ms, skeleton {}, first listing {}, {} files, {} dirs, {} on disk, {} errors",
            self.total_ms,
            opt(self.skeleton_ms),
            opt(self.first_listing_ms),
            self.files,
            self.dirs,
            gib(self.disk),
            self.errors
        );
        if let Some(c) = &self.click {
            let _ = write!(s, "\n       {}: ", c.path);
            match (c.already_final, c.sent_ms) {
                (true, _) => {
                    let _ = write!(s, "already final at the click ({:.0} ms)", c.at_ms);
                }
                (false, sent) => {
                    let _ = write!(
                        s,
                        "final {:.0} ms after the click at {:.0} ms (focus sent at {})",
                        c.final_ms,
                        c.at_ms,
                        opt(sent)
                    );
                }
            }
        }
        s
    }
}

impl Report {
    /// The device, daemon, root and worker count, for the top of the output.
    pub fn header(&self) -> String {
        let workers = self
            .workers
            .map_or("default workers".into(), |w| format!("{w} workers"));
        format!(
            "{}, daemon {}, {}, {workers}",
            self.device, self.daemon_build, self.root
        )
    }

    pub fn median_line(&self) -> String {
        let m = &self.median;
        let mut s = format!(
            "median of {}: total {:.0} ms, skeleton {}, first listing {}",
            self.runs.len(),
            m.total_ms,
            opt(m.skeleton_ms),
            opt(m.first_listing_ms)
        );
        if let Some(c) = m.click_final_ms {
            let _ = write!(s, ", click final {c:.0} ms after the click");
        }
        s
    }
}
