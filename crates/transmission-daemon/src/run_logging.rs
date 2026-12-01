//! LogRing registration and rotating the configured logfile.

use std::fs::{File, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use log::LevelFilter;
use tr_engine::{EngineConfig, LogRing};

pub(super) struct LogOutput {
    ring: Option<LogRing>,
    file: Option<File>,
}

impl LogOutput {
    pub(super) fn open(path: Option<&Path>) -> io::Result<Self> {
        Ok(Self {
            ring: None,
            file: path.map(open_file).transpose()?,
        })
    }

    pub(super) fn register(&mut self, ring: LogRing, level: LevelFilter) -> io::Result<()> {
        ring.set_level(level);
        ring.set_queue_enabled(self.file.is_some());
        ring.register().map_err(io::Error::other)?;
        self.ring = Some(ring);
        Ok(())
    }

    pub(super) fn set_level(&self, level: LevelFilter) {
        if let Some(ring) = &self.ring {
            ring.set_level(level);
        }
    }

    pub(super) fn reopen(&mut self, path: Option<&Path>) {
        let Some(path) = path else { return };
        self.flush();
        match open_file(path) {
            Ok(file) => {
                self.file = Some(file);
                if let Some(ring) = &self.ring {
                    ring.set_queue_enabled(true);
                }
            }
            Err(error) => log::warn!("Logfile reopen failed: {error}"),
        }
    }

    pub(super) fn flush(&mut self) {
        if let (Some(ring), Some(file)) = (&self.ring, &mut self.file)
            && let Err(error) = ring.drain().into_iter().try_for_each(|entry| {
                writeln!(
                    file,
                    "{} {} {}: {}",
                    entry.timestamp, entry.level, entry.target, entry.message
                )
            })
        {
            ring.set_queue_enabled(false);
            self.file = None;
            log::warn!("Logfile write failed: {error}");
        }
    }
}

fn open_file(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .append(true)
        .create(true)
        .custom_flags(nix::libc::O_NONBLOCK)
        .open(path)
}

pub(super) fn log_level(config: &EngineConfig) -> LevelFilter {
    match config
        .raw_settings
        .get("message_level")
        .and_then(serde_json::Value::as_i64)
    {
        Some(0) => LevelFilter::Off,
        Some(1 | 2) => LevelFilter::Error,
        Some(3) => LevelFilter::Warn,
        Some(5) => LevelFilter::Debug,
        Some(6..) => LevelFilter::Trace,
        _ => LevelFilter::Info,
    }
}
