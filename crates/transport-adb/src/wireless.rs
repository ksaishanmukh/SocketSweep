//! Wireless debugging through the adb server: pairing, connecting and
//! discovery.
//!
//! The server does the cryptography. `host:pair:<code>:<ip:port>` is the
//! request `adb pair` sends: the server runs the SPAKE2 exchange and TLS
//! handshake with the phone and answers with one line. Asking it directly
//! keeps the rule of this crate (no process per call, so no console window)
//! and means pairing and connecting talk to the same server that will then
//! list the phone. `host:connect:` and `host:mdns:services` are `adb connect`
//! and `adb mdns services`.
//!
//! Everything the user typed is checked first (see [`normalise_address`]), so
//! only an `ip:port` and six digits ever reach a request line. The pairing
//! code is a credential: it is never put in an error or a log line.

use socketsweep_transport::{
    normalise_address, normalise_code, Result, TransportError, WirelessService,
};

use crate::errors::wire_to_error;
use crate::wire::{read_hex_string, request, WireError};
use crate::{AdbTransport, CONNECT_DEVICE_TIMEOUT, PAIR_TIMEOUT};

/// The mDNS service type wireless debugging advertises its connect port under.
const CONNECT_SERVICE: &str = "_adb-tls-connect";

impl AdbTransport {
    /// `adb pair <address> <code>`.
    pub(crate) fn pair_device(&self, address: &str, code: &str) -> Result<()> {
        let address = normalise_address(address).map_err(TransportError::Refused)?;
        let code = normalise_code(code).map_err(TransportError::Refused)?;
        let mut stream = self.open(PAIR_TIMEOUT)?;
        let reply = request(&mut stream, &format!("host:pair:{code}:{address}"))
            .and_then(|()| read_hex_string(&mut stream))
            .map_err(|e| query_error(e, "Pairing"))?;
        parse_pair_reply(&reply)
    }

    /// `adb connect <address>`: attach a paired phone. Afterwards it is
    /// listed with that address as its serial.
    pub(crate) fn connect_device(&self, address: &str) -> Result<()> {
        let address = normalise_address(address).map_err(TransportError::Refused)?;
        let mut stream = self.open(CONNECT_DEVICE_TIMEOUT)?;
        let reply = request(&mut stream, &format!("host:connect:{address}"))
            .and_then(|()| read_hex_string(&mut stream))
            .map_err(|e| query_error(e, "Connecting"))?;
        parse_connect_reply(&address, &reply)
    }

    /// `adb mdns services`. A server that cannot browse the network answers
    /// `FAIL`, which is an empty list rather than an error: the user can still
    /// type the address.
    pub(crate) fn mdns_services(&self) -> Result<Vec<WirelessService>> {
        match self.host_query("host:mdns:services") {
            Ok(text) => Ok(parse_mdns_services(&text)),
            Err(TransportError::Refused(_)) => Ok(Vec::new()),
            Err(e) => Err(e),
        }
    }
}

/// A failed pair or connect request, worded for the person using the app.
fn query_error(e: WireError, what: &str) -> TransportError {
    match e {
        // Servers older than platform-tools 30 know no pairing at all.
        WireError::Fail(msg) if msg.contains("unknown host service") => TransportError::Refused(
            "The adb server running on this computer is too old for Wi-Fi debugging. \
                 Close other tools that use adb (Android Studio, for one) and try again."
                .into(),
        ),
        WireError::Fail(msg) => TransportError::Refused(format!("{what}: {msg}")),
        WireError::Io(ref io)
            if matches!(
                io.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) =>
        {
            TransportError::Refused(format!(
                "{what} timed out. Check that the phone is on the same Wi-Fi as this computer."
            ))
        }
        e => wire_to_error(e, what),
    }
}

/// The server's answer to `host:pair`: "Successfully paired to <addr>
/// [guid=<id>]", or "Failed: <reason>".
fn parse_pair_reply(reply: &str) -> Result<()> {
    let text = reply.trim();
    if text.starts_with("Successfully paired") {
        return Ok(());
    }
    let reason = text.strip_prefix("Failed:").unwrap_or(text).trim();
    Err(TransportError::Refused(match reason {
        "" => "Pairing failed, and adb did not say why.".into(),
        r if r.starts_with("Wrong password") => "The pairing code was not accepted, or the \
            connection dropped. Check the code and address on the phone's pairing screen; the \
            code is new each time the phone asks."
            .into(),
        r => format!("Pairing failed: {r}"),
    }))
}

/// The server's answer to `host:connect`: "connected to <addr>", "already
/// connected to <addr>", or a failure in several wordings ("failed to connect
/// to '<addr>'", "cannot connect to <addr>: …", "failed to authenticate to
/// <addr>").
fn parse_connect_reply(address: &str, reply: &str) -> Result<()> {
    let text = reply.trim();
    if text.starts_with("connected to") || text.starts_with("already connected to") {
        return Ok(());
    }
    let lower = text.to_ascii_lowercase();
    Err(TransportError::Refused(if lower.contains("authenticate") {
        format!(
            "{address} did not accept this computer. Pair with the phone first, with its \
             pairing code."
        )
    } else if lower.contains("connect") {
        format!(
            "Could not connect to {address}. Use the address on the phone's Wireless debugging \
             screen (not the pairing one), and check both are on the same Wi-Fi."
        )
    } else if text.is_empty() {
        format!("Could not connect to {address}.")
    } else {
        text.to_string()
    }))
}

/// The body of `host:mdns:services`: one `<name>\t<type>\t<ip:port>` line per
/// service. Only connect services are kept, each address once; a line in any
/// other shape is skipped, which is also how an answer like "mdns daemon
/// unavailable" ends up as an empty list.
fn parse_mdns_services(text: &str) -> Vec<WirelessService> {
    let mut found: Vec<WirelessService> = Vec::new();
    for line in text.lines() {
        let mut fields = line.split('\t').map(str::trim);
        let (Some(name), Some(kind), Some(address), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let Ok(address) = normalise_address(address) else {
            continue;
        };
        if kind.starts_with(CONNECT_SERVICE) && !found.iter().any(|s| s.address == address) {
            found.push(WirelessService {
                name: name.to_string(),
                address,
            });
        }
    }
    found
}

#[cfg(test)]
mod tests;
