#![forbid(unsafe_code)]

//! Transmission daemon library entrypoints, runtime, and RPC server.

pub mod cli;
#[doc(hidden)]
pub mod config_load;
pub mod entrypoint;
mod exit_reason;
pub mod healthcheck;
pub mod panic_report;
mod peer_port_file;
pub mod rpc;
#[doc(hidden)]
pub mod run;
#[doc(hidden)]
pub mod signals;
#[doc(hidden)]
pub mod watchdir;

#[cfg(test)]
mod cli_tests;
#[cfg(test)]
mod entrypoint_tests;
#[cfg(test)]
mod entrypoint_tests_volumes;
#[cfg(test)]
mod panic_report_tests;
#[cfg(test)]
#[path = "../../tr-engine/src/seams/temp_root.rs"]
mod temp_root;
#[cfg(test)]
mod watchdir_tests;
#[cfg(test)]
mod watchdir_tests_links;

#[derive(Debug, thiserror::Error)]
pub enum DaemonError {
    #[error(transparent)]
    Cli(#[from] cli::CliError),
    #[error(
        "expected user {expected_uid}:{expected_gid} but running as {uid}:{gid}. \
         Use docker run --user {expected_uid}:{expected_gid}"
    )]
    UidGidMismatch {
        expected_uid: u32,
        expected_gid: u32,
        uid: u32,
        gid: u32,
    },
    #[error(
        "{} is not writable by uid {uid} gid {gid} ({found}). Fix the host folder mapped to {}: \
         on Unraid run Tools > Docker Safe New Perms, or chown -R {uid}:{gid} <host folder>",
        .path.display(), .path.display()
    )]
    DirUnwritable {
        path: std::path::PathBuf,
        uid: u32,
        gid: u32,
        found: String,
    },
    #[error("RPC bind failed: {0}")]
    BindFailed(#[source] std::io::Error),
    #[error("healthcheck failed: {0}")]
    HealthcheckFailed(String),
    #[error(transparent)]
    Engine(#[from] tr_engine::EngineError),
}
