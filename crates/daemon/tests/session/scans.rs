//! Scans over the pipe: streams, focus and cancel.

use std::sync::Arc;
use std::time::Duration;

use socketsweep_engine::{Fs, StdFs};
use socketsweep_wire::{ClientMsg, DirId, Outcome, ScanEvent, ScanOpts, ServerMsg};

use super::support::*;

#[test]
fn a_scan_streams_every_directory_once_with_true_totals() {
    let tmp = fixture();
    let root = root_of(&tmp);
    let (t, mut host) = connect(config(), Arc::new(StdFs), &root);
    let id = host.send(ClientMsg::StartScan {
        root: root_bytes(&root),
        opts: ScanOpts::default(),
    });
    let events = scan_events(&host, id, |f| panic!("unexpected {f:?}"));
    let names = check_stream(&events);
    let (outcome, totals) = finished(&events);
    assert_eq!(outcome, Outcome::Complete);
    let (files, dirs, apparent) = truth(&root);
    assert_eq!(totals.files, files);
    assert_eq!(totals.dirs, dirs);
    assert_eq!(
        names.len() as u32,
        dirs + 1,
        "every directory introduced once"
    );
    // Directory sizes are platform-defined; file bytes are exact.
    assert_eq!(totals.apparent, apparent);
    assert_eq!(totals.errors, 0);
    let done = events
        .iter()
        .filter(|e| matches!(e, ScanEvent::SubtreeDone { .. }))
        .count();
    assert_eq!(done as u32, dirs + 1, "every directory finished once");
    host.send(ClientMsg::Shutdown);
    t.join().unwrap().unwrap();
}

/// Frames until the root listing has arrived; the id of its subdirectory
/// `name`, and the events so far.
fn await_root_child(host: &Host, name: &[u8]) -> (DirId, Vec<ScanEvent>) {
    let mut events = Vec::new();
    loop {
        let f = host.recv();
        if let ServerMsg::Scan(batch) = f.msg {
            events.extend(batch);
            let found = events.iter().find_map(|e| match e {
                ScanEvent::Listing {
                    dir: 0, entries, ..
                } => entries
                    .iter()
                    .find(|en| en.name == name)
                    .and_then(|en| en.id),
                _ => None,
            });
            if let Some(a) = found {
                return (a, events);
            }
        }
    }
}

#[test]
fn focus_is_reported_and_cancel_ends_the_scan() {
    let tmp = fixture();
    let root = root_of(&tmp);
    let fs: Arc<dyn Fs> = Arc::new(SlowFs(Duration::from_millis(40)));
    let (t, mut host) = connect(config(), fs, &root);
    let id = host.send(ClientMsg::StartScan {
        root: root_bytes(&root),
        opts: ScanOpts::default(),
    });
    // Wait for the root listing, then focus `a`.
    let (a, mut events) = await_root_child(&host, b"a");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, ScanEvent::Finished { .. })),
        "finished too early: {events:?}"
    );
    host.send(ClientMsg::Focus {
        scan: id,
        dir: a,
        seq: 1,
    });
    let mut cancelled = false;
    loop {
        let f = host.recv();
        if let ServerMsg::Scan(batch) = f.msg {
            let focus = batch
                .iter()
                .any(|e| matches!(e, ScanEvent::FocusState { seq: 1, dir, .. } if *dir == a));
            let done = batch
                .iter()
                .any(|e| matches!(e, ScanEvent::Finished { .. }));
            events.extend(batch);
            if focus && !cancelled {
                host.send(ClientMsg::Cancel { target: id });
                cancelled = true;
            }
            if done {
                break;
            }
        }
    }
    assert!(cancelled, "a FocusState arrived");
    check_stream(&events);
    let (outcome, _) = finished(&events);
    // The scan may have finished on its own just before the cancel.
    assert!(matches!(outcome, Outcome::Cancelled | Outcome::Complete));
    host.send(ClientMsg::Shutdown);
    t.join().unwrap().unwrap();
}

/// `/sdcard`-shaped: the confine root is a link to the real storage folder
/// (on Unix; elsewhere the folder itself), and the scan root is a fixture
/// folder below it, as `socketsweep-bench time --root /sdcard/ssfixture`
/// scans it.
fn linked_storage(tmp: &tempfile::TempDir) -> (std::path::PathBuf, std::path::PathBuf) {
    let storage = tmp.path().join("storage/emulated/0");
    std::fs::create_dir_all(&storage).unwrap();
    #[cfg(unix)]
    {
        let link = tmp.path().join("sdcard");
        std::os::unix::fs::symlink(&storage, &link).unwrap();
        (link, storage)
    }
    #[cfg(not(unix))]
    (storage.clone(), storage)
}

/// The fixture's shapes, small: a folder big enough for a big stat job, a
/// wide folder of empty folders, a chain, and nested albums.
fn small_fixture(root: &std::path::Path) {
    let mk = |rel: &str| std::fs::create_dir_all(root.join(rel)).unwrap();
    let wr = |rel: &str| std::fs::write(root.join(rel), b"abc").unwrap();
    mk("Movies/.thumbcache");
    for f in 0..socketsweep_engine::BIG_JOB_ENTRIES + 50 {
        wr(&format!("Movies/.thumbcache/t{f:05}"));
    }
    for e in 0..200 {
        mk(&format!(".leftovers/e{e:04}"));
    }
    for a in 0..10 {
        mk(&format!("Music/Artist{a:02}/Album0"));
        wr(&format!("Music/Artist{a:02}/Album0/01.mp3"));
    }
    let chain: Vec<String> = (0..30).map(|l| format!("l{l:02}")).collect();
    mk(&format!("Documents/deep/{}", chain.join("/")));
}

#[test]
fn a_folder_below_a_linked_root_scans_completely_several_times() {
    let tmp = tempfile::tempdir().unwrap();
    let (confine, storage) = linked_storage(&tmp);
    let real = storage.join("ssfixture");
    small_fixture(&real);
    let (t, mut host) = connect(config(), Arc::new(StdFs), &confine);
    let (files, dirs, apparent) = truth(&real);
    let want_root = socketsweep_daemon::actions::guard::canonicalize(&real).unwrap();
    for _ in 0..3 {
        let id = host.send(ClientMsg::StartScan {
            root: root_bytes(&confine.join("ssfixture")),
            opts: ScanOpts::default(),
        });
        let events = scan_events(&host, id, |f| panic!("unexpected {f:?}"));
        check_stream(&events);
        match &events[0] {
            ScanEvent::Started { root, .. } => assert_eq!(*root, root_bytes(&want_root)),
            other => panic!("not Started: {other:?}"),
        }
        let (outcome, totals) = finished(&events);
        assert_eq!(outcome, Outcome::Complete);
        assert_eq!(
            (totals.files, totals.dirs, totals.apparent, totals.errors),
            (files, dirs, apparent, 0)
        );
    }
    host.send(ClientMsg::Shutdown);
    t.join().unwrap().unwrap();
}
