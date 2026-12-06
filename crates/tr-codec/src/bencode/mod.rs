//! Iterative, depth-bounded Bencode encoder and decoder.

pub mod decode;
pub mod encode;

use std::collections::BTreeMap;

/// Default nesting limit for general Bencode payloads.
pub const MAX_DEPTH_DEFAULT: usize = 512;
/// Nesting limit for `.torrent` metainfo files.
pub const MAX_DEPTH_METAINFO: usize = 32;
/// Nesting limit for tracker HTTP/UDP response payloads.
pub const MAX_DEPTH_TRACKER: usize = 8;

pub use decode::{
    BencEvent, BencVisitor, MAX_NODES_NETWORK, decode, decode_budget, decode_prefix,
    decode_prefix_budget, decode_stream,
};
pub use encode::{encode, encode_into};

/// Owned Bencode DOM value.
///
/// Dictionary keys are stored in a [`BTreeMap`] so encoding always emits
/// canonical lexicographically sorted keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BencValue {
    /// Signed 64-bit Bencode integer (`i<n>e`).
    Int(i64),
    /// Raw byte string (`<len>:<bytes>`).
    Bytes(Vec<u8>),
    /// Ordered list of Bencode values (`l...e`).
    List(Vec<BencValue>),
    /// Sorted dictionary mapping byte-string keys to Bencode values (`d...e`).
    Dict(BTreeMap<Vec<u8>, BencValue>),
}

impl BencValue {
    /// Returns the integer value if this is [`BencValue::Int`].
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// Returns the byte slice if this is [`BencValue::Bytes`].
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(b) => Some(b),
            _ => None,
        }
    }

    /// Returns a UTF-8 string slice if this is [`BencValue::Bytes`] with valid UTF-8.
    pub fn as_str(&self) -> Option<&str> {
        self.as_bytes().and_then(|b| core::str::from_utf8(b).ok())
    }

    /// Returns the element slice if this is [`BencValue::List`].
    pub fn as_list(&self) -> Option<&[BencValue]> {
        match self {
            Self::List(items) => Some(items),
            _ => None,
        }
    }

    /// Returns the dictionary map if this is [`BencValue::Dict`].
    pub fn as_dict(&self) -> Option<&BTreeMap<Vec<u8>, BencValue>> {
        match self {
            Self::Dict(map) => Some(map),
            _ => None,
        }
    }

    /// Returns a mutable dictionary map if this is [`BencValue::Dict`].
    pub fn as_dict_mut(&mut self) -> Option<&mut BTreeMap<Vec<u8>, BencValue>> {
        match self {
            Self::Dict(map) => Some(map),
            _ => None,
        }
    }

    /// Looks up `key` if this is [`BencValue::Dict`].
    pub fn get(&self, key: &[u8]) -> Option<&BencValue> {
        self.as_dict().and_then(|map| map.get(key))
    }
}
