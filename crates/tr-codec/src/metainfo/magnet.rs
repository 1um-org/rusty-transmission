use std::collections::{BTreeMap, VecDeque};

use super::{AnnounceList, TorrentMetainfo, convert_utf8};
use crate::bencode::{self, BencValue, MAX_DEPTH_METAINFO};
use crate::url::{self, Url};
use crate::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};
use crate::{CodecError, InfoHash, InfoHashV2, crypto};

const MIN_REPEAT_INTERVAL_SECS: i64 = 3;

#[rustfmt::skip]
const BASE32_LUT: [u8; 80] = [
    0xFF, 0xFF, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
    0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
    0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
];

fn inv(msg: &'static str) -> CodecError {
    CodecError::Invalid(msg.into())
}

fn check(cond: bool, msg: &'static str) -> Result<(), CodecError> {
    cond.then_some(()).ok_or_else(|| inv(msg))
}

fn trim_c_ws(s: &str) -> &str {
    s.trim_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r'))
}

/// Parsed fields from a BitTorrent magnet URI or bare info-hash shorthand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MagnetMetainfo {
    pub info_hash: Option<InfoHash>,
    pub info_hash_v2: Option<InfoHashV2>,
    pub name: String,
    pub announce_list: AnnounceList,
    pub webseeds: Vec<String>,
}

impl MagnetMetainfo {
    pub fn to_magnet(&self) -> Option<String> {
        let ih = self.info_hash?;
        Some(format_magnet(
            ih,
            &self.name,
            &self.announce_list,
            &self.webseeds,
        ))
    }
}

pub(crate) fn format_magnet(
    info_hash: InfoHash,
    name: &str,
    announce_list: &AnnounceList,
    webseeds: &[String],
) -> String {
    let mut out = format!("magnet:?xt=urn:btih:{}", info_hash.to_hex());
    let mut push = |tag: &str, val: &str| {
        out.push_str(tag);
        out.push_str(&url::percent_encode(val.as_bytes(), true));
    };
    (!name.is_empty()).then(|| push("&dn=", name));
    for entry in announce_list.entries() {
        push("&tr=", &entry.announce);
    }
    for ws in webseeds {
        push("&ws=", ws);
    }
    out
}

fn parse_base32_hash(s: &str) -> Option<InfoHash> {
    (s.len() == 32).then_some(())?;
    let (mut out, mut acc, mut bits, mut idx) = ([0u8; 20], 0u16, 0u8, 0usize);
    for b in s.bytes() {
        let &digit = BASE32_LUT.get(usize::from(b.checked_sub(b'0')?))?;
        (digit != 0xFF).then_some(())?;
        acc = (acc << 5) | u16::from(digit);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            *out.get_mut(idx)? = (acc >> bits) as u8;
            idx += 1;
        }
    }
    Some(InfoHash::from_bytes(out))
}

fn parse_v1_hash(s: &str) -> Option<InfoHash> {
    InfoHash::from_hex(s).ok().or_else(|| parse_base32_hash(s))
}

fn apply_xt(mm: &mut MagnetMetainfo, val: &str) -> bool {
    if let Some(ih) = val.strip_prefix("urn:btih:").and_then(parse_v1_hash) {
        mm.info_hash = Some(ih);
        return true;
    }
    let v2 = val
        .strip_prefix("urn:btmh:1220")
        .and_then(|h| InfoHashV2::from_hex(h).ok());
    if let Some(ih2) = v2 {
        mm.info_hash_v2 = Some(ih2);
        return true;
    }
    false
}

/// Parses a magnet URI or bare 40-char hex / 32-char base32 info-hash shorthand.
pub fn parse_magnet(input: &str) -> Result<MagnetMetainfo, CodecError> {
    let trimmed = trim_c_ws(input);
    let (mut mm, mut got_hash) = (MagnetMetainfo::default(), false);
    if let Some(ih) = parse_v1_hash(trimmed) {
        mm.info_hash = Some(ih);
        mm.name = ih.to_hex();
        return Ok(mm);
    }
    let url = Url::parse(trimmed)?;
    check(url.scheme == "magnet", "Error parsing URL")?;
    let dec = |v: &str| convert_utf8(&url::percent_decode(v));
    for (key, val) in url.query_entries() {
        match key {
            "dn" => mm.name = dec(val),
            k if k == "tr" || k.starts_with("tr.") => {
                let tier = mm.announce_list.next_tier();
                mm.announce_list.add(&dec(val), tier);
            }
            "ws" => {
                let d = dec(val);
                let ws = trim_c_ws(&d);
                if url::is_valid(ws) {
                    mm.webseeds.push(ws.to_owned());
                }
            }
            "xt" => got_hash |= apply_xt(&mut mm, val),
            _ => {}
        }
    }
    check(got_hash, "magnet missing info hash")?;
    if mm.name.is_empty() {
        let h = mm.info_hash.map(|x| x.to_hex());
        mm.name = h
            .or_else(|| mm.info_hash_v2.map(|x| x.to_hex()))
            .unwrap_or_default();
    }
    Ok(mm)
}

/// Returns `true` when `size` is within the valid BEP-9 metadata byte range.
pub fn is_valid_metadata_size(size: usize) -> bool {
    size > 0 && size <= MAX_METADATA_SIZE
}

