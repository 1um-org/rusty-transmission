//! Watch-directory input kinds, bounded reads, and request encoding (blocking; run off-reactor).

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use serde_json::{Value, json};
use tr_codec::CodecError;
use tr_codec::metainfo::parse_magnet;
use tr_codec::wire::MAX_METADATA_SIZE;
use tr_engine::EngineError;

pub(super) fn read_input(file: &mut File) -> Result<Vec<u8>, EngineError> {
    let mut bytes = Vec::new();
    file.take(MAX_METADATA_SIZE as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_METADATA_SIZE {
        return Err(CodecError::TooLarge {
            max: MAX_METADATA_SIZE,
        }
        .into());
    }
    Ok(bytes)
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Torrent,
    Magnet,
}

impl Input {
    pub(super) fn from_name(name: &OsStr) -> Option<Self> {
        if name.as_encoded_bytes().starts_with(b".") {
            return None;
        }
        let extension = Path::new(name).extension()?.to_str()?;
        if extension.eq_ignore_ascii_case("torrent") {
            Some(Self::Torrent)
        } else if extension.eq_ignore_ascii_case("magnet") {
            Some(Self::Magnet)
        } else {
            None
        }
    }

    pub(super) fn arguments(self, bytes: &[u8]) -> Result<Value, EngineError> {
        match self {
            Self::Torrent => Ok(json!({"metainfo": base64(bytes)})),
            Self::Magnet => {
                let link = std::str::from_utf8(bytes).map_err(io::Error::other)?.trim();
                parse_magnet(link)?;
                Ok(json!({"filename": link}))
            }
        }
    }
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let [first, rest @ ..] = chunk else {
            continue;
        };
        let second = rest.first().copied();
        let third = rest.get(1).copied();
        let values = [
            Some(first >> 2),
            Some(((first & 3) << 4) | (second.unwrap_or_default() >> 4)),
            second.map(|second| ((second & 15) << 2) | (third.unwrap_or_default() >> 6)),
            third.map(|third| third & 63),
        ];
        for value in values {
            let digit = value
                .and_then(|index| DIGITS.get(usize::from(index)))
                .copied();
            encoded.push(digit.map_or('=', char::from));
        }
    }
    encoded
}
