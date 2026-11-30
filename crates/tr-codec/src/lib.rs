#![forbid(unsafe_code)]

pub mod bencode;
pub mod bitfield;
pub mod blocklist;
pub mod clients;
pub mod compat;
pub mod crypto;
pub mod error;
pub mod geometry;
pub mod gzip;
pub mod ip;
pub mod json;
pub mod metainfo;
pub mod psl;
pub mod resume;
pub mod rpc_types;
pub mod settings_schema;
pub mod types;
pub mod tzif;
pub mod tzif_posix;
pub mod upnp_xml;
pub mod url;
pub mod wildmat;
pub mod wire;

pub use error::CodecError;
pub use types::{
    BoundedBody, CompactAddr, InfoHash, InfoHashV2, IpAddr, IpCidr, PeerId, Port, SocketAddr4,
    SocketAddr6, Style,
};

#[cfg(test)]
mod compat_tests;
#[cfg(test)]
mod crypto_tests;
#[cfg(test)]
mod misc_tests;
#[cfg(test)]
mod resume_blocklist_tests;
#[cfg(test)]
mod types_tests;
#[cfg(test)]
mod url_gzip_tests;
