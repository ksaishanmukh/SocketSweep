//! What one scan looked like from the host: when its landmark events arrived
//! and the directory table rebuilt from the stream.
//!
//! Times are taken when the scan's reply channel hands a batch over, which
//! is as soon as host-core's reader thread has decoded the frame.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use socketsweep_wire::{DirId, Entry, Outcome, ScanEvent, ServerMsg, Totals, ROOT_DIR};

/// The end of the scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct End {
    pub at: Duration,
    pub outcome: Outcome,
    pub totals: Totals,
    pub elapsed_ms: u32,
}

/// One scan's stream, as it arrives.
#[derive(Debug)]
pub struct Recorder {
    t0: Instant,
    /// Indexed by `DirId`.
    paths: Vec<Vec<u8>>,
    done_at: Vec<Option<Duration>>,
    by_path: HashMap<Vec<u8>, DirId>,
    pub first_listing: Option<Duration>,
    pub skeleton: Option<Duration>,
    pub end: Option<End>,
}

impl Recorder {
    /// A recorder whose clock starts at `t0` (when `StartScan` was sent).
    pub fn new(t0: Instant) -> Self {
        Recorder {
            t0,
            paths: Vec::new(),
            done_at: Vec::new(),
            by_path: HashMap::new(),
            first_listing: None,
            skeleton: None,
            end: None,
        }
    }

    pub fn elapsed(&self, at: Instant) -> Duration {
        at.saturating_duration_since(self.t0)
    }

    pub fn is_done(&self) -> bool {
        self.end.is_some()
    }

    /// The directory at `path`, once introduced. The daemon spells paths as
    /// its resolved root joined with names, which may differ from what the
    /// scan was started with (`/sdcard` is a link), so `path` may start with
    /// either root, or be relative to it.
    pub fn lookup(&self, path: &[u8], requested_root: &[u8]) -> Option<DirId> {
        let root = self.paths.first()?;
        let path = trim_slash(path);
        let under = |base: &[u8]| {
            path.strip_prefix(trim_slash(base))
                .filter(|rest| rest.is_empty() || rest[0] == b'/')
        };
        let rest = under(root).or_else(|| under(requested_root)).or_else(|| {
            (!path.starts_with(b"/")).then(|| path.strip_prefix(b"./").unwrap_or(path))
        })?;
        let mut full = root.clone();
        if !rest.is_empty() {
            if rest[0] != b'/' {
                full.push(b'/');
            }
            full.extend_from_slice(rest);
        }
        self.by_path.get(&full).copied()
    }

    /// When `dir`'s `SubtreeDone` arrived.
    pub fn done_at(&self, dir: DirId) -> Option<Duration> {
        self.done_at.get(dir as usize).copied().flatten()
    }

    /// Take one message from the scan's channel, received at `at`.
    pub fn on_msg(&mut self, msg: &ServerMsg, at: Instant) -> Result<(), String> {
        match msg {
            ServerMsg::Scan(batch) => {
                let t = self.elapsed(at);
                batch.iter().try_for_each(|e| self.on_event(e, t))
            }
            ServerMsg::Failed { code, message, .. } => {
                Err(format!("the scan failed: {code:?}: {message}"))
            }
            other => Err(format!("unexpected reply to StartScan: {other:?}")),
        }
    }

    fn introduce(&mut self, id: DirId, path: Vec<u8>) -> Result<(), String> {
        if id as usize != self.paths.len() {
            return Err(format!(
                "dir {id} introduced out of order ({} known)",
                self.paths.len()
            ));
        }
        self.by_path.insert(path.clone(), id);
        self.paths.push(path);
        self.done_at.push(None);
        Ok(())
    }

    fn on_listing(&mut self, dir: DirId, entries: &[Entry], t: Duration) -> Result<(), String> {
        let mut base = self
            .paths
            .get(dir as usize)
            .ok_or_else(|| format!("G1: dir {dir} referenced before it was introduced"))?
            .clone();
        if dir == ROOT_DIR {
            self.first_listing.get_or_insert(t);
        }
        if base.last() != Some(&b'/') {
            base.push(b'/');
        }
        for (id, name) in entries.iter().filter_map(|en| Some((en.id?, &en.name))) {
            let mut p = base.clone();
            p.extend_from_slice(name);
            self.introduce(id, p)?;
        }
        Ok(())
    }

    fn on_event(&mut self, e: &ScanEvent, t: Duration) -> Result<(), String> {
        match e {
            ScanEvent::Started { root, .. } => self.introduce(ROOT_DIR, root.clone())?,
            ScanEvent::Listing { dir, entries, .. } => self.on_listing(*dir, entries, t)?,
            ScanEvent::SubtreeDone { dir, .. } => {
                let slot = self
                    .done_at
                    .get_mut(*dir as usize)
                    .ok_or_else(|| format!("G1: dir {dir} finished before it was introduced"))?;
                *slot = Some(t);
            }
            ScanEvent::SkeletonReady { .. } => self.skeleton = Some(t),
            ScanEvent::Finished {
                outcome,
                totals,
                elapsed_ms,
            } => {
                self.end = Some(End {
                    at: t,
                    outcome: *outcome,
                    totals: *totals,
                    elapsed_ms: *elapsed_ms,
                });
            }
            _ => {}
        }
        Ok(())
    }
}

fn trim_slash(p: &[u8]) -> &[u8] {
    let n = p.iter().rposition(|&b| b != b'/').map_or(0, |i| i + 1);
    &p[..n]
}
