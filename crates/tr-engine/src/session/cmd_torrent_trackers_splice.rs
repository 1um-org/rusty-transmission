//! Splices tracker keys into raw bencoded metainfo without decoding the whole document.

use std::collections::{BTreeMap, VecDeque};

use tr_codec::bencode::{BencValue, encode_into};
use tr_codec::metainfo::AnnounceList;

use crate::error::EngineError;

use super::invalid;

const MAX_DEPTH: usize = 512;

/// Returns the end offset of the bencoded value starting at `start`.
fn skip_value(data: &[u8], start: usize) -> Option<usize> {
    let (mut pos, mut depth) = (start, 0usize);
    loop {
        match *data.get(pos)? {
            b'd' | b'l' => {
                depth += 1;
                pos += 1;
                if depth > MAX_DEPTH {
                    return None;
                }
            }
            b'e' => {
                depth = depth.checked_sub(1)?;
                pos += 1;
            }
            b'i' => pos += data.get(pos..)?.iter().position(|&b| b == b'e')? + 1,
            b'0'..=b'9' => {
                let colon = pos + data.get(pos..)?.iter().position(|&b| b == b':')?;
                let len: usize = std::str::from_utf8(data.get(pos..colon)?)
                    .ok()?
                    .parse()
                    .ok()?;
                pos = colon.checked_add(1)?.checked_add(len)?;
                data.get(..pos)?;
            }
            _ => return None,
        }
        if depth == 0 {
            return Some(pos);
        }
    }
}

fn key_text(data: &[u8], range: (usize, usize)) -> Option<&[u8]> {
    let raw = data.get(range.0..range.1)?;
    let colon = raw.iter().position(|&b| b == b':')?;
    raw.get(colon + 1..)
}

fn string(value: &str) -> BencValue {
    BencValue::Bytes(value.as_bytes().to_vec())
}

fn tracker_entries(trackers: &AnnounceList) -> VecDeque<(&'static [u8], Vec<u8>)> {
    let mut out = VecDeque::new();
    let Some(first) = trackers.entries().first() else {
        return out;
    };
    let mut tiers: BTreeMap<u32, Vec<BencValue>> = BTreeMap::new();
    for tracker in trackers.entries() {
        let tier = tiers.entry(tracker.tier).or_default();
        tier.push(string(&tracker.announce));
    }
    let list = BencValue::List(tiers.into_values().map(BencValue::List).collect());
    for (key, value) in [
        (b"announce".as_slice(), string(&first.announce)),
        (b"announce-list".as_slice(), list),
    ] {
        let mut raw = Vec::new();
        encode_into(&BencValue::Bytes(key.to_vec()), &mut raw);
        encode_into(&value, &mut raw);
        out.push_back((key, raw));
    }
    out
}

/// Replaces `announce` / `announce-list` while copying every other top-level entry verbatim.
pub(super) fn splice_tracker_list(
    original: &[u8],
    trackers: &AnnounceList,
) -> Result<Vec<u8>, EngineError> {
    let bad = || invalid("invalid metainfo dictionary");
    if original.first() != Some(&b'd') {
        return Err(bad());
    }
    let mut extras = tracker_entries(trackers);
    let mut out = Vec::with_capacity(original.len().saturating_add(256));
    out.push(b'd');
    let mut pos = 1;
    while original.get(pos) != Some(&b'e') {
        let key_end = skip_value(original, pos).ok_or_else(bad)?;
        let end = skip_value(original, key_end).ok_or_else(bad)?;
        let key = key_text(original, (pos, key_end)).ok_or_else(bad)?;
        let entry = original.get(pos..end).ok_or_else(bad)?;
        pos = end;
        if key == b"announce" || key == b"announce-list" {
            continue;
        }
        while extras.front().is_some_and(|e| e.0 < key) {
            if let Some((_, raw)) = extras.pop_front() {
                out.extend_from_slice(&raw);
            }
        }
        out.extend_from_slice(entry);
    }
    for (_, raw) in extras {
        out.extend_from_slice(&raw);
    }
    out.push(b'e');
    Ok(out)
}