/// BEP-9 `ut_metadata` piece download state machine.
#[derive(Debug, Clone)]
pub struct MetadataDownload {
    total_size: usize,
    received: BTreeMap<usize, Vec<u8>>,
    metadata: Vec<u8>,
    pieces_needed: VecDeque<(i64, usize)>,
    piece_count: usize,
}

impl MetadataDownload {
    pub fn new(total_size: usize) -> Result<Self, CodecError> {
        check(total_size > 0, "metadata size must be positive")?;
        if total_size > MAX_METADATA_SIZE {
            return Err(CodecError::TooLarge {
                max: MAX_METADATA_SIZE,
            });
        }
        let piece_count = total_size.div_ceil(METADATA_PIECE_SIZE);
        let pieces_needed = (0..piece_count).map(|p| (0, p)).collect();
        Ok(Self {
            total_size,
            received: BTreeMap::new(),
            metadata: Vec::new(),
            pieces_needed,
            piece_count,
        })
    }

    pub fn piece_count(&self) -> usize {
        self.piece_count
    }
    /// Assembled metadata; empty until the download is complete.
    pub fn metadata(&self) -> &[u8] {
        &self.metadata
    }
    pub fn is_complete(&self) -> bool {
        self.pieces_needed.is_empty()
    }

    pub fn piece_length(&self, piece: usize) -> Option<usize> {
        (piece < self.piece_count).then_some(())?;
        let off = piece.checked_mul(METADATA_PIECE_SIZE)?;
        let rem = self.total_size.checked_sub(off)?;
        Some(rem.min(METADATA_PIECE_SIZE))
    }

    pub fn set_metadata_piece(&mut self, piece: usize, data: &[u8]) -> Result<bool, CodecError> {
        let len = self
            .piece_length(piece)
            .ok_or_else(|| inv("metadata piece out of range"))?;
        check(data.len() == len, "metadata piece length mismatch")?;
        let Some(pos) = self.pieces_needed.iter().position(|n| n.1 == piece) else {
            return Ok(false);
        };
        self.received.insert(piece, data.to_vec());
        self.pieces_needed.remove(pos);
        let done = self.pieces_needed.is_empty();
        if done {
            self.metadata = Vec::with_capacity(self.total_size);
            for chunk in std::mem::take(&mut self.received).into_values() {
                self.metadata.extend_from_slice(&chunk);
            }
        }
        Ok(done)
    }

    pub fn next_request(&mut self, now_unix: i64) -> Option<usize> {
        let (req_at, _) = *self.pieces_needed.front()?;
        if req_at.saturating_add(MIN_REPEAT_INTERVAL_SECS) >= now_unix {
            return None;
        }
        let (_, piece) = self.pieces_needed.pop_front()?;
        self.pieces_needed.push_back((now_unix, piece));
        Some(piece)
    }

    pub fn percent(&self) -> f64 {
        if self.piece_count == 0 {
            return 0.0;
        }
        let have = self.piece_count.saturating_sub(self.pieces_needed.len());
        (have as f64) / (self.piece_count as f64)
    }

    /// Verifies the assembled `info` dict, encodes a `.torrent`, and parses it.
    pub fn finalize_torrent(
        &self,
        expected_hash: &InfoHash,
        magnet: &MagnetMetainfo,
    ) -> Result<(Vec<u8>, TorrentMetainfo), CodecError> {
        check(self.is_complete(), "metadata download incomplete")?;
        let digest = crypto::sha1_digest(&self.metadata);
        check(
            digest == *expected_hash.as_bytes(),
            "metadata info_hash mismatch",
        )?;
        let info_val = bencode::decode(&self.metadata, MAX_DEPTH_METAINFO)?;
        check(
            matches!(info_val, BencValue::Dict(_)),
            "metadata info is not a dict",
        )?;
        let mut top = BTreeMap::new();
        super::torrent::add_announce_to_benc(&magnet.announce_list, &mut top);
        if !magnet.webseeds.is_empty() {
            let ws = &magnet.webseeds;
            let list = ws
                .iter()
                .map(|w| BencValue::Bytes(w.as_bytes().to_vec()))
                .collect();
            top.insert(b"url-list".to_vec(), BencValue::List(list));
        }
        top.insert(b"info".to_vec(), info_val);
        let benc = bencode::encode(&BencValue::Dict(top));
        let tm = super::torrent::parse_torrent(&benc)?;
        Ok((benc, tm))
    }
}

/// Slices a BEP-9 metadata piece from `torrent_bytes` using `tm`'s `info` dict span.
pub fn get_metadata_piece<'a>(
    torrent_bytes: &'a [u8],
    tm: &TorrentMetainfo,
    piece: usize,
) -> Option<&'a [u8]> {
    (tm.info_dict_size > 0).then_some(())?;
    let end = tm.info_dict_offset.checked_add(tm.info_dict_size)?;
    let info = torrent_bytes.get(tm.info_dict_offset..end)?;
    let off = piece.checked_mul(METADATA_PIECE_SIZE)?;
    let piece_end = off.saturating_add(METADATA_PIECE_SIZE).min(info.len());
    (off < info.len()).then(|| info.get(off..piece_end))?
}
