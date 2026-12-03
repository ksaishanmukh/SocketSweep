//! `time` against `FakeDaemon` (the real session and engine on a `SimFs`),
//! so everything but adb and the phone is exercised offline.

use std::time::Duration;

use socketsweep_bench::fixture;
use socketsweep_bench::time::{self, Config, Open};
use socketsweep_host_core::{Client, ClientConfig};
use socketsweep_sim::{FakeDaemon, RandomShape, SimFs};
use socketsweep_wire::Token;

const TOKEN: Token = [5; 32];

fn client(fs: SimFs, per_call: Duration) -> Client {
    let daemon = FakeDaemon::new(fs).with_latency(per_call, Duration::ZERO);
    let (end, _session) = daemon.connect(TOKEN);
    Client::connect(Box::new(end), TOKEN, [4; 16], ClientConfig::default()).expect("handshake")
}

#[test]
fn time_runs_full_scans_and_reports_the_median() {
    let fs = SimFs::random(
        7,
        RandomShape {
            max_dirs: 400,
            ..RandomShape::default()
        },
    );
    let root = fs.root_path().to_vec();
    let c = client(fs, Duration::from_millis(2));
    let cfg = Config {
        root,
        runs: 3,
        timeout: Duration::from_secs(60),
        ..Config::default()
    };
    let mut lines = Vec::new();
    let report = time::run(&c, "fake", &cfg, &mut |l| lines.push(l.to_string())).expect("time");
    assert_eq!(report.runs.len(), 3);
    // Header, one line per run, the median.
    assert_eq!(lines.len(), 5);
    let first = &report.runs[0];
    for r in &report.runs {
        assert_eq!(
            (r.files, r.dirs, r.apparent, r.disk),
            (first.files, first.dirs, first.apparent, first.disk),
            "every scan measures the same tree"
        );
        assert!(r.skeleton_ms.is_some() && r.first_listing_ms.is_some());
        assert!(r.click.is_none());
    }
    assert!(report.median.total_ms > 0.0);
    assert!(report.median.click_final_ms.is_none());
    serde_json::to_string(&report).expect("json");
}

/// The fixture scans to its expected totals (directories' own sizes aside),
/// and a folder opened mid-scan is timed, by absolute or relative path.
#[test]
fn the_fixture_scans_to_its_expected_totals_with_a_click() {
    let fs = fixture::build(1, b"/sdcard/ssfixture");
    let want = fixture::expected(&fs);
    let c = client(fs, Duration::from_millis(1));
    for path in ["/sdcard/ssfixture/Movies", "Movies"] {
        let cfg = Config {
            root: b"/sdcard/ssfixture".to_vec(),
            runs: 2,
            open: Some(Open {
                path: path.as_bytes().to_vec(),
                at: Duration::from_millis(50),
            }),
            timeout: Duration::from_secs(120),
            ..Config::default()
        };
        let report = time::run(&c, "fake", &cfg, &mut |_| {}).expect("time");
        for r in &report.runs {
            assert_eq!((r.files, r.dirs, r.errors), (want.files, want.dirs, 0));
            // SimFs gives every directory 4096 bytes.
            assert_eq!(r.apparent, want.file_bytes + 4096 * u64::from(want.dirs));
            let click = r.click.as_ref().expect("the click");
            assert_eq!(click.path, path);
            assert!(click.final_ms >= 0.0 && (click.already_final || click.sent_ms.is_some()));
        }
        assert!(report.median.click_final_ms.is_some());
    }
}

#[test]
fn an_unknown_folder_is_an_error() {
    let fs = fixture::build(1, b"/sdcard/ssfixture");
    let c = client(fs, Duration::ZERO);
    let cfg = Config {
        root: b"/sdcard/ssfixture".to_vec(),
        runs: 1,
        open: Some(Open {
            path: b"/sdcard/ssfixture/nope".to_vec(),
            at: Duration::ZERO,
        }),
        ..Config::default()
    };
    let err = time::run(&c, "fake", &cfg, &mut |_| {}).expect_err("no such folder");
    assert!(err.contains("not a folder of this scan"), "{err}");
}

/// After a failure, `post_mortem` tells a device adb lost from a daemon
/// that stopped, and quotes the end of the daemon's log when it can.
#[test]
fn the_post_mortem_says_whether_the_device_or_the_daemon_went() {
    use socketsweep_bench::device::post_mortem;
    use socketsweep_transport::fake::{FakeDevice, FakeTransport};
    use socketsweep_transport::{DeviceState, Output};

    let t = FakeTransport::new().with_device(FakeDevice::ready("emu"));
    t.respond(
        "emu",
        "cat /data/local/tmp/socketsweep.log",
        Output {
            stdout: b"[daemon] scan 1 of /storage/emulated/0/ssfixture with 4 workers\n".to_vec(),
            stderr: Vec::new(),
            exit: Some(0),
        },
    );
    let online = post_mortem(&t, "emu");
    assert!(online.contains("still online"), "{online}");
    assert!(online.contains("scan 1 of"), "{online}");

    t.set_state("emu", DeviceState::Offline);
    let offline = post_mortem(&t, "emu");
    assert!(
        offline.contains("Offline") && !offline.contains("scan 1"),
        "{offline}"
    );

    t.remove_device("emu");
    assert!(post_mortem(&t, "emu").contains("no longer lists"));
}
