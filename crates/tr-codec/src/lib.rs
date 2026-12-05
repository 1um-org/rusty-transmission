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

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

pub fn base64_encode(input: &[u8]) -> String {
    STANDARD.encode(input)
}

pub fn base64_encode_into(input: &[u8], buf: &mut String) {
    STANDARD.encode_string(input, buf);
}

pub fn base64_decode_strict(s: &str) -> Result<Vec<u8>, CodecError> {
    if s.is_empty() {
        return Err(CodecError::Invalid("empty base64 string".into()));
    }
    STANDARD
        .decode(s.as_bytes())
        .map_err(|e| CodecError::Invalid(e.to_string()))
}

pub fn base64_decode_capped(s: &str, max: usize) -> Result<Vec<u8>, CodecError> {
    let bound = max.div_ceil(3).saturating_mul(4).saturating_add(4);
    let mut cleaned = Vec::with_capacity(s.len().min(bound));
    for &b in s.as_bytes() {
        if b != b' ' && b != b'\t' && b != b'\n' && b != b'\r' {
            cleaned.push(b);
        }
    }
    let decoded = STANDARD
        .decode(&cleaned)
        .map_err(|e| CodecError::Invalid(e.to_string()))?;
    if decoded.len() > max {
        return Err(CodecError::TooLarge { max });
    }
    Ok(decoded)
}

#[cfg(test)]
mod base64_codec_tests {
    use super::*;

    #[test]
    fn test_base64_exports() {
        let enc = base64_encode(b"hello");
        assert_eq!(enc, "aGVsbG8=");
        let mut buf = String::new();
        base64_encode_into(b"world", &mut buf);
        assert_eq!(buf, "d29ybGQ=");

        assert_eq!(
            base64_decode_strict("aGVsbG8=").as_deref(),
            Ok(b"hello".as_slice())
        );
        assert!(base64_decode_strict("").is_err());
        assert!(base64_decode_strict("aGVsbG8 =").is_err()); // space not allowed in strict

        let padded = " aGVs bG8= \n";
        assert_eq!(
            base64_decode_capped(padded, 5).as_deref(),
            Ok(b"hello".as_slice())
        );
        assert_eq!(
            base64_decode_capped(padded, 4),
            Err(CodecError::TooLarge { max: 4 })
        );
    }
}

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
