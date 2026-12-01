#![forbid(unsafe_code)]

pub mod cli;
pub mod difftest;
pub mod disk_compat;
pub mod oracle;
pub mod rpc_diff;
pub mod swarm;
pub mod swarm_servers;
pub mod udp_relay;

#[cfg(test)]
mod udp_relay_tests;

#[derive(Debug, thiserror::Error)]
pub enum HarnessError {
    #[error("{0}")]
    Argument(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("{program} exited with {status}")]
    Child {
        program: &'static str,
        status: std::process::ExitStatus,
    },
}
