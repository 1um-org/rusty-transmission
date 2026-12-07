//! Prepare allowlisted torrent hooks and submit them to the shared process pool.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use bytes::Bytes;
use tokio::sync::oneshot;
use tr_codec::geometry::{BlockInfo, Span};
use tr_codec::url::Url;

use crate::disk::ConfinedDir;
use crate::disk::cache::BlockStorage;
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::seams::{EngineSeams, HookInvocation, PrivacyProfile, VERSION, load_local_zone};
use crate::session::EngineConfig;
use crate::session::init::init_torrents::hash_piece;
use crate::session::on_io::finish_checked_files;
use crate::spawner::DnsProcPool;
use crate::torrent::TorrentId;
use crate::torrent::completion::file_complete;
use crate::torrent::state::{FileStamp, TorrentEntry};
use crate::torrent::storage_loc::{file_subpath, file_wanted};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptEvent {
    Added,
    Done,
    DoneSeeding,
}

impl ScriptEvent {
    fn keys(self) -> (&'static str, &'static str) {
        match self {
            Self::Added => (
                "script_torrent_added_enabled",
                "script_torrent_added_filename",
            ),
            Self::Done => (
                "script_torrent_done_enabled",
                "script_torrent_done_filename",
            ),
            Self::DoneSeeding => (
                "script_torrent_done_seeding_enabled",
                "script_torrent_done_seeding_filename",
            ),
        }
    }
}

pub type HookResult = oneshot::Receiver<Result<Option<ExitStatus>, EngineError>>;

pub fn submit_hook(
    pool: &mut DnsProcPool,
    config: &EngineConfig,
    seams: &EngineSeams,
    event: ScriptEvent,
    entry: &TorrentEntry,
    current_dir: &Path,
) -> Result<Option<HookResult>, EngineError> {
    let (enabled, filename) = event.keys();
    let raw = &config.raw_settings;
    if !config.allow_scripts || raw.get(enabled).and_then(|v| v.as_bool()) != Some(true) {
        return Ok(None);
    }
    if config.profile.is_strict() && config.hook_root.is_none() {
        return Err(EngineError::PrivacyBlocked("hook root required".into()));
    }
    let Some(script) = raw
        .get(filename)
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    let script = PathBuf::from(script);
    let root = config.hook_root.clone();
    let env = seams.env.clone();
    let mode = seams.hooks.clone();
    let mut vars = torrent_env(entry, current_dir);
    let now = seams.clock.now_unix();
    pool.try_submit(move || {
        let program = if let Some(root) = root {
            let root = root.canonicalize()?;
            let program = root.join(&script).canonicalize()?;
            if !program.starts_with(&root) || program == root || !program.is_file() {
                return Err(EngineError::PathEscape(program));
            }
            program
        } else {
            script
        };
        let time = load_local_zone(&env).format_ctime(now);
        vars.insert(OsString::from("TR_TIME_LOCALTIME"), OsString::from(time));
        let invocation = HookInvocation::new(program, &env, &vars);
        mode.run(invocation).map_err(EngineError::from)
    })
    .map(Some)
    .map_err(|error| io::Error::new(io::ErrorKind::WouldBlock, error).into())
}

pub(super) fn torrent_env(entry: &TorrentEntry, dir: &Path) -> BTreeMap<OsString, OsString> {
    let trackers = entry
        .torrent
        .metainfo
        .as_ref()
        .map_or_else(String::new, |m| {
            m.announce_list
                .entries()
                .iter()
                .filter_map(|t| Url::parse_tracker(&t.announce).ok())
                .map(|u| format!("{}:{},", u.host, u.port))
                .collect()
        });
    let ver = VERSION.split_whitespace().next().unwrap_or(VERSION);
    let dl = entry.resume.downloaded.unwrap_or(0).to_string();
    let dir = dir.as_os_str().to_owned();
    let prio = entry.resume.bandwidth_priority.unwrap_or(0).to_string();
    let name = entry.resume.name.as_deref().unwrap_or_default();
    let kv: [(&str, OsString); 9] = [
        ("TR_APP_VERSION", ver.into()),
        ("TR_TORRENT_BYTES_DOWNLOADED", dl.into()),
        ("TR_TORRENT_DIR", dir),
        ("TR_TORRENT_HASH", entry.torrent.info_hash.to_hex().into()),
        ("TR_TORRENT_ID", entry.torrent.id.0.to_string().into()),
        ("TR_TORRENT_LABELS", entry.resume.labels.join(",").into()),
        ("TR_TORRENT_NAME", name.into()),
        ("TR_TORRENT_PRIORITY", prio.into()),
        ("TR_TORRENT_TRACKERS", trackers.into()),
    ];
    kv.into_iter()
        .map(|(k, v)| (OsString::from(k), v))
        .collect()
}

#[path = "scripts_cache.rs"]
mod scripts_cache;
pub(crate) use scripts_cache::HashPrefixCache;

