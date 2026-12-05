//! What a test scripts for wireless debugging: pairing, phones and discovery.

use super::{lock, FakeDevice, FakeTransport};
use crate::WirelessService;

impl FakeTransport {
    /// Make pairing at `address` succeed for `code`, and only for it.
    pub fn accept_pairing(&self, address: &str, code: &str) {
        lock(&self.state)
            .wireless
            .pairings
            .push((address.into(), code.into()));
    }

    /// Put `phone` behind the connect address `address`: connecting there
    /// attaches it, with `address` as its serial.
    pub fn offer_wireless(&self, address: &str, phone: FakeDevice) {
        lock(&self.state)
            .wireless
            .phones
            .push((address.into(), phone));
    }

    /// Make discovery report `service`.
    pub fn add_wireless_service(&self, service: WirelessService) {
        lock(&self.state).wireless.services.push(service);
    }

    /// The addresses `pair` was called with, in order. The codes are not kept.
    pub fn pair_attempts(&self) -> Vec<String> {
        lock(&self.state).wireless.pair_log.clone()
    }
}
