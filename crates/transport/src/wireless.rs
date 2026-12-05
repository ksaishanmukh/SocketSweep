//! Wireless debugging (Android 11 and newer): what the host asks of a
//! transport, and the checks every transport applies to what the user typed.

use std::net::SocketAddr;

/// A phone found on the local network that is ready to be connected to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WirelessService {
    /// The service's instance name, e.g. `adb-R5CX1234ABC-AbCdEf`.
    pub name: String,
    /// `ip:port` to connect to; the port is the phone's connect port, not the
    /// pairing port.
    pub address: String,
}

/// The reply of a transport that has no wireless support.
pub const WIRELESS_UNSUPPORTED: &str = "Wi-Fi debugging is not available with this connection.";

/// An `ip:port` as adb takes it, in its canonical spelling (`[v6]:port` for
/// IPv6). Anything else, a host name or text starting with `-` included, is
/// refused, so what reaches adb is always an address and never an option.
pub fn normalise_address(text: &str) -> Result<String, String> {
    let text = text.trim();
    match text.parse::<SocketAddr>() {
        Ok(addr) if addr.port() != 0 => Ok(addr.to_string()),
        _ => Err(
            "Enter the phone's IP address and port as shown on the phone, like 192.168.1.20:37099."
                .into(),
        ),
    }
}

/// A pairing code: the six digits the phone shows. Spaces are dropped, since
/// people type "123 456". The error never contains the input.
pub fn normalise_code(text: &str) -> Result<String, String> {
    let digits: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_digit()) {
        Ok(digits)
    } else {
        Err("The pairing code is the 6 digits shown on the phone.".into())
    }
}

/// Whether adb's serial names a device reached over Wi-Fi: an `ip:port`, or
/// the service name wireless debugging gives a phone it paired with.
pub fn is_wireless_serial(serial: &str) -> bool {
    serial.contains("_adb-tls-connect") || serial.parse::<SocketAddr>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_ip_and_port_only() {
        assert_eq!(
            normalise_address(" 192.168.1.20:37099 \n").unwrap(),
            "192.168.1.20:37099"
        );
        assert_eq!(
            normalise_address("[fe80::1]:5555").unwrap(),
            "[fe80::1]:5555"
        );
        for bad in [
            "",
            "192.168.1.20",
            "192.168.1.20:0",
            "192.168.1.20:99999",
            "phone.local:5555",
            "-s 192.168.1.20:5555",
            "192.168.1.20:5555 extra",
            "192.168.1.20:5555;rm",
            "::1:5555",
        ] {
            assert!(normalise_address(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn codes_are_six_digits_and_never_echoed() {
        assert_eq!(normalise_code("123456").unwrap(), "123456");
        assert_eq!(normalise_code(" 123 456 ").unwrap(), "123456");
        for bad in ["12345", "1234567", "12345a", "١٢٣٤٥٦", "123-456", "12:456"] {
            let err = normalise_code(bad).unwrap_err();
            assert!(!err.contains(bad), "{err}");
        }
        assert!(normalise_code("").is_err());
    }

    #[test]
    fn wireless_serials_are_addresses_and_tls_service_names() {
        assert!(is_wireless_serial("192.168.1.5:5555"));
        assert!(is_wireless_serial("[fe80::1]:37099"));
        assert!(is_wireless_serial(
            "adb-R5CX1234-AbCdEf._adb-tls-connect._tcp"
        ));
        assert!(!is_wireless_serial("R5CX1234ABC"));
        assert!(!is_wireless_serial("emulator-5554"));
        assert!(!is_wireless_serial("192.168.1.5"));
    }
}