pub(crate) struct CheckedPiece {
    pub(crate) id: TorrentId,
    pub(crate) piece: u32,
    pub(crate) passed: bool,
    pub(crate) files: Vec<(usize, FileStamp)>,
}

struct PieceHashItem {
    piece: u32,
    expected: [u8; 20],
    byte_span: Span<u64>,
    block_span: Span<u32>,
    completing: Vec<(usize, PathBuf, bool)>,
}

pub(crate) struct PieceCheck {
    blocks: BlockInfo,
    pieces: Vec<PieceHashItem>,
    rename: bool,
}

impl PieceCheck {
    pub(crate) fn new(
        entry: &TorrentEntry,
        pieces: Vec<u32>,
        rename: bool,
    ) -> Result<Self, EngineError> {
        let err = io::Error::other;
        let (meta, map) = (&entry.torrent.metainfo, &entry.torrent.file_pieces);
        let meta = meta.as_ref().ok_or_else(|| err("missing metadata"))?;
        let map = map.as_ref().ok_or_else(|| err("missing file layout"))?;
        let blocks = entry.torrent.blocks;
        let items = pieces
            .into_iter()
            .map(|piece| {
                let expected = *meta
                    .pieces
                    .get(piece as usize)
                    .ok_or_else(|| io::Error::other("missing piece hash"))?;
                let fspan = map.file_span_for_piece(piece);
                let mut completing = Vec::new();
                for f in fspan.begin..fspan.end {
                    if !crate::torrent::storage_loc::is_pad_file(&entry.torrent, f)
                        && file_complete(&entry.torrent, f)
                    {
                        let sub = file_subpath(entry, f)
                            .ok_or_else(|| io::Error::other("missing file path"))?;
                        let empty = map.byte_span_for_file(f).is_some_and(|s| s.begin == s.end)
                            && file_wanted(entry, f);
                        completing.push((f, PathBuf::from(sub), empty));
                    }
                }
                Ok(PieceHashItem {
                    piece,
                    expected,
                    byte_span: blocks.byte_span_for_piece(piece),
                    block_span: blocks.block_span_for_piece(piece),
                    completing,
                })
            })
            .collect::<Result<Vec<_>, io::Error>>()?;
        Ok(Self {
            blocks,
            pieces: items,
            rename,
        })
    }

    pub(crate) fn run(
        self,
        id: TorrentId,
        root: &ConfinedDir,
        profile: PrivacyProfile,
        writes: &[(u32, Bytes)],
        scratch: (&mut Vec<u8>, &mut HashPrefixCache),
        store: &mut dyn BlockStorage,
    ) -> Result<Vec<CheckedPiece>, EngineError> {
        let (scratch, hashes) = scratch;
        let (mut failed_files, mut checked) =
            (BTreeSet::new(), Vec::with_capacity(self.pieces.len()));
        for item in self.pieces {
            let partial = hashes.remove(&(id.0, item.piece)).filter(|&(end, _)| {
                !writes.iter().any(|(blk, _)| {
                    *blk >= item.block_span.begin
                        && *blk < item.block_span.end
                        && self.blocks.block_loc(*blk).byte < end
                })
            });
            let passed = hash_piece(
                self.blocks,
                (item.byte_span, item.block_span, &item.expected, partial),
                id.0,
                writes,
                scratch,
                store,
            )?;
            if !passed {
                failed_files.extend(item.completing.iter().map(|(f, _, _)| *f));
            }
            checked.push((passed, item.piece, item.completing));
        }
        let (mut open, mut out) = (None, Vec::with_capacity(checked.len()));
        for (passed, piece, completing) in checked {
            let mut files = Vec::new();
            if passed && !completing.is_empty() {
                store.close_torrent_files(id.0);
                let open = open.get_or_insert_with(OpenFiles::new);
                files = finish_checked_files(
                    id.0,
                    root,
                    profile,
                    self.rename,
                    open,
                    completing,
                    &failed_files,
                )?;
            }
            out.push(CheckedPiece {
                id,
                piece,
                passed,
                files,
            });
        }
        Ok(out)
    }
}

pub(crate) fn absorb_piece_hashes(
    hashes: &mut HashPrefixCache,
    id: u64,
    blocks: BlockInfo,
    writes: &[(u32, Bytes)],
    checked: &[u32],
) {
    for (blk, data) in writes {
        let loc = blocks.block_loc(*blk);
        let span = blocks.byte_span_for_piece(loc.piece);
        let end = loc.byte + data.len() as u64;
        let key = (id, loc.piece);
        if loc.byte < span.begin || end > span.end || checked.contains(&loc.piece) {
            hashes.remove(&key);
            continue;
        }
        if loc.byte == span.begin {
            let mut h = tr_codec::crypto::Sha1Hasher::new();
            h.update(data);
            hashes.insert(key, (end, h));
        } else if let Some((next, h)) = hashes.get_mut(&key) {
            if *next == loc.byte {
                h.update(data);
                *next = end;
            } else if loc.byte < *next {
                hashes.remove(&key);
            }
        }
    }
}
