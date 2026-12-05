//! Storage volumes: what `listVolumes` answers.

use serde::{Deserialize, Serialize};
use specta::Type;
use specta_typescript::Number;

/// A place on the phone that can be scanned: its internal shared storage or
/// a card or drive mounted beside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    /// What to pass to `connect` to scan it. The internal storage is
    /// `/sdcard`, the name the rest of the app already uses for it.
    pub root: String,
    /// For the picker: "Internal storage", "SD card", "USB drive".
    pub label: String,
    pub kind: VolumeKind,
    /// Bytes on the volume, when the phone would say.
    #[specta(type = Option<Number>)]
    pub total: Option<u64>,
    /// Bytes still free for an app to use, when the phone would say.
    #[specta(type = Option<Number>)]
    pub free: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum VolumeKind {
    Internal,
    SdCard,
    Usb,
    /// An SD card the phone formatted as part of its own storage.
    Adopted,
    /// Mounted by the phone as removable, but neither a card nor a USB disk
    /// by its device number.
    External,
}
