#![forbid(unsafe_code)]

pub mod cli;
#[doc(hidden)]
pub mod config_load;
pub mod entrypoint;
pub mod healthcheck;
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
    #[error("config directory is unwritable: {0}")]
    ConfigUnwritable(std::path::PathBuf),
    #[error("RPC bind failed: {0}")]
    BindFailed(#[source] std::io::Error),
    #[error("healthcheck failed: {0}")]
    HealthcheckFailed(String),
    #[error(transparent)]
    Engine(#[from] tr_engine::EngineError),
}
