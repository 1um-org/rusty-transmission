use std::{io, path::PathBuf};

use thiserror::Error;
use tr_codec::CodecError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("another process is using the configuration directory")]
    ConfigLockContended,
    #[error("settings.json is corrupt and no usable backup is available")]
    ConfigCorrupt,
    #[error("blocked by the privacy profile: {0}")]
    PrivacyBlocked(String),
    #[error("the CPU is below the TLS provider's minimum feature level")]
    TlsCpuFloor,
    #[error("path escapes confined storage: {0:?}")]
    PathEscape(PathBuf),
    #[error("invalid URL: {0}")]
    InvalidUrl(String),
    #[error("proxy rejected: {0}")]
    ProxyRejected(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Codec(#[from] CodecError),
}

#[derive(Debug, Error)]
pub enum TorrentError {
    #[error("torrent already exists")]
    Duplicate,
    #[error("torrent not found")]
    NotFound,
    #[error("unsupported URL scheme: {0}")]
    UnsupportedUrlScheme(String),
    #[error("torrent storage: {0}")]
    Storage(#[from] EngineError),
    #[error("torrent verification aborted")]
    VerifyAborted,
    #[error("torrent relocation failed: {0}")]
    RelocateFailed(String),
    #[error("invalid torrent state: {0}")]
    InvalidState(String),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("invalid metadata: {0}")]
    InvalidMetadata(String),
    #[error("metadata info hash mismatch")]
    MetadataHashMismatch,
}
