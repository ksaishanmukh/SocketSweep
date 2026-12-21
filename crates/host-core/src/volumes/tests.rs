use socketsweep_gui_contract::VolumeKind;
use socketsweep_transport::fake::{FakeDevice, FakeTransport};
use socketsweep_transport::{DeviceState, Output};

use super::parse::{parse_df, parse_volumes, Mounted, Space};
use super::*;

/// The phone this was built on: no card.
const NO_CARD: &str = "private mounted null\nemulated;0 mounted null\n";

const ONE_CARD: &str = "\
private mounted null
emulated;0 mounted null
public:179,1 mounted 1A2B-3C4D
";

const ADOPTED_CARD: &str = "\
private mounted null
emulated;0 mounted null
private:179,2 mounted 0123abcd-4567-89ef-0123-456789abcdef
emulated:179,2 mounted 0123abcd-4567-89ef-0123-456789abcdef
";

const USB_DISK: &str = "\
private mounted null
emulated;0 mounted null
public:8,17 mounted 5E6F-7A8B
";

const DF_HEADER: &str = "Filesystem       1K-blocks     Used Available Use% Mounted on\n";

fn df_row(blocks: u64, used: u64, available: u64, mount: &str) -> String {
    format!(
        "{DF_HEADER}/dev/fuse {blocks} {used} {available} {}% {mount}\n",
        used * 100 / blocks
    )
}

fn ok(text: &str) -> Output {
    Output {
        stdout: text.as_bytes().to_vec(),
        exit: Some(0),
        ..Output::default()
    }
}

/// A phone whose `sm` prints `sm_output` and whose `df` knows `sizes`, as
/// (path, output).
fn phone(sm_output: &str, sizes: &[(&str, String)]) -> FakeTransport {
    let transport = FakeTransport::new().with_device(FakeDevice::ready("P1"));
    let sm_output = sm_output.to_string();
    let sizes: Vec<(String, String)> = sizes
        .iter()
        .map(|(path, out)| (path.to_string(), out.clone()))
        .collect();
    transport.on_shell("P1", move |command| {
        if command == "sm list-volumes all" {
            return Some(ok(&sm_output));
        }
        let path = command.strip_prefix("df -k '")?.strip_suffix('\'')?;
        Some(match sizes.iter().find(|(p, _)| p == path) {
            Some((_, out)) => ok(out),
            None => Output {
                stderr: b"df: No such file or directory".to_vec(),
                exit: Some(1),
                ..Output::default()
            },
        })
    });
    transport
}

fn internal_size() -> (&'static str, String) {
    (
        "/sdcard",
        df_row(100_000_000, 40_000_000, 60_000_000, "/storage/emulated"),
    )
}

#[test]
fn a_phone_without_a_card_has_only_the_internal_storage() {
    let t = phone(NO_CARD, &[internal_size()]);

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes.len(), 1);
    let [internal] = &volumes[..] else { panic!() };
    assert_eq!(internal.root, "/sdcard");
    assert_eq!(internal.label, "Internal storage");
    assert_eq!(internal.kind, VolumeKind::Internal);
    assert_eq!(internal.total, Some(100_000_000 * 1024));
    assert_eq!(internal.free, Some(60_000_000 * 1024));
}

#[test]
fn an_sd_card_is_listed_after_the_internal_storage() {
    let t = phone(
        ONE_CARD,
        &[
            internal_size(),
            (
                "/storage/1A2B-3C4D",
                df_row(62_000_000, 2_000_000, 60_000_000, "/storage/1A2B-3C4D"),
            ),
        ],
    );

    let volumes = list_volumes(&t, "P1").unwrap();

    let roots: Vec<&str> = volumes.iter().map(|v| v.root.as_str()).collect();
    assert_eq!(roots, ["/sdcard", "/storage/1A2B-3C4D"]);
    let card = &volumes[1];
    assert_eq!(
        (card.label.as_str(), card.kind),
        ("SD card", VolumeKind::SdCard)
    );
    assert_eq!(card.total, Some(62_000_000 * 1024));
    assert_eq!(card.free, Some(60_000_000 * 1024));
}

#[test]
fn adopted_storage_is_a_volume_under_its_uuid() {
    let root = "/storage/0123abcd-4567-89ef-0123-456789abcdef";
    let t = phone(
        ADOPTED_CARD,
        &[
            internal_size(),
            (root, df_row(30_000_000, 1_000_000, 29_000_000, root)),
        ],
    );

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes.len(), 2, "the private half is not a second volume");
    assert_eq!(volumes[1].root, root);
    assert_eq!(volumes[1].kind, VolumeKind::Adopted);
}

#[test]
fn a_usb_disk_is_told_from_a_card_by_its_device_number() {
    let t = phone(
        USB_DISK,
        &[
            internal_size(),
            (
                "/storage/5E6F-7A8B",
                df_row(1_000_000, 1, 999_999, "/storage/5E6F-7A8B"),
            ),
        ],
    );

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes[1].label, "USB drive");
    assert_eq!(volumes[1].kind, VolumeKind::Usb);
}

