#![forbid(unsafe_code)]

pub mod bencode;
pub mod clients;
pub mod crypto;
pub mod error;
pub mod ip;
pub mod json;
pub mod metainfo;
pub mod resume;
pub mod types;
pub mod wire;

pub use error::CodecError;
pub use types::{
    BoundedBody, CompactAddr, InfoHash, InfoHashV2, IpAddr, IpCidr, PeerId, Port, SocketAddr4,
    SocketAddr6, Style,
};

#[cfg(test)]
mod crypto_tests;
#[cfg(test)]
mod types_tests;
