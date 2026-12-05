//! Connecting to a phone over Wi-Fi: pairing, connecting and discovery.
//!
//! The transport does the talking; this checks the input first, so a typo
//! is `Invalid` instead of a round trip to adb, and words the failures. None
//! of it takes the busy slot: pairing a phone must not wait for a scan of
//! another one, and changes nothing a session depends on.
//!
//! The pairing code is a credential. It lives in the request for the length
//! of one call and is never logged, stored or put in an error.

use socketsweep_gui_contract::{ConnectWirelessRequest, ErrorCode, PairRequest, WirelessService};
use socketsweep_transport::{normalise_address, normalise_code};

use super::errors::{err, transport_err, CmdResult};
use super::App;

impl App {
    /// Pair with the phone showing its pairing screen at `request.address`.
    pub fn pair_device(&self, request: PairRequest) -> CmdResult<()> {
        let address =
            normalise_address(&request.address).map_err(|m| err(ErrorCode::Invalid, m))?;
        let code = normalise_code(&request.code).map_err(|m| err(ErrorCode::Invalid, m))?;
        self.inner
            .transport()?
            .pair(&address, &code)
            .map_err(transport_err)?;
        tracing::info!("paired with {address}");
        Ok(())
    }

    /// Connect to a paired phone at `request.address`; it is then in the
    /// device list under that address.
    pub fn connect_wireless(&self, request: ConnectWirelessRequest) -> CmdResult<()> {
        let address =
            normalise_address(&request.address).map_err(|m| err(ErrorCode::Invalid, m))?;
        self.inner
            .transport()?
            .connect_wireless(&address)
            .map_err(transport_err)?;
        tracing::info!("connected to {address} over Wi-Fi");
        Ok(())
    }

    /// Phones advertising wireless debugging on the network. Not being able
    /// to look is an empty list, never an error: the address can be typed.
    pub fn wireless_services(&self) -> CmdResult<Vec<WirelessService>> {
        let Ok(transport) = self.inner.transport() else {
            return Ok(Vec::new());
        };
        let found = transport.wireless_services().unwrap_or_else(|e| {
            tracing::debug!("could not look for phones on the network: {e}");
            Vec::new()
        });
        Ok(found
            .into_iter()
            .map(|s| WirelessService {
                name: s.name,
                address: s.address,
            })
            .collect())
    }
}