#[test]
fn an_unknown_device_number_is_named_by_its_serial() {
    let sm = "public:253,0 mounted ABCD-0123\n";
    let t = phone(
        sm,
        &[
            internal_size(),
            ("/storage/ABCD-0123", df_row(10, 1, 9, "/x")),
        ],
    );

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes[1].label, "External storage ABCD-0123");
    assert_eq!(volumes[1].kind, VolumeKind::External);
}

#[test]
fn two_cards_are_told_apart_by_their_serials() {
    let sm = "public:179,1 mounted 1111-AAAA\npublic:179,33 mounted 2222-BBBB\n";
    let t = phone(
        sm,
        &[
            internal_size(),
            ("/storage/1111-AAAA", df_row(10, 1, 9, "/a")),
            ("/storage/2222-BBBB", df_row(10, 1, 9, "/b")),
        ],
    );

    let labels: Vec<String> = list_volumes(&t, "P1")
        .unwrap()
        .into_iter()
        .map(|v| v.label)
        .collect();

    assert_eq!(
        labels,
        ["Internal storage", "SD card 1111-AAAA", "SD card 2222-BBBB"]
    );
}

#[test]
fn a_volume_that_is_not_mounted_or_not_reachable_is_not_offered() {
    let sm = "\
public:179,1 unmounted 1A2B-3C4D
public:179,33 checking 2222-BBBB
public:8,1 mounted 3333-CCCC
public:8,17 bad_removal 4444-DDDD
emulated;0 mounted null
";
    // Only the third is mounted, and df cannot see it.
    let t = phone(sm, &[internal_size()]);

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes.len(), 1);
}

#[test]
fn the_internal_storage_survives_a_phone_without_sm() {
    let t = FakeTransport::new().with_device(FakeDevice::ready("P1"));
    t.on_shell("P1", |command| {
        if command.starts_with("sm ") {
            return Some(Output {
                stderr: b"sm: inaccessible or not found".to_vec(),
                exit: Some(127),
                ..Output::default()
            });
        }
        Some(ok(&df_row(10, 5, 5, "/storage/emulated")))
    });

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes.len(), 1);
    assert_eq!(volumes[0].free, Some(5 * 1024));
}

#[test]
fn the_internal_storage_is_listed_even_when_its_size_is_unknown() {
    let t = phone(NO_CARD, &[]);

    let volumes = list_volumes(&t, "P1").unwrap();

    assert_eq!(volumes.len(), 1);
    assert_eq!((volumes[0].total, volumes[0].free), (None, None));
}

#[test]
fn a_phone_that_cannot_be_reached_is_an_error() {
    let t = FakeTransport::new().with_device(FakeDevice::ready("P1"));
    t.set_state("P1", DeviceState::Offline);

    assert!(list_volumes(&t, "P1").is_err());
}

#[test]
fn sm_output_is_read_line_by_line() {
    let text = "\
emulated;0 mounted null
public:179,1 mounted_ro 1A2B-3C4D
public:179,2 mounted null
garbage
private:179,3 mounted 0123abcd-4567-89ef-0123-456789abcdef
public:179,1 mounted 1A2B-3C4D
";
    assert_eq!(
        parse_volumes(text),
        [Mounted {
            kind: VolumeKind::SdCard,
            name: "1A2B-3C4D".into()
        }],
        "read-only counts, no serial or the private half does not, and a repeat is one volume"
    );
}

#[test]
fn df_rows_are_read_by_their_percent_column() {
    let plain = "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/fuse 200 50 150 25% /storage/emulated\n";
    assert_eq!(
        parse_df(plain),
        Some(Space {
            total: 200 * 1024,
            free: 150 * 1024
        })
    );

    // A long name wraps its row onto the next line, and names may hold spaces.
    let wrapped = "Filesystem 1K-blocks Used Available Use% Mounted on\n/dev/block/vold/public:179,1\n 200 50 150 25% /mnt/media rw/1A2B-3C4D\n";
    assert_eq!(parse_df(wrapped).map(|s| s.free), Some(150 * 1024));
}

#[test]
fn df_noise_is_no_size() {
    for text in [
        "",
        "df: /nope: No such file or directory\n",
        "Filesystem 1K-blocks Used Available Use% Mounted on\n",
        "x 1 2 3% /m\n",
        "x a b c 3% /m\n",
    ] {
        assert_eq!(parse_df(text), None, "{text:?}");
    }
}

/// Verbatim from a OnePlus CPH2649 on Android 17 (API 37), read over adb:
/// `df` reports the FUSE mount above `/sdcard`, not `/sdcard` itself.
#[test]
fn a_real_phone_without_a_card_reads_as_internal_storage_only() {
    let sm = "private mounted null\nemulated;0 mounted null\n";
    let df = "Filesystem     1K-blocks      Used Available Use% Mounted on\n\
              /dev/fuse      232295484 204662360  27502052  89% /storage/emulated\n";
    assert!(parse_volumes(sm).is_empty());
    assert_eq!(
        parse_df(df),
        Some(Space {
            total: 232_295_484 * 1024,
            free: 27_502_052 * 1024,
        })
    );
}
