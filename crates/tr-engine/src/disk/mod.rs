//! Descriptor-relative storage and durable state files.

use std::path::PathBuf;

use tr_codec::InfoHash;

pub mod cache;
pub mod confined_fs;
mod confined_sync;
pub mod inout;
pub mod lock;
mod lock_recover;
pub mod open_files;
mod pool;
pub mod prealloc;
pub mod relocate;
mod relocate_fs;
mod relocate_guard;
mod relocate_journal;
mod relocate_same_fs;

#[cfg(test)]
mod disk_cache_tests;
#[cfg(test)]
mod disk_confine_tests;
#[cfg(test)]
mod disk_relocate_rollback_tests;

mod secret;

pub use crate::spawner::DiskJobKind;
pub use confined_fs::{ConfinedDir, FileIdentity, FileOpenOptions};
pub(crate) use secret::read_or_create_secret;

/// Durable relocation state shared by the storage and torrent state machines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveJournal {
    pub info_hash: InfoHash,
    pub source_root: PathBuf,
    pub destination_root: PathBuf,
    pub files: Vec<MoveFileEntry>,
    pub phase: MovePhase,
}

impl MoveJournal {
    pub fn file_name(&self) -> String {
        format!("{}.move.pending", self.info_hash.to_hex())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveFileEntry {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub expected_len: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovePhase {
    Copying,
    Verifying,
    UnlinkingSource,
}
