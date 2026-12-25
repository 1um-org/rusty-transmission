//! Tolerant readers for replies that are usable but not strictly well-formed.

use tr_codec::bencode::BencValue;

/// A human-readable message; not every tracker sends UTF-8.
pub(super) fn text(value: &BencValue, key: &[u8]) -> Option<String> {
    Some(String::from_utf8_lossy(value.get(key)?.as_bytes()?).into_owned())
}

/// The complete `size`-byte records of a compact peer list, without a cut-off last one.
pub(super) fn whole(bytes: &[u8], size: usize) -> &[u8] {
    let cut = bytes.chunks_exact(size).remainder().len();
    bytes.get(..bytes.len() - cut).unwrap_or_default()
}
