//! Connecting to a phone over Wi-Fi: pairing, connecting and discovery.

use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;

/// The arguments of `pairDevice`: the pairing screen's address and code.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PairRequest {
    /// `ip:port` from the phone's "Pair device with pairing code" screen.
    pub address: String,
    /// The six digits on that screen. A credential: held only for the call.
    pub code: String,
}

// Written by hand so no log line or panic message can carry the code.
impl fmt::Debug for PairRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PairRequest")
            .field("address", &self.address)
            .field("code", &"<hidden>")
            .finish()
    }
}

/// The arguments of `connectWireless`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ConnectWirelessRequest {
    /// `ip:port` from the phone's Wireless debugging screen ("IP address &
    /// port"), not the pairing screen's.
    pub address: String,
}

/// A phone on the local network offering wireless debugging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WirelessService {
    /// The phone's advertised name, e.g. `adb-R5CX1234ABC-AbCdEf`.
    pub name: String,
    /// `ip:port` to pass to `connectWireless`.
    pub address: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_is_not_in_the_debug_form() {
        let request = PairRequest {
            address: "192.168.1.5:41000".into(),
            code: "482915".into(),
        };
        let shown = format!("{request:?} {request:#?}");
        assert!(shown.contains("192.168.1.5:41000"));
        assert!(!shown.contains("482915"), "{shown}");
    }
}
