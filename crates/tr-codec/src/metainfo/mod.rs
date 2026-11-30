use std::collections::BTreeMap;

use crate::CodecError;
use crate::url::Url;

pub mod magnet;
#[cfg(test)]
mod metainfo_tests;
pub mod torrent;

pub use magnet::{MagnetMetainfo, MetadataDownload, parse_magnet};
pub use torrent::{
    MakemetaInput, default_piece_size, is_legal_piece_size, makemeta, parse_torrent,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorrentFile {
    pub path: String,
    pub length: u64,
    pub begin_piece: u32,
    pub end_piece: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnounceEntry {
    pub announce: String,
    pub scrape: Option<String>,
    pub tier: u32,
    pub id: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnounceList {
    trackers: Vec<AnnounceEntry>,
}

impl AnnounceList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_tiers(tiers: &[Vec<String>]) -> Self {
        let mut list = Self::new();
        for (tier_idx, urls) in tiers.iter().enumerate() {
            let tier = u32::try_from(tier_idx).unwrap_or(u32::MAX);
            for url in urls {
                let id = u32::try_from(list.trackers.len()).unwrap_or(u32::MAX);
                list.push(AnnounceEntry {
                    announce: url.clone(),
                    scrape: None,
                    tier,
                    id,
                });
            }
        }
        list
    }

    pub fn push(&mut self, entry: AnnounceEntry) {
        self.trackers.push(entry);
    }
    pub fn entries(&self) -> &[AnnounceEntry] {
        &self.trackers
    }
    pub fn len(&self) -> usize {
        self.trackers.len()
    }
    pub fn is_empty(&self) -> bool {
        self.trackers.is_empty()
    }
    pub fn next_tier(&self) -> u32 {
        self.trackers.last().map_or(0, |t| t.tier.saturating_add(1))
    }

    pub fn add(&mut self, announce_url: &str, tier: u32) -> bool {
        let Ok(parsed) = Url::parse_tracker(announce_url) else {
            return false;
        };
        let mut sibling_tier = None;
        for t in &self.trackers {
            if let Ok(p) = Url::parse(&t.announce) {
                if (
                    p.scheme.as_str(),
                    p.host.as_str(),
                    p.port,
                    p.path.as_str(),
                    p.query.as_str(),
                ) == (
                    parsed.scheme.as_str(),
                    parsed.host.as_str(),
                    parsed.port,
                    parsed.path.as_str(),
                    parsed.query.as_str(),
                ) {
                    return false;
                }
                if sibling_tier.is_none() && p.host == parsed.host && p.path == parsed.path {
                    sibling_tier = Some(t.tier);
                }
            }
        }
        let id = self
            .trackers
            .iter()
            .map(|t| t.id)
            .max()
            .map_or(0, |m| m.saturating_add(1));
        let entry = AnnounceEntry {
            announce: announce_url.to_owned(),
            scrape: announce_to_scrape(announce_url),
            tier: sibling_tier.unwrap_or(tier),
            id,
        };
        let pos = self
            .trackers
            .partition_point(|t| (t.tier, &t.announce) < (entry.tier, &entry.announce));
        self.trackers.insert(pos, entry);
        true
    }
}

fn announce_to_scrape(announce: &str) -> Option<String> {
    if let Some(pos) = announce.rfind('/')
        && let Some(rest) = announce
            .get(pos..)
            .and_then(|t| t.strip_prefix("/announce"))
        && let Some(prefix) = announce.get(..pos)
    {
        return Some(format!("{prefix}/scrape{rest}"));
    }
    announce.starts_with("udp:").then(|| announce.to_owned())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TorrentMetainfo {
    pub info_hash: Option<crate::InfoHash>,
    pub info_hash_v2: Option<crate::InfoHashV2>,
    pub name: String,
    pub piece_size: u32,
    pub piece_count: u32,
    pub pieces: Vec<[u8; 20]>,
    pub total_size: u64,
    pub files: Vec<TorrentFile>,
    pub announce_list: AnnounceList,
    pub webseeds: Vec<String>,
    pub comment: String,
    pub creator: String,
    pub source: String,
    pub date_created: i64,
    pub is_private: bool,
    pub info_dict_offset: usize,
    pub info_dict_size: usize,
}

impl TorrentMetainfo {
    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    pub fn has_v1_metadata(&self) -> bool {
        !self.pieces.is_empty()
    }

    pub fn add_webseed(&mut self, url: &str) -> bool {
        if !crate::url::is_valid(url) || self.webseeds.iter().any(|w| w == url) {
            return false;
        }
        self.webseeds.push(url.to_owned());
        true
    }

    pub fn to_magnet(&self) -> Option<String> {
        let ih = self.info_hash?;
        Some(magnet::format_magnet(
            ih,
            &self.name,
            &self.announce_list,
            &self.webseeds,
        ))
    }

    pub fn primary_mime_type(&self) -> &'static str {
        let mut by_mime: BTreeMap<&'static str, u64> = BTreeMap::new();
        for file in &self.files {
            let total = by_mime
                .entry(mime_type_for_filename(&file.path))
                .or_insert(0);
            *total = total.saturating_add(file.length);
        }
        by_mime
            .into_iter()
            .max_by_key(|&(_, bytes)| bytes)
            .map_or("application/octet-stream", |(mime, _)| mime)
    }
}

const MIME_TYPES: &[(&str, &str)] = &[
    ("mp3", "audio/mpeg"),
    ("mp4", "video/mp4"),
    ("mkv", "video/x-matroska"),
    ("avi", "video/x-msvideo"),
    ("flac", "audio/x-flac"),
    ("ogg", "audio/ogg"),
    ("wav", "audio/x-wav"),
    ("iso", "application/x-iso9660-image"),
    ("dmg", "application/x-apple-diskimage"),
    ("zip", "application/zip"),
    ("gz", "application/gzip"),
    ("tar", "application/x-tar"),
    ("xz", "application/x-xz"),
    ("pdf", "application/pdf"),
    ("txt", "text/plain"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("epub", "application/epub+zip"),
];

pub fn mime_type_for_filename(filename: &str) -> &'static str {
    let base = filename.rsplit('/').next().unwrap_or(filename);
    let ext = base.rsplit_once('.').map_or("", |(_, ext)| ext);
    MIME_TYPES
        .iter()
        .find(|&&(e, _)| ext.eq_ignore_ascii_case(e))
        .map_or("application/octet-stream", |&(_, mime)| mime)
}

fn is_win32_reserved(comp: &str) -> bool {
    let stem = comp.split('.').next().unwrap_or("");
    matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
    ) || (stem.len() == 4
        && stem
            .as_bytes()
            .get(..3)
            .is_some_and(|p| p.eq_ignore_ascii_case(b"COM") || p.eq_ignore_ascii_case(b"LPT"))
        && matches!(stem.as_bytes().get(3), Some(b'1'..=b'9')))
}

pub fn sanitize_subpath(path: &str, os_specific: bool) -> String {
    let win32 = !os_specific || cfg!(windows);
    let mut out = String::with_capacity(path.len());
    for (i, comp) in path.split('/').enumerate() {
        if i > 0 {
            out.push('/');
        }
        let trimmed = if matches!(comp, "." | "..") {
            out.push('_');
            comp
        } else if win32 {
            let s = comp
                .trim_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r'))
                .trim_end_matches('.');
            if is_win32_reserved(s) {
                out.push('_');
            }
            s
        } else {
            comp
        };
        for ch in trimmed.chars() {
            let bad = ch == '/'
                || (win32
                    && (matches!(ch, '<' | '>' | ':' | '"' | '\\' | '|' | '?' | '*')
                        || (ch as u32) <= 31));
            out.push(if bad { '_' } else { ch });
        }
    }
    out
}

pub fn is_subpath_sanitized(path: &str, os_specific: bool) -> bool {
    sanitize_subpath(path, os_specific) == path
}

pub fn ensure_unique_paths(files: &[TorrentFile]) -> Result<(), CodecError> {
    let mut paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    paths.sort_unstable();
    let mut prev: Option<&str> = None;
    for path in paths {
        if prev == Some(path) {
            return Err(CodecError::Invalid(format!("duplicate path: {path}")));
        }
        prev = Some(path);
    }
    Ok(())
}

pub(crate) fn convert_utf8(bytes: &[u8]) -> String {
    let nul_trimmed = bytes.split(|&b| b == 0).next().unwrap_or(&[]);
    String::from_utf8_lossy(nul_trimmed).into_owned()
}
