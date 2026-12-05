//! The [`Transport`] calls, over the adb server.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use socketsweep_transport::{
    Device, DeviceInfo, Duplex, Output, Result, Transport, TransportError, WirelessService,
};

use crate::devices::{parse_device_info, parse_devices_long, DeviceLine};
use crate::errors::wire_to_error;
use crate::wire::{
    read_shell_v2, request, sync_header, sync_recv, sync_send, RecvError, WireError,
    SHELL_CLOSE_STDIN,
};
use crate::{AdbTransport, IO_TIMEOUT, PULL_TIMEOUT, PUSH_TIMEOUT};

impl Transport for AdbTransport {
    fn devices(&self) -> Result<Vec<Device>> {
        let listing = self.host_query("host:devices-l")?;
        Ok(parse_devices_long(&listing)
            .into_iter()
            .map(DeviceLine::into_device)
            .collect())
    }

    fn device_info(&self, serial: &str) -> Result<DeviceInfo> {
        let out = self.shell(
            serial,
            "getprop ro.build.version.sdk; getprop ro.product.cpu.abi; getprop ro.product.model",
        )?;
        let text = out.stdout_text();
        parse_device_info(&text, serial).ok_or_else(|| {
            TransportError::Protocol(format!(
                "device {serial} did not report its Android version and CPU type (got {:?})",
                text.trim()
            ))
        })
    }

    fn shell(&self, serial: &str, command: &str) -> Result<Output> {
        let fail = |e: WireError| wire_to_error(e, &format!("adb shell {command}"));

        // Shell protocol v2 carries stdout, stderr and the exit code
        // separately; every supported Android (API 30+) has it.
        let mut stream = self.transport(serial, IO_TIMEOUT)?;
        request(&mut stream, &format!("shell,v2,raw:{command}")).map_err(fail)?;
        // Nothing is ever sent on stdin; closing it stops a command that
        // reads stdin from waiting on us.
        stream
            .write_all(&[SHELL_CLOSE_STDIN, 0, 0, 0, 0])
            .map_err(|e| fail(e.into()))?;
        let out = read_shell_v2(&mut stream).map_err(fail)?;
        Ok(Output {
            stdout: out.stdout,
            stderr: out.stderr,
            exit: out.exit.map(i32::from),
        })
    }

    fn push(&self, serial: &str, local: &Path, remote: &str, mode: u32) -> Result<()> {
        let mut file = File::open(local).map_err(|source| TransportError::Local {
            path: local.to_path_buf(),
            source,
        })?;
        let fail = |e: WireError| wire_to_error(e, &format!("Cannot push to {remote}"));

        let mut stream = self.transport(serial, PUSH_TIMEOUT)?;
        request(&mut stream, "sync:").map_err(fail)?;
        sync_send(&mut stream, &mut file, remote, mode).map_err(fail)?;
        // Ends the sync session cleanly; the file is already on the phone.
        let _ = stream.write_all(&sync_header(b"QUIT", 0));
        Ok(())
    }

    fn pull(
        &self,
        serial: &str,
        remote: &[u8],
        local: &Path,
        progress: &mut dyn FnMut(u64),
    ) -> Result<u64> {
        let shown = String::from_utf8_lossy(remote).into_owned();
        let mut stream = self.transport(serial, PULL_TIMEOUT)?;
        request(&mut stream, "sync:")
            .map_err(|e| wire_to_error(e, &format!("Cannot pull {shown}")))?;

        let local_err = |source: io::Error| TransportError::Local {
            path: local.to_path_buf(),
            source,
        };
        let mut part = local.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);
        let mut file = File::create(&part).map_err(local_err)?;

        let result = sync_recv(&mut stream, remote, &mut file, progress)
            .map_err(|e| match e {
                RecvError::Wire(w) => wire_to_error(w, &format!("Cannot pull {shown}")),
                RecvError::Sink(source) => local_err(source),
            })
            .and_then(|(n, mtime)| file.flush().map(|()| (n, mtime)).map_err(local_err));
        drop(file);
        match result {
            Ok((n, mtime)) => {
                if let Err(e) = fs::rename(&part, local) {
                    let _ = fs::remove_file(&part);
                    return Err(local_err(e));
                }
                set_mtime(local, mtime);
                let _ = stream.write_all(&sync_header(b"QUIT", 0));
                Ok(n)
            }
            Err(e) => {
                let _ = fs::remove_file(&part);
                Err(e)
            }
        }
    }

    fn open_tunnel(&self, serial: &str, name: &str) -> Result<Box<dyn Duplex>> {
        let mut stream = self.transport(serial, IO_TIMEOUT)?;
        request(&mut stream, &format!("localabstract:{name}"))
            .map_err(|e| wire_to_error(e, &format!("Cannot reach the daemon socket {name}")))?;
        // From here the connection is the daemon's byte stream, and the caller
        // owns its timeouts: blocking until told otherwise.
        stream.set_read_timeout(None)?;
        stream.set_write_timeout(None)?;
        Ok(Box::new(stream))
    }

    fn pair(&self, address: &str, code: &str) -> Result<()> {
        self.pair_device(address, code)
    }

    fn connect_wireless(&self, address: &str) -> Result<()> {
        self.connect_device(address)
    }

    fn wireless_services(&self) -> Result<Vec<WirelessService>> {
        self.mdns_services()
    }
}

/// Give a pulled file the phone's mtime (Unix seconds; 0 means unknown).
/// Best effort: a copy with the wrong mtime is still a copy.
fn set_mtime(local: &Path, mtime: u32) {
    if mtime == 0 {
        return;
    }
    if let Ok(f) = File::options().write(true).open(local) {
        let _ = f.set_modified(UNIX_EPOCH + Duration::from_secs(u64::from(mtime)));
    }
}
