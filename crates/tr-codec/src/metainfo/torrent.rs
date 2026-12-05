use core::ops::Range;
use std::collections::BTreeMap;
#[cfg(test)]
mod tests;
use super::{AnnounceList, TorrentFile, TorrentMetainfo};
use super::{convert_utf8, ensure_unique_paths, sanitize_subpath};
use crate::bencode::BencValue::{Bytes, Dict, Int, List};
use crate::bencode::{self, BencEvent, BencValue, BencVisitor, MAX_DEPTH_METAINFO};
use crate::crypto::{sha1_digest, sha256_digest};
use crate::{CodecError, InfoHash, InfoHashV2};

#[derive(Debug, Clone, Default)]
pub struct MakemetaInput<'a> {
    pub name: &'a str,
    pub files: &'a [(&'a str, u64)],
    pub piece_size: u32,
    pub piece_hashes: &'a [[u8; 20]],
    pub announce_list: Option<&'a AnnounceList>,
    pub webseeds: &'a [String],
    pub comment: &'a str,
    pub source: &'a str,
    pub is_private: bool,
    pub anonymize: bool,
    pub now_unix: i64,
    pub created_by: &'a str,
}

fn inv(msg: impl Into<String>) -> CodecError {
    CodecError::Invalid(msg.into())
}
fn req(ok: bool, msg: &'static str) -> Result<(), CodecError> {
    ok.then_some(()).ok_or_else(|| inv(msg))
}
fn bv(s: &str) -> BencValue {
    Bytes(s.as_bytes().to_vec())
}
fn put_ne(m: &mut BTreeMap<Vec<u8>, BencValue>, k: &[u8], s: &str) {
    if !s.is_empty() {
        m.insert(k.to_vec(), bv(s));
    }
}
fn new_file(path: String, length: u64) -> TorrentFile {
    TorrentFile {
        path,
        length,
        begin_piece: 0,
        end_piece: 0,
    }
}
fn key_at(stack: &[Option<Vec<u8>>], i: usize) -> Option<&[u8]> {
    stack.get(i).and_then(|o| o.as_deref())
}
pub fn default_piece_size(total_size: u64) -> u32 {
    let l2 = (total_size.max(1) as f64).log2();
    1u32 << ((l2 - 10.0).clamp(14.0, 24.0).round() as u32)
}
pub const fn is_legal_piece_size(size: u32) -> bool {
    size >= 16_384 && size.is_power_of_two()
}
pub(crate) fn add_announce_to_benc(list: &AnnounceList, map: &mut BTreeMap<Vec<u8>, BencValue>) {
    map.remove(b"announce".as_slice());
    map.remove(b"announce-list".as_slice());
    if let Some(first) = list.entries().first() {
        map.insert(b"announce".to_vec(), bv(&first.announce));
    }
    if list.len() > 1 {
        let mut tiers: BTreeMap<u32, Vec<BencValue>> = BTreeMap::new();
        for e in list.entries() {
            tiers.entry(e.tier).or_default().push(bv(&e.announce));
        }
        let val = tiers.into_values().map(List).collect();
        map.insert(b"announce-list".to_vec(), List(val));
    }
}
pub fn makemeta(input: &MakemetaInput<'_>) -> Result<Vec<u8>, CodecError> {
    let fs = input.files;
    let total = fs.iter().try_fold(0u64, |a, &(_, n)| a.checked_add(n));
    let total = total.ok_or_else(|| inv("total size overflow"))?;
    let ok = !fs.is_empty() && total > 0;
    req(ok, "zero-length torrents are not allowed")?;
    req(is_legal_piece_size(input.piece_size), "invalid piece size")?;
    let ok = total.div_ceil(u64::from(input.piece_size)) == input.piece_hashes.len() as u64;
    req(ok, "piece hashes mismatch")?;
    let mut top = BTreeMap::from([(b"encoding".to_vec(), bv("UTF-8"))]);
    if let Some(al) = input.announce_list {
        add_announce_to_benc(al, &mut top);
    }
    if !input.webseeds.is_empty() {
        let ws = input.webseeds.iter().map(|s| bv(s)).collect();
        top.insert(b"url-list".to_vec(), List(ws));
    }
    put_ne(&mut top, b"comment", input.comment);
    if !input.anonymize {
        put_ne(&mut top, b"created by", input.created_by);
        top.insert(b"creation date".to_vec(), Int(input.now_unix));
    }
    let pieces = input.piece_hashes.iter().flatten().copied().collect();
    let mut info = BTreeMap::from([(b"pieces".to_vec(), Bytes(pieces))]);
    let to_i64 = |n| i64::try_from(n).map_err(|_| inv("file length overflow"));
    match fs {
        [(p, n)] if !p.contains('/') => _ = info.insert(b"length".to_vec(), Int(to_i64(*n)?)),
        files => {
            let mut flist = Vec::with_capacity(files.len());
            let pfx = (!input.name.is_empty()).then(|| format!("{}/", input.name));
            for &(p, len) in files {
                let sub = pfx.as_deref().and_then(|x| p.strip_prefix(x)).unwrap_or(p);
                let cs = sub.split('/').filter(|c| !c.is_empty()).map(bv).collect();
                let mut d = BTreeMap::from([(b"length".to_vec(), Int(to_i64(len)?))]);
                d.insert(b"path".to_vec(), List(cs));
                flist.push(Dict(d));
            }
            info.insert(b"files".to_vec(), List(flist));
        }
    }
    put_ne(&mut info, b"name", input.name);
    info.insert(b"piece length".to_vec(), Int(i64::from(input.piece_size)));
    if input.is_private {
        info.insert(b"private".to_vec(), Int(1));
    }
    put_ne(&mut info, b"source", input.source);
    top.insert(b"info".to_vec(), Dict(info));
    Ok(bencode::encode(&Dict(top)))
}

