//! Reading what `sm list-volumes all` and `df -k` print.

use socketsweep_gui_contract::VolumeKind;

use crate::daemon::is_volume_name;

/// A mounted volume under `/storage` that `sm` named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Mounted {
    pub(super) kind: VolumeKind,
    /// Its folder under `/storage`.
    pub(super) name: String,
}

/// What `df` says about one path, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Space {
    pub(super) total: u64,
    pub(super) free: u64,
}

/// The removable and adopted volumes in `sm list-volumes all`, one per line
/// as `<id> <state> <fsUuid>`:
///
/// ```text
/// emulated;0 mounted null          internal storage, always scanned as /sdcard
/// public:179,1 mounted 1A2B-3C4D   a card or USB disk, FAT or exFAT
/// private:179,2 mounted <uuid>     an adopted card's encrypted half: not a folder
/// emulated:179,2 mounted <uuid>    the same card as shared storage
/// ```
///
/// A volume that is not mounted has nothing to scan. The id's device number
/// tells a card from a USB disk: major 179 is the MMC driver, 8 is SCSI disks.
pub(super) fn parse_volumes(text: &str) -> Vec<Mounted> {
    let mut found: Vec<Mounted> = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let (Some(id), Some(state), Some(name)) = (words.next(), words.next(), words.next()) else {
            continue;
        };
        if !matches!(state, "mounted" | "mounted_ro") || !is_volume_name(name) {
            continue;
        }
        let Some(kind) = kind_of(id) else { continue };
        if !found.iter().any(|m| m.name == name) {
            found.push(Mounted {
                kind,
                name: name.to_string(),
            });
        }
    }
    found
}

fn kind_of(id: &str) -> Option<VolumeKind> {
    let (class, device) = id.split_once(':')?;
    match class {
        "emulated" => Some(VolumeKind::Adopted),
        "public" => {
            let major = device.split(',').next()?.parse::<u32>().ok()?;
            Some(match major {
                179 => VolumeKind::SdCard,
                8 => VolumeKind::Usb,
                _ => VolumeKind::External,
            })
        }
        _ => None,
    }
}

/// What the picker calls a volume.
pub(super) fn label(kind: VolumeKind, name: &str) -> String {
    match kind {
        VolumeKind::Internal => "Internal storage".into(),
        VolumeKind::SdCard => "SD card".into(),
        VolumeKind::Usb => "USB drive".into(),
        VolumeKind::Adopted => "Adopted storage".into(),
        VolumeKind::External => format!("External storage {name}"),
    }
}

/// The numbers of the one data row `df -k <path>` prints. The row is found by
/// its `Use%` column, since the file system's name before it and the mount
/// point after it may hold anything; a name long enough to wrap onto its own
/// line is joined to the row.
pub(super) fn parse_df(text: &str) -> Option<Space> {
    let words: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("Filesystem"))
        .flat_map(str::split_whitespace)
        .collect();
    let percent = words.iter().position(|w| w.ends_with('%'))?;
    let [total, _used, free] = words.get(percent.checked_sub(3)?..percent)? else {
        return None;
    };
    Some(Space {
        total: total.parse::<u64>().ok()?.checked_mul(1024)?,
        free: free.parse::<u64>().ok()?.checked_mul(1024)?,
    })
}
