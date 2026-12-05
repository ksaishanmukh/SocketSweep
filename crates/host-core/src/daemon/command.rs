//! The daemon's command line: the roots it may scan, quoting, and the launch
//! command with the token in its environment.

use socketsweep_wire::{token_to_hex, Token, TOKEN_ENV};

use super::{LaunchError, DEFAULT_ROOT, DEVICE_BIN, DEVICE_LOG};

/// Accept `root` only if it is a storage root a phone exposes: `/sdcard`,
/// `/storage/emulated/<user>`, or another volume at `/storage/<name>` (see
/// [`is_volume_name`]). It goes on the daemon's command line, so anything
/// else is refused rather than interpreted.
pub fn check_root(root: &str) -> Result<(), LaunchError> {
    fn is_user_storage(rest: &str) -> bool {
        !rest.is_empty() && rest.len() <= 9 && rest.bytes().all(|b| b.is_ascii_digit())
    }
    let ok = root == DEFAULT_ROOT
        || root
            .strip_prefix("/storage/emulated/")
            .is_some_and(is_user_storage)
        || root.strip_prefix("/storage/").is_some_and(is_volume_name);
    if ok {
        Ok(())
    } else {
        Err(LaunchError::BadRoot(format!(
            "Cannot scan {root:?}. Choose /sdcard, /storage/emulated/<user>, or a card or drive at /storage/XXXX-XXXX."
        )))
    }
}

/// How the phone names a removable volume's folder under `/storage`: the
/// file system's serial (`1A2B-3C4D`, FAT and exFAT), its UUID (`8-4-4-4-12`
/// hex digits: ext4, or a card the phone adopted) or an NTFS serial (16 hex
/// digits). A fixed shape, so it can sit on a command line.
pub fn is_volume_name(name: &str) -> bool {
    fn hex_groups(name: &str, sizes: &[usize]) -> bool {
        let mut groups = name.split('-');
        sizes.iter().all(|&n| {
            groups
                .next()
                .is_some_and(|g| g.len() == n && g.bytes().all(|b| b.is_ascii_hexdigit()))
        }) && groups.next().is_none()
    }
    hex_groups(name, &[4, 4]) || hex_groups(name, &[8, 4, 4, 4, 12]) || hex_groups(name, &[16])
}

/// Quote `s` as one word for `sh`.
pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// The command that starts the daemon in the background. The token travels
/// in the environment, never argv, where other apps could read it.
pub fn launch_command(token: &Token, socket: &str, root: &str) -> String {
    format!(
        "{TOKEN_ENV}={} nohup {DEVICE_BIN} --socket {} --root {} </dev/null >/dev/null 2>{DEVICE_LOG} &",
        token_to_hex(token),
        shell_quote(socket),
        shell_quote(root),
    )
}

/// What [`launch_command`] carries, for fake daemons that play the phone's
/// shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchCommand {
    pub token_hex: String,
    pub socket: String,
    pub root: String,
}

/// Read back a [`launch_command`]; `None` for any other command.
pub fn parse_launch_command(command: &str) -> Option<LaunchCommand> {
    let rest = command.strip_prefix(TOKEN_ENV)?.strip_prefix('=')?;
    let (token_hex, rest) = rest.split_once(' ')?;
    let rest = rest.strip_prefix("nohup ")?.strip_prefix(DEVICE_BIN)?;
    let rest = rest.strip_prefix(" --socket ")?;
    let (socket, rest) = take_quoted(rest)?;
    let rest = rest.strip_prefix(" --root ")?;
    let (root, _) = take_quoted(rest)?;
    Some(LaunchCommand {
        token_hex: token_hex.to_string(),
        socket,
        root,
    })
}

/// One word quoted by [`shell_quote`], and what follows it.
pub(super) fn take_quoted(s: &str) -> Option<(String, &str)> {
    let mut rest = s.strip_prefix('\'')?;
    let mut out = String::new();
    loop {
        let end = rest.find('\'')?;
        out.push_str(&rest[..end]);
        rest = &rest[end + 1..];
        match rest.strip_prefix(r"\''") {
            Some(after) => {
                out.push('\'');
                rest = after;
            }
            None => return Some((out, rest)),
        }
    }
}
