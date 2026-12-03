//! Dev-only: timing, the seeded fixture and the end-to-end test, run against
//! a real phone or an emulator over adb.
//!
//! - [`time`]: full scans timed from the host (total, skeleton, first
//!   listing), optionally opening one folder mid-scan to time its answer.
//!   It drives host-core's [`Client`](socketsweep_host_core::Client)
//!   directly, because it needs the raw events with their arrival times.
//! - [`fixture`]: the seeded fixture tree (50,000 files, 3,000 directories,
//!   one 30,000-file directory), as a `SimFs` and as a tar archive pushed to
//!   the phone.
//! - [`e2e`]: connect, scan, focus, delete, copy and disconnect through
//!   host-core's [`App`](socketsweep_host_core::App), as the GUI does.
//!
//! The binary is `socketsweep-bench`; run it with `--help`.

pub mod device;
pub mod e2e;
pub mod fixture;
pub mod record;
pub mod time;
