use super::*;
use crate::AdbTransport;
use socketsweep_transport::Transport;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::thread::JoinHandle;

const CODE: &str = "482915";

fn refused(r: Result<()>) -> String {
    match r {
        Err(TransportError::Refused(m)) => m,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

// ── Reply parsing ───────────────────────────────────────────────────────────

#[test]
fn a_paired_reply_is_success() {
    assert!(
        parse_pair_reply("Successfully paired to 192.168.1.5:41000 [guid=adb-R5-AbC]\n").is_ok()
    );
}

#[test]
fn pairing_failures_say_what_to_do() {
    let wrong = refused(parse_pair_reply(
        "Failed: Wrong password or connection was dropped.\n",
    ));
    assert!(wrong.contains("pairing code was not accepted"), "{wrong}");

    assert_eq!(
        refused(parse_pair_reply("Failed: Unable to start pairing client.")),
        "Pairing failed: Unable to start pairing client."
    );
    assert_eq!(
        refused(parse_pair_reply("Failed:")),
        "Pairing failed, and adb did not say why."
    );
    // An answer in no known shape is shown as it came.
    assert_eq!(refused(parse_pair_reply("huh")), "Pairing failed: huh");
}

#[test]
fn connect_replies_are_told_apart() {
    let a = "192.168.1.5:37099";
    assert!(parse_connect_reply(a, "connected to 192.168.1.5:37099").is_ok());
    assert!(parse_connect_reply(a, "already connected to 192.168.1.5:37099\n").is_ok());

    let refused_conn = refused(parse_connect_reply(
        a,
        "failed to connect to '192.168.1.5:37099': Connection refused",
    ));
    assert!(
        refused_conn.contains("Wireless debugging"),
        "{refused_conn}"
    );
    assert!(refused_conn.contains(a));
    let windows = refused(parse_connect_reply(
        a,
        "cannot connect to 192.168.1.5:37099: No connection could be made (10061)",
    ));
    assert!(windows.contains("same Wi-Fi"), "{windows}");

    let unpaired = refused(parse_connect_reply(
        a,
        "failed to authenticate to 192.168.1.5:37099",
    ));
    assert!(unpaired.contains("Pair with the phone first"), "{unpaired}");

    assert_eq!(
        refused(parse_connect_reply(a, "")),
        format!("Could not connect to {a}.")
    );
}

#[test]
fn mdns_lists_only_connect_services_once_each() {
    let text = "List of discovered mdns services\n\
        adb-R5CX1234-AbCdEf\t_adb-tls-connect._tcp\t192.168.1.5:37099\n\
        adb-R5CX1234-AbCdEf\t_adb-tls-pairing._tcp\t192.168.1.5:41000\n\
        adb-R5CX1234-AbCdEf\t_adb-tls-connect._tcp\t192.168.1.5:37099\n\
        legacy\t_adb._tcp\t192.168.1.7:5555\n\
        pixel\t_adb-tls-connect._tcp\t[fe80::1]:40111\n\
        no-address\t_adb-tls-connect._tcp\tnot-an-address\n\
        short\t_adb-tls-connect._tcp\n";
    assert_eq!(
        parse_mdns_services(text),
        vec![
            WirelessService {
                name: "adb-R5CX1234-AbCdEf".into(),
                address: "192.168.1.5:37099".into()
            },
            WirelessService {
                name: "pixel".into(),
                address: "[fe80::1]:40111".into()
            },
        ]
    );
}

#[test]
fn mdns_text_that_is_not_a_listing_is_an_empty_list() {
    assert!(parse_mdns_services("").is_empty());
    assert!(parse_mdns_services("mdns daemon unavailable\n").is_empty());
}

// ── Over the wire, against a fake server ────────────────────────────────────

/// One connection per reply: reads the request, answers `OKAY` plus the hex
/// string (or `FAIL` plus it), and hands every request back when done.
fn serve(replies: Vec<(bool, &'static str)>) -> (SocketAddr, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let mut requests = Vec::new();
        for (ok, body) in replies {
            let (mut s, _) = listener.accept().unwrap();
            let mut len = [0u8; 4];
            s.read_exact(&mut len).unwrap();
            let n = usize::from_str_radix(std::str::from_utf8(&len).unwrap(), 16).unwrap();
            let mut req = vec![0u8; n];
            s.read_exact(&mut req).unwrap();
            requests.push(String::from_utf8(req).unwrap());
            let status = if ok { "OKAY" } else { "FAIL" };
            let reply = format!("{status}{:04x}{body}", body.len());
            s.write_all(reply.as_bytes()).unwrap();
        }
        requests
    });
    (addr, handle)
}

fn adb(addr: SocketAddr) -> AdbTransport {
    AdbTransport::with_server(Path::new("adb-not-needed"), addr)
}

#[test]
fn pairing_sends_the_code_and_address_as_the_server_expects() {
    let (addr, server) = serve(vec![(
        true,
        "Successfully paired to 192.168.1.5:41000 [guid=adb-R5-AbC]",
    )]);

    adb(addr).pair("192.168.1.5:41000", " 482 915 ").unwrap();

    assert_eq!(
        server.join().unwrap(),
        vec![format!("host:pair:{CODE}:192.168.1.5:41000")]
    );
}

#[test]
fn a_wrong_code_fails_without_repeating_the_code() {
    let (addr, server) = serve(vec![(
        true,
        "Failed: Wrong password or connection was dropped.",
    )]);

    let message = refused(adb(addr).pair("192.168.1.5:41000", CODE));

    assert!(message.contains("not accepted"), "{message}");
    assert!(!message.contains(CODE), "{message}");
    server.join().unwrap();
}

#[test]
fn a_server_that_cannot_pair_is_blamed_not_the_code() {
    let (addr, server) = serve(vec![(false, "unknown host service")]);

    let message = refused(adb(addr).pair("192.168.1.5:41000", CODE));

    assert!(message.contains("too old"), "{message}");
    assert!(!message.contains(CODE), "{message}");
    server.join().unwrap();
}

#[test]
fn bad_input_never_reaches_the_server() {
    // Nothing listens: a request would fail with a server error instead.
    let unused = adb("127.0.0.1:1".parse().unwrap());

    assert!(refused(unused.pair("phone.local:5555", CODE)).contains("IP address"));
    let message = refused(unused.pair("192.168.1.5:41000", "12ab56"));
    assert!(message.contains("6 digits"), "{message}");
    assert!(!message.contains("12ab56"), "{message}");
    assert!(refused(unused.connect_wireless("-s 192.168.1.5:1")).contains("IP address"));
}

#[test]
fn connecting_asks_the_server_to_connect() {
    let (addr, server) = serve(vec![
        (true, "connected to 192.168.1.5:37099"),
        (true, "already connected to 192.168.1.5:37099"),
        (
            true,
            "failed to connect to '192.168.1.5:37099': Connection refused",
        ),
    ]);
    let adb = adb(addr);

    adb.connect_wireless("192.168.1.5:37099").unwrap();
    adb.connect_wireless("192.168.1.5:37099").unwrap();
    assert!(refused(adb.connect_wireless("192.168.1.5:37099")).contains("Could not connect"));

    assert_eq!(
        server.join().unwrap(),
        vec!["host:connect:192.168.1.5:37099"; 3]
    );
}

#[test]
fn discovery_lists_phones_and_tolerates_a_server_without_mdns() {
    let (addr, server) = serve(vec![
        (
            true,
            "adb-R5-AbC\t_adb-tls-connect._tcp\t192.168.1.5:37099\n",
        ),
        (false, "unknown host service"),
    ]);
    let adb = adb(addr);

    let found = adb.wireless_services().unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].address, "192.168.1.5:37099");
    assert!(adb.wireless_services().unwrap().is_empty());

    assert_eq!(server.join().unwrap(), vec!["host:mdns:services"; 2]);
}
