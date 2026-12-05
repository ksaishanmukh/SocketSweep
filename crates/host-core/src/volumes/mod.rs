//! The phone's storage volumes, before any daemon is running.
//!
//! The daemon is started with the one root it may touch, so which volume to
//! scan has to be known first. That is asked of the phone's shell, two
//! read-only questions with no daemon and nothing pushed: `sm list-volumes
//! all` names the removable volumes, and `df -k` sizes each one.
//!
//! The internal storage is always listed, as `/sdcard` (the name the history
//! file and the rest of the app use for it), even when `sm` cannot be run. A
//! removable volume is listed only if `df` can see its folder, so a volume
//! that is mounted but not reachable from the shell never offers a scan
//! that would fail.

mod parse;

use socketsweep_gui_contract::{Volume, VolumeKind};
use socketsweep_transport::{Transport, TransportError};

use crate::daemon::{shell_quote, DEFAULT_ROOT};
use parse::{label, parse_df, parse_volumes, Space};

/// The volumes of the phone `serial`, internal storage first. Fails only when
/// the phone cannot be reached.
pub fn list_volumes(
    transport: &dyn Transport,
    serial: &str,
) -> Result<Vec<Volume>, TransportError> {
    let listing = transport.shell(serial, "sm list-volumes all")?;
    let mut volumes = vec![volume(
        DEFAULT_ROOT.into(),
        VolumeKind::Internal,
        label(VolumeKind::Internal, ""),
        space(transport, serial, DEFAULT_ROOT),
    )];
    if listing.success() {
        for mounted in parse_volumes(&listing.stdout_text()) {
            let root = format!("/storage/{}", mounted.name);
            if let Some(space) = space(transport, serial, &root) {
                let label = label(mounted.kind, &mounted.name);
                volumes.push(volume(root, mounted.kind, label, Some(space)));
            }
        }
    }
    tell_apart(&mut volumes);
    Ok(volumes)
}

fn volume(root: String, kind: VolumeKind, label: String, space: Option<Space>) -> Volume {
    Volume {
        root,
        label,
        kind,
        total: space.map(|s| s.total),
        free: space.map(|s| s.free),
    }
}

/// `None` when the path cannot be sized. A shell that cannot be reached is
/// not worth failing the listing for once `sm` has answered.
fn space(transport: &dyn Transport, serial: &str, root: &str) -> Option<Space> {
    let out = transport
        .shell(serial, &format!("df -k {}", shell_quote(root)))
        .ok()?;
    out.success().then(|| parse_df(&out.stdout_text()))?
}

/// Two volumes with one label get their folder names added, so the picker
/// never shows the same words twice.
fn tell_apart(volumes: &mut [Volume]) {
    let labels: Vec<String> = volumes.iter().map(|v| v.label.clone()).collect();
    for v in volumes.iter_mut() {
        if labels.iter().filter(|l| **l == v.label).count() > 1 {
            let name = v.root.rsplit('/').next().unwrap_or_default().to_string();
            v.label = format!("{} {name}", v.label);
        }
    }
}

#[cfg(test)]
mod tests;
