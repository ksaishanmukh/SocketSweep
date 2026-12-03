//! One scan of `time`: the click sent on time, the events recorded.

use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use socketsweep_host_core::Client;
use socketsweep_wire::{Outcome, ScanOpts};

use super::report::{ms, ClickRecord};
use super::{Open, RunRecord};
use crate::record::Recorder;

/// Run one full scan of `root` on `client`, opening `open` during it.
pub fn run_once(
    client: &Client,
    root: &[u8],
    opts: &ScanOpts,
    open: Option<&Open>,
    timeout: Duration,
) -> Result<RunRecord, String> {
    let (req, rx) = client
        .start_scan(root.to_vec(), opts.clone())
        .map_err(|e| format!("StartScan: {e}"))?;
    let t0 = Instant::now();
    let mut rec = Recorder::new(t0);
    let mut sent: Option<Duration> = None;
    let deadline = t0 + timeout;
    while !rec.is_done() {
        let now = Instant::now();
        if now >= deadline {
            let _ = client.cancel(req);
            return Err(format!("the scan took longer than {timeout:?}"));
        }
        // Wake when the click is due, if it is still to come.
        let due = open
            .filter(|_| sent.is_none())
            .map_or(deadline, |o| (t0 + o.at).min(deadline));
        let wait = due
            .saturating_duration_since(now)
            .max(Duration::from_millis(1));
        match rx.recv_timeout(wait) {
            Ok(msg) => rec.on_msg(&msg, Instant::now())?,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                return Err(client
                    .closed_reason()
                    .unwrap_or_else(|| "the scan's channel closed".into()))
            }
        }
        if let Some(o) = open.filter(|_| sent.is_none() && !rec.is_done()) {
            sent = send_click(client, req, root, o, &rec)?;
        }
    }
    record(&rec, root, open, sent)
}

/// Focus the folder once its time has come and it is introduced.
fn send_click(
    client: &Client,
    req: u32,
    root: &[u8],
    open: &Open,
    rec: &Recorder,
) -> Result<Option<Duration>, String> {
    let now = rec.elapsed(Instant::now());
    if now < open.at {
        return Ok(None);
    }
    let Some(dir) = rec.lookup(&open.path, root) else {
        return Ok(None);
    };
    client
        .focus(req, dir, 1)
        .map_err(|e| format!("Focus: {e}"))?;
    Ok(Some(rec.elapsed(Instant::now())))
}

fn record(
    rec: &Recorder,
    root: &[u8],
    open: Option<&Open>,
    sent: Option<Duration>,
) -> Result<RunRecord, String> {
    let end = rec.end.expect("done");
    if end.outcome != Outcome::Complete {
        return Err(format!("the scan ended {:?}", end.outcome));
    }
    let click = open
        .map(|o| {
            let done = rec
                .lookup(&o.path, root)
                .and_then(|d| rec.done_at(d))
                .ok_or_else(|| format!("{}: not a folder of this scan", o.display()))?;
            Ok::<_, String>(ClickRecord {
                path: o.display(),
                at_ms: ms(o.at),
                sent_ms: sent.map(ms),
                final_ms: ms(done.saturating_sub(o.at)),
                already_final: done <= o.at,
            })
        })
        .transpose()?;
    Ok(RunRecord {
        total_ms: ms(end.at),
        daemon_ms: end.elapsed_ms,
        skeleton_ms: rec.skeleton.map(ms),
        first_listing_ms: rec.first_listing.map(ms),
        files: end.totals.files,
        dirs: end.totals.dirs,
        apparent: end.totals.apparent,
        disk: end.totals.disk,
        errors: end.totals.errors,
        click,
    })
}
