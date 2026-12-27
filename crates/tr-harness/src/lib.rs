#![forbid(unsafe_code)]

pub mod bench;
pub mod cli;
pub mod difftest;
pub mod disk_compat;
pub mod docker_smoke;
pub(crate) mod docker_util;
pub mod netns_pcap;
#[cfg(test)]
mod netns_pcap_tests;
pub mod oracle;
pub mod privacy_netns;
mod privacy_stubs;
pub mod real_torrent;
pub mod rpc_diff;
pub mod soak;
pub mod swarm;
pub mod swarm_servers;
#[path = "../../tr-engine/src/seams/temp_root.rs"]
mod temp_root;
pub mod udp_relay;

#[cfg(test)]
mod udp_relay_tests;

#[derive(Debug, thiserror::Error)]
pub enum HarnessError {
    #[error("privacy vector V{vector}: {detail}")]
    Privacy { vector: u8, detail: String },
    #[error("{0}")]
    Argument(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Engine(#[from] tr_engine::EngineError),
    #[error("{program} exited with {status}")]
    Child {
        program: &'static str,
        status: std::process::ExitStatus,
    },
}