pub fn parse_torrent(bytes: &[u8]) -> Result<TorrentMetainfo, CodecError> {
    if bytes.is_empty() {
        return Err(CodecError::UnexpectedEof("empty torrent"));
    }
    let mut p = Parser {
        raw: bytes,
        ..Default::default()
    };
    bencode::decode_stream(bytes, MAX_DEPTH_METAINFO, &mut p)?;
    let t = &mut p.tm;
    if t.files.is_empty() && p.single_length > 0 && !t.name.is_empty() {
        let path = sanitize_subpath(&t.name, true);
        req(!path.is_empty(), "invalid single-file name")?;
        t.files.push(new_file(path, p.single_length));
    }
    if t.info_dict_size == 0 {
        return req(t.info_hash.is_some(), "no info_dict found").map(|()| p.tm);
    }
    req(!t.files.is_empty(), "no files found")?;
    req(p.piece_size != 0, "invalid 'piece length': 0")?;
    let lens: Vec<u64> = t.files.iter().map(|f| f.length).collect();
    let total = lens.iter().copied().try_fold(0u64, u64::checked_add);
    let total = total.ok_or_else(|| inv("total size overflow"))?;
    let bi = crate::geometry::BlockInfo::new(total, p.piece_size)?;
    let fmap = crate::geometry::FilePieceMap::from_file_sizes(&bi, &lens)?;
    let (pc, plen) = (bi.piece_count(), t.pieces.len());
    if pc as usize != plen {
        let msg = format!("'pieces' and torrent size mismatch: {pc}, {plen}");
        return Err(inv(msg));
    }
    (t.piece_size, t.piece_count, t.total_size) = (p.piece_size, pc, total);
    let spans = (0..t.files.len()).filter_map(|i| fmap.piece_span_for_file(i));
    for (f, sp) in t.files.iter_mut().zip(spans) {
        (f.begin_piece, f.end_piece) = (sp.begin, sp.end);
    }
    Ok(p.tm)
}

