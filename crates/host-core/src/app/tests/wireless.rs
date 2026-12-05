//! Pairing and connecting over Wi-Fi, through the app and a fake transport.

use super::super::*;
use super::phone::phone;
use super::rig::Rig;
use crate::testkit::{FakeDaemon, Greeting};
use socketsweep_gui_contract::{
    ConnectWirelessRequest, ErrorCode, PairRequest, WirelessService as Found,
};
use socketsweep_transport::fake::{FakeDevice, FakeOp};
use socketsweep_transport::{DeviceState, TransportError, WirelessService};

const PAIRING: &str = "192.168.1.5:41000";
const CONNECT: &str = "192.168.1.5:37099";
const CODE: &str = "482915";

fn pair(address: &str, code: &str) -> PairRequest {
    PairRequest {
        address: address.into(),
        code: code.into(),
    }
}

fn connect(address: &str) -> ConnectWirelessRequest {
    ConnectWirelessRequest {
        address: address.into(),
    }
}

#[test]
fn pairing_goes_to_the_transport_with_the_cleaned_up_input() {
    let rig = Rig::new(phone());
    rig.transport.accept_pairing(PAIRING, CODE);

    rig.app
        .pair_device(pair(&format!(" {PAIRING} "), "482 915"))
        .unwrap();

    assert_eq!(rig.transport.pair_attempts(), vec![PAIRING]);
}

#[test]
fn input_that_cannot_be_right_is_invalid_and_goes_nowhere() {
    let rig = Rig::new(phone());
    rig.transport.accept_pairing(PAIRING, CODE);

    let e = rig
        .app
        .pair_device(pair("phone.local:1", CODE))
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Invalid);
    let e = rig.app.pair_device(pair(PAIRING, "12345")).unwrap_err();
    assert_eq!(e.code, ErrorCode::Invalid);
    assert!(!e.message.contains("12345"), "{}", e.message);
    let e = rig.app.connect_wireless(connect("-s x")).unwrap_err();
    assert_eq!(e.code, ErrorCode::Invalid);

    assert!(rig.transport.pair_attempts().is_empty());
}

#[test]
fn a_refused_pairing_is_a_device_error_without_the_code() {
    let rig = Rig::new(phone());
    rig.transport.accept_pairing(PAIRING, CODE);

    let e = rig.app.pair_device(pair(PAIRING, "000000")).unwrap_err();

    assert_eq!(e.code, ErrorCode::Device);
    assert!(!e.message.contains("000000"), "{}", e.message);
}

#[test]
fn a_connected_phone_is_listed_as_wireless_and_a_cable_one_is_not() {
    let rig = Rig::new(phone());
    rig.transport
        .offer_wireless(CONNECT, FakeDevice::ready("unused"));

    rig.app.connect_wireless(connect(CONNECT)).unwrap();

    let devices = rig.app.list_devices().unwrap();
    let flags: Vec<_> = devices
        .iter()
        .map(|d| (d.serial.as_str(), d.wireless))
        .collect();
    assert_eq!(flags, vec![("P1", false), (CONNECT, true)]);
    let e = rig
        .app
        .connect_wireless(connect("192.168.1.9:1"))
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::Device);
}

#[test]
fn discovery_is_passed_on_and_never_an_error() {
    let rig = Rig::new(phone());
    assert!(rig.app.wireless_services().unwrap().is_empty());

    rig.transport.add_wireless_service(WirelessService {
        name: "adb-R5-AbC".into(),
        address: CONNECT.into(),
    });
    assert_eq!(
        rig.app.wireless_services().unwrap(),
        vec![Found {
            name: "adb-R5-AbC".into(),
            address: CONNECT.into()
        }]
    );

    rig.transport.fail_next(
        FakeOp::WirelessServices,
        TransportError::Server("down".into()),
    );
    assert!(rig.app.wireless_services().unwrap().is_empty());
}

#[test]
fn an_offline_phone_on_wifi_is_not_told_to_find_a_cable() {
    let rig = Rig::new(phone());
    rig.transport.add_device(FakeDevice {
        state: DeviceState::Offline,
        ..FakeDevice::ready(CONNECT)
    });
    rig.transport.set_state("P1", DeviceState::Offline);

    let devices = rig.app.list_devices().unwrap();

    assert_eq!(
        devices[0].hint.as_deref(),
        Some("Unplug and reconnect the phone.")
    );
    let wifi = devices[1].hint.as_deref().unwrap();
    assert!(wifi.contains("same Wi-Fi"), "{wifi}");
}

#[test]
fn losing_a_wifi_phone_says_how_to_reconnect() {
    let rig = Rig::new(FakeDaemon::new(|_, _| {}).with_greeting(Greeting::AcceptThenSilent));
    rig.transport.add_device(FakeDevice::ready(CONNECT));
    rig.daemon.install(&rig.transport, CONNECT);
    rig.app.connect(Some(CONNECT.into()), None).unwrap();

    let HostEvent::ConnectionLost(lost) =
        rig.wait_event(|e| matches!(e, HostEvent::ConnectionLost(_)))
    else {
        unreachable!()
    };

    assert_eq!(lost.serial, CONNECT);
    assert!(
        lost.message.contains("Connect over Wi-Fi"),
        "{}",
        lost.message
    );
    assert!(!lost.message.contains(".."), "{}", lost.message);
}
