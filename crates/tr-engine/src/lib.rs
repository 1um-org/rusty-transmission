#![forbid(unsafe_code)]

#[doc(hidden)]
pub mod bandwidth;
#[doc(hidden)]
pub mod discovery;
#[doc(hidden)]
pub mod disk;
#[doc(hidden)]
pub mod error;
#[doc(hidden)]
pub mod log;
#[doc(hidden)]
pub mod net;
#[doc(hidden)]
pub mod peer;
#[doc(hidden)]
pub mod seams;
#[doc(hidden)]
pub mod session;
#[doc(hidden)]
pub mod spawner;
#[doc(hidden)]
pub mod stats;
#[doc(hidden)]
pub mod torrent;
#[doc(hidden)]
pub mod view;

#[cfg(test)]
mod seams_tests;

pub use bandwidth::{MAX_BANDWIDTH_GROUPS, MAX_GROUP_NAME_BYTES};
pub use disk::lock::{
    ConfigLock, SettingsRecovery, acquire_config_lock, acquire_config_lock_with_timeout,
    recover_settings_backup, write_settings_atomic,
};
pub use error::{EngineError, TorrentError};
pub use log::{LogEntry, LogRing};
pub use seams::{
    ClockMode, EngineSeams, EnvMode, HookInvocation, HookMode, HookRecorder, ManualClock,
    PrivacyProfile, RngMode, StorageRoots, UdpMode, VERSION, ValidatedRootPath, load_local_zone,
};

pub use session::{
    CloseReport, Engine, EngineConfig, EngineEvent, EngineHandle, EngineHandleError, TorrentAction,
};
pub use stats::telemetry::{RpcTelemetrySnapshot, bucket_ms, build_commit};
pub use view::{
    TorrentGetChunk, TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetReq, TorrentGetResult,
};