#[derive(Default)]
struct Parser<'a> {
    raw: &'a [u8],
    tm: TorrentMetainfo,
    stack: Vec<Option<Vec<u8>>>,
    ignore_depth: Option<usize>,
    piece_size: u32,
    single_length: u64,
    tier: u32,
    file_subpath: Vec<String>,
    file_length: u64,
    seeds: super::webseed::WebseedSet,
}
impl BencVisitor for Parser<'_> {
    fn on_event(&mut self, event: BencEvent<'_>, span: Range<usize>) -> Result<(), CodecError> {
        use BencEvent::{Bytes, DictKey, EndDict, EndList, Int, StartDict, StartList};
        let st = &self.stack;
        let (d, k0, k1) = (st.len(), key_at(st, 0), key_at(st, 1));
        let no_ig = self.ignore_depth.is_none();
        let in_files = no_ig && k0 == Some(b"info") && k1 == Some(b"files");
        if d == 0 && !matches!(event, StartDict) {
            return Err(inv("expected top-level bencode dict"));
        }
        let ik = k1.filter(|_| d == 2 && k0 == Some(b"info"));
        let sk = k0.filter(|_| d == 1).or(ik);
        match event {
            Int(_) | Bytes(_) if !no_ig => {}
            Int(v) => {
                let u = u64::try_from(v).map_err(|_| inv("negative length"));
                match (sk, d) {
                    (Some(b"creation date"), _) => self.tm.date_created = v,
                    (Some(b"piece length"), _) => {
                        self.piece_size =
                            u32::try_from(v).map_err(|_| inv("piece length out of range"))?;
                    }
                    (Some(b"private"), 2) => self.tm.is_private = v != 0,
                    (Some(b"length"), 2) => self.single_length = u?,
                    _ if in_files && d == 4 && key_at(st, 3) == Some(b"length") => {
                        self.file_length = u?;
                    }
                    _ => {}
                }
            }
            Bytes(b) if in_files && d == 5 && key_at(st, 4).is_none() => {
                if matches!(key_at(st, 3), Some(b"path" | b"path.utf-8")) {
                    let c = sanitize_subpath(&convert_utf8(b), true);
                    if !c.is_empty() {
                        self.file_subpath.push(c);
                    }
                }
            }
            Bytes(b) => {
                let is_src = |k: &[u8]| matches!(k, b"source" | b"publisher" | b"publisher.utf-8");
                let (t, s, tier) = (&mut self.tm, || convert_utf8(b), self.tier);
                match (d, k0, k1) {
                    (1, Some(b"comment" | b"comment.utf-8"), _) => t.comment = s(),
                    (1, Some(b"created by" | b"created by.utf-8"), _) => t.creator = s(),
                    _ if sk.is_some_and(is_src) => t.source = s(),
                    (1, Some(b"announce"), _) => _ = t.announce_list.add(&s(), tier),
                    (_, Some(b"announce-list"), _) => _ = t.announce_list.add(&s(), tier),
                    (1, Some(b"url-list"), _) => _ = self.seeds.add(t, &s()),
                    (2, Some(b"url-list" | b"httpseeds"), None) => _ = self.seeds.add(t, &s()),
                    (2, Some(b"info"), Some(b"name" | b"name.utf-8")) => t.name = s(),
                    (2, Some(b"info"), Some(b"pieces")) => {
                        req(t.pieces.is_empty(), "invalid duplicate 'pieces'")?;
                        if !b.len().is_multiple_of(20) {
                            return Err(inv(format!("invalid 'pieces' size: {}", b.len())));
                        }
                        let (chunks, _) = b.as_chunks::<20>();
                        t.pieces.extend_from_slice(chunks);
                    }
                    (2, Some(b"magnet-info"), Some(b"display-name")) => {
                        if t.name.is_empty() {
                            t.name = s();
                        }
                    }
                    (2, Some(b"magnet-info"), Some(b"info_hash")) => {
                        let ih = <[u8; 20]>::try_from(b).ok().map(InfoHash::from_bytes);
                        t.info_hash = ih.or(t.info_hash);
                    }
                    _ => {}
                }
            }
            StartList | StartDict => {
                let is_d = matches!(event, StartDict);
                let dup = is_d && (d, k0) == (1, Some(b"info".as_slice()));
                req(!dup || self.tm.info_dict_size == 0, "duplicate 'info' key")?;
                let ft = is_d && (d, k0, k1) == (2, Some(b"info"), Some(b"file tree"));
                if no_ig && (ft || (is_d && (d, k0) == (1, Some(b"piece layers")))) {
                    self.ignore_depth = Some(d);
                } else if no_ig && !is_d && (d, k0, k1) == (2, Some(b"info"), Some(b"files")) {
                    self.ignore_depth = (!self.tm.files.is_empty()).then_some(d);
                } else if !is_d && in_files && d == 4 && key_at(st, 3) == Some(b"path.utf-8") {
                    self.file_subpath.clear();
                }
                self.stack.push(None);
            }
            DictKey(k) => {
                if let Some(s) = self.stack.last_mut() {
                    *s = Some(k.to_vec());
                }
            }
            EndList | EndDict => {
                let is_info = d == 2 && k0 == Some(b"info");
                let is_al = no_ig && d == 3 && k0 == Some(b"announce-list");
                self.stack.pop();
                if d.checked_sub(1) == self.ignore_depth {
                    self.ignore_depth = None;
                } else if matches!(event, EndList) {
                    if is_al {
                        self.tier = self.tier.saturating_add(1);
                    }
                } else if is_info {
                    let raw = self.raw.get(span.clone());
                    let raw = raw.ok_or_else(|| inv("no info_dict found"))?;
                    let t = &mut self.tm;
                    req(!t.pieces.is_empty(), "missing v1 metadata")?;
                    ensure_unique_paths(&t.files)?;
                    let root = sanitize_subpath(&t.name, true);
                    if !root.is_empty() {
                        let fs = &mut t.files;
                        fs.iter_mut()
                            .for_each(|f| f.path = format!("{root}/{}", f.path));
                    }
                    (t.info_dict_offset, t.info_dict_size) = (span.start, raw.len());
                    t.info_hash = Some(InfoHash::from_bytes(sha1_digest(raw)));
                    t.info_hash_v2 = Some(InfoHashV2::from_bytes(sha256_digest(raw)));
                } else if in_files && d == 4 {
                    let p = core::mem::take(&mut self.file_subpath).join("/");
                    req(!p.is_empty(), "invalid path []")?;
                    self.tm.files.push(new_file(p, self.file_length));
                    self.file_length = 0;
                }
            }
        }
        Ok(())
    }
}
