//! Choosing a volume: listing before a connection, then connecting to one.

use socketsweep_gui_contract::{ErrorCode, ScanOutcome, VolumeKind};
use socketsweep_transport::Output;
use socketsweep_wire::{ClientFrame, ClientMsg, Kind, Outcome, ScanEvent, ServerMsg};

use super::rig::{entry, totals, Rig};
use crate::app::History;
use crate::testkit::{FakeDaemon, Responder};

const CARD: &str = "/storage/1A2B-3C4D";

/// A phone with a card whose only file is 500 bytes.
fn phone_with_card() -> Rig {
    let daemon = FakeDaemon::new(|frame: &ClientFrame, out: &Responder| {
        if let ClientMsg::StartScan { root, .. } = &frame.msg {
            let all = totals(500, 1, 0);
            out.send(
                frame.id,
                ServerMsg::Scan(vec![
                    ScanEvent::Started {
                        root: root.clone(),
                        dev: 2,
                        workers: 4,
                    },
                    ScanEvent::Listing {
                        dir: 0,
                        part: 0,
                        last: true,
                        entries: vec![entry("movie.mp4", Kind::File, 500, None)],
                    },
                    ScanEvent::SubtreeDone {
                        dir: 0,
                        totals: all,
                    },
                    ScanEvent::Finished {
                        outcome: Outcome::Complete,
                        totals: all,
                        elapsed_ms: 1,
                    },
                ]),
            );
        }
    });
    let rig = Rig::new(daemon);
    rig.transport.on_shell("P1", |command| {
        let ok = |text: &str| {
            Some(Output {
                stdout: text.as_bytes().to_vec(),
                exit: Some(0),
                ..Output::default()
            })
        };
        let df = |blocks: u64, free: u64| {
            ok(&format!(
                "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/fuse {blocks} 1 {free} 1% /x\n"
            ))
        };
        match command {
            "sm list-volumes all" => {
                ok("emulated;0 mounted null\npublic:179,1 mounted 1A2B-3C4D\n")
            }
            "df -k '/sdcard'" => df(100, 60),
            "df -k '/storage/1A2B-3C4D'" => df(50, 40),
            _ => None,
        }
    });
    rig
}

#[test]
fn volumes_are_listed_before_anything_is_started_on_the_phone() {
    let rig = phone_with_card();

    let volumes = rig.app.list_volumes(None).unwrap();

    let found: Vec<_> = volumes.iter().map(|v| (v.root.as_str(), v.kind)).collect();
    assert_eq!(
        found,
        [
            ("/sdcard", VolumeKind::Internal),
            (CARD, VolumeKind::SdCard)
        ]
    );
    assert_eq!(volumes[1].free, Some(40 * 1024));
    let log = rig.transport.shell_log("P1");
    assert!(
        log.iter().all(|c| !c.contains("socketsweep-daemon")),
        "listing starts no daemon: {log:?}"
    );
    assert!(rig
        .transport
        .file("P1", crate::daemon::DEVICE_BIN.as_bytes())
        .is_none());
}

#[test]
fn a_phone_that_is_not_attached_cannot_be_listed() {
    let rig = phone_with_card();

    let err = rig.app.list_volumes(Some("GONE".into())).unwrap_err();

    assert_eq!(err.code, ErrorCode::Device);
}

#[test]
fn the_daemon_is_confined_to_the_chosen_volume_and_history_is_kept_per_volume() {
    let rig = phone_with_card();

    let connected = rig.app.connect(None, Some(CARD.into())).unwrap();
    assert_eq!(connected.root, CARD);
    assert!(connected.previous.is_none());
    let log = rig.transport.shell_log("P1");
    assert!(
        log.iter()
            .any(|c| c.contains("--root '/storage/1A2B-3C4D'")),
        "{log:?}"
    );
    assert!(
        !log.iter().any(|c| c.contains("--root '/sdcard'")),
        "{log:?}"
    );

    let started = rig.app.start_scan(None).unwrap();
    assert_eq!(started.path, CARD);
    let progress = rig.wait_finished();
    assert_eq!(progress.finished.unwrap().outcome, ScanOutcome::Complete);

    let history = History::new(rig.dir.join("history.json"));
    assert_eq!(history.previous("P1", CARD).unwrap().size.apparent, 500);
    assert!(
        history.previous("P1", "/sdcard").is_none(),
        "the card's scan is not the internal storage's"
    );
    let again = rig.app.connect(None, Some(CARD.into())).unwrap();
    assert_eq!(again.previous.unwrap().size.apparent, 500);
    let internal = rig.app.connect(None, None).unwrap();
    assert_eq!(internal.root, "/sdcard");
    assert!(internal.previous.is_none());
}

#[test]
fn a_root_that_is_not_a_whole_volume_is_refused() {
    let rig = phone_with_card();

    for root in [
        "/storage/1A2B-3C4D/DCIM",
        "/storage/self/primary",
        "/mnt/media_rw/1A2B-3C4D",
    ] {
        let err = rig.app.connect(None, Some(root.into())).unwrap_err();
        assert_eq!(err.code, ErrorCode::Invalid, "{root}");
    }
    let log = rig.transport.shell_log("P1");
    assert!(
        log.iter().all(|c| !c.contains("socketsweep-daemon")),
        "nothing is launched for a refused root: {log:?}"
    );
}
