//! Pairing, connecting and discovery on the fake transport.

use super::super::*;
use crate::{Transport, TransportError, WirelessService};

#[test]
fn pairing_needs_the_right_address_and_code() {
    let t = FakeTransport::new();
    t.accept_pairing("192.168.1.5:41000", "123456");

    assert!(t.pair("192.168.1.5:41000", "123456").is_ok());
    assert!(matches!(
        t.pair("192.168.1.5:41000", "000000"),
        Err(TransportError::Refused(_))
    ));
    assert!(t.pair("192.168.1.6:41000", "123456").is_err());
    assert_eq!(t.pair_attempts().len(), 3);
}

#[test]
fn connecting_attaches_the_offered_phone_under_its_address() {
    let t = FakeTransport::new();
    t.offer_wireless("192.168.1.5:37099", FakeDevice::ready("ignored"));

    t.connect_wireless("192.168.1.5:37099").unwrap();
    // Already connected is success, and does not add a second device.
    t.connect_wireless("192.168.1.5:37099").unwrap();

    let devices = t.devices().unwrap();
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].serial, "192.168.1.5:37099");
    assert!(t.connect_wireless("192.168.1.9:1").is_err());
}

#[test]
fn services_are_what_was_added() {
    let t = FakeTransport::new();
    assert!(t.wireless_services().unwrap().is_empty());
    let found = WirelessService {
        name: "adb-R5-x".into(),
        address: "192.168.1.5:37099".into(),
    };
    t.add_wireless_service(found.clone());
    assert_eq!(t.wireless_services().unwrap(), vec![found]);

    t.fail_next(FakeOp::WirelessServices, TransportError::NoDevices);
    assert!(t.wireless_services().is_err());
}
