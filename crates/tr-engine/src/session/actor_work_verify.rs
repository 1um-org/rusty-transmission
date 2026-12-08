//! Verification slot and the work item that travels to the blocking pool.

use std::path::PathBuf;

use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::torrent::TorrentId;
use crate::torrent::verify::{VerifyCursor, VerifyStep, VerifyTarget};

type Res<T> = Result<T, EngineError>;

#[derive(Default)]
pub(in crate::session::actor) enum VerifySlot {
    #[default]
    Idle,
    Running(TorrentId, f64, u64),
    Paused(TorrentId, u64, Box<VerifyWork>),
}
impl VerifySlot {
    pub(in crate::session::actor) fn progress(&self, id: TorrentId) -> f64 {
        match self {
            Self::Running(rid, p, _) if *rid == id => p.clamp(0.0, 1.0),
            Self::Paused(pid, _, w) if *pid == id => w.progress().clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}
pub(in crate::session::actor) type VerifyOut = (
    Option<Box<VerifyWork>>,
    VerifyStep,
    Option<bool>,
    Option<PathBuf>,
    u64,
);
pub(in crate::session::actor) struct VerifyCompletion {
    pub(in crate::session::actor) id: TorrentId,
    pub(in crate::session::actor) generation: u64,
    pub(in crate::session::actor) result: Res<VerifyOut>,
}
pub(in crate::session::actor) struct VerifyWork {
    pub(in crate::session::actor) target: VerifyTarget,
    pub(in crate::session::actor) cursor: VerifyCursor,
    pub(in crate::session::actor) files: OpenFiles,
    pub(in crate::session::actor) buf: Vec<u8>,
    pub(in crate::session::actor) root_path: PathBuf,
}
impl VerifyWork {
    pub(in crate::session::actor) fn progress(&self) -> f64 {
        self.cursor.progress(&self.target)
    }
}
