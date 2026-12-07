//! Process signal and systemd notification interfaces.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::os::fd::AsRawFd as _;
#[cfg(target_os = "linux")]
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};

use nix::sys::socket::{MsgFlags, UnixAddr, sendto};
use tokio::signal::unix::{Signal, SignalKind, signal};
use tr_engine::{EngineConfig, EnvMode};

pub(crate) enum SignalEvent {
    Reload,
    Stop,
}

pub(crate) struct Signals {
    interrupt: Signal,
    terminate: Signal,
    hangup: Signal,
}

impl Signals {
    pub(crate) fn new() -> io::Result<Self> {
        Ok(Self {
            interrupt: signal(SignalKind::interrupt())?,
            terminate: signal(SignalKind::terminate())?,
            hangup: signal(SignalKind::hangup())?,
        })
    }

    pub(crate) async fn next(&mut self) -> SignalEvent {
        tokio::select! {
            biased;
            _ = self.interrupt.recv() => SignalEvent::Stop,
            _ = self.terminate.recv() => SignalEvent::Stop,
            event = self.hangup.recv() => {
                if event.is_some() { SignalEvent::Reload } else { SignalEvent::Stop }
            }
        }
    }
}

pub fn set_no_new_privs() -> io::Result<()> {
    #[cfg(target_os = "linux")]
    nix::sys::prctl::set_no_new_privs()?;
    Ok(())
}

pub(crate) fn protect_process() -> io::Result<()> {
    #[cfg(target_os = "linux")]
    nix::sys::prctl::set_dumpable(false)?;
    Ok(())
}

pub(crate) fn apply_umask(config: &EngineConfig) {
    let Some(value) = config.raw_settings.get("umask") else {
        return;
    };
    let mode = value
        .as_str()
        .and_then(|text| nix::libc::mode_t::from_str_radix(text, 8).ok())
        .or_else(|| nix::libc::mode_t::try_from(value.as_u64()?).ok());
    if let Some(mode) = mode.filter(|mode| *mode <= 0o777) {
        nix::sys::stat::umask(nix::sys::stat::Mode::from_bits_truncate(mode));
    }
}

pub(crate) fn notify(env: &EnvMode, message: &str) {
    let Some(path) = env.var_os("NOTIFY_SOCKET") else {
        return;
    };
    if let Err(error) = notify_to(&path, message) {
        log::debug!("systemd notification failed: {error}");
    }
}

fn notify_to(path: &OsStr, message: &str) -> io::Result<()> {
    let path = notify_address(path)?;
    let socket = UnixDatagram::unbound()?;
    socket.set_nonblocking(true)?;
    sendto(
        socket.as_raw_fd(),
        message.as_bytes(),
        &path,
        MsgFlags::empty(),
    )?;
    Ok(())
}

fn notify_address(value: &OsStr) -> nix::Result<UnixAddr> {
    #[cfg(target_os = "linux")]
    if let Some(name) = value.as_bytes().strip_prefix(b"@") {
        return UnixAddr::new_abstract(name);
    }
    UnixAddr::new(Path::new(value))
}

pub(crate) struct PidFile {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl PidFile {
    pub(crate) fn from_config(config: &EngineConfig) -> io::Result<Option<Self>> {
        config
            .raw_settings
            .get("pidfile")
            .and_then(serde_json::Value::as_str)
            .filter(|path| !path.is_empty())
            .map(Path::new)
            .map(Self::create)
            .transpose()
    }

    fn create(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
            .open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "pidfile is not a regular file",
            ));
        }
        let guard = Self {
            path: path.into(),
            device: metadata.dev(),
            inode: metadata.ino(),
        };
        write!(file, "{}", std::process::id())?;
        Ok(guard)
    }
}

impl Drop for PidFile {
    fn drop(&mut self) {
        if fs::symlink_metadata(&self.path)
            .is_ok_and(|metadata| metadata.dev() == self.device && metadata.ino() == self.inode)
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::set_no_new_privs;

    #[test]
    fn no_new_privs_succeeds() -> std::io::Result<()> {
        set_no_new_privs()?;
        #[cfg(target_os = "linux")]
        assert!(nix::sys::prctl::get_no_new_privs()?);
        Ok(())
    }
}
