//! Pure request, result, and page cursor for torrent RPC projections.

pub mod session_view;
pub mod torrent_nested;
pub mod torrent_scalars;

#[cfg(test)]
mod view_tests;

use std::collections::{BTreeMap, VecDeque};

use tr_codec::json::Value;
use tr_codec::rpc_types::is_torrent_get_field;
use tr_codec::{CodecError, InfoHash};

use crate::torrent::TorrentId;

use torrent_scalars::TorrentView;

pub const TORRENT_GET_CHUNK_SIZE: usize = 32;
pub const RECENTLY_ACTIVE_SECONDS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorrentGetId {
    Id(u32),
    Hash(InfoHash),
    RecentlyActive,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum TorrentGetIds {
    #[default]
    All,
    Selected(Vec<TorrentGetId>),
    RecentlyActive,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TorrentGetFormat {
    #[default]
    Object,
    Table,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TorrentGetReq {
    pub ids: TorrentGetIds,
    pub fields: Vec<String>,
    pub format: TorrentGetFormat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorrentGetResult {
    pub torrents: Value,
    pub removed: Option<Vec<u32>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorrentGetMode {
    /// Select the matching torrents once and project the first chunk.
    First,
    /// Project a later chunk of the IDs selected by `First`.
    Rows(Vec<TorrentId>),
    /// Every row in one command.
    SyncSnapshot,
}

/// A chunk has at most 32 rows. The first page supplies the table columns, removals and the
/// IDs still to be projected.
pub struct TorrentGetPage {
    pub fields: Vec<String>,
    pub rows: Vec<Value>,
    pub removed: Vec<u32>,
    pub rest: Vec<TorrentId>,
}

/// Pages through one selection. Later changes never restart it: rows are current as of their
/// chunk, removed torrents drop out and new ones wait for the next request.
pub struct ViewCursor {
    started: bool,
    pending: VecDeque<TorrentId>,
    rows: Vec<Value>,
    removed: Option<Vec<u32>>,
    format: TorrentGetFormat,
    recently_active: bool,
}

impl ViewCursor {
    pub fn new(req: &TorrentGetReq) -> Self {
        Self {
            started: false,
            pending: VecDeque::new(),
            rows: Vec::new(),
            removed: None,
            format: req.format,
            recently_active: req.ids == TorrentGetIds::RecentlyActive,
        }
    }

    pub fn mode(&self) -> TorrentGetMode {
        if self.started {
            let chunk = self.pending.iter().take(TORRENT_GET_CHUNK_SIZE);
            TorrentGetMode::Rows(chunk.copied().collect())
        } else {
            TorrentGetMode::First
        }
    }

    pub fn accept(&mut self, page: TorrentGetPage) -> Result<Option<TorrentGetResult>, CodecError> {
        if page.rows.len() > TORRENT_GET_CHUNK_SIZE {
            return Err(CodecError::Invalid(
                "torrent view chunk exceeds its row limit".into(),
            ));
        }
        if self.started {
            let done = self.pending.len().min(TORRENT_GET_CHUNK_SIZE);
            self.pending.drain(..done);
        } else {
            self.started = true;
            self.pending = page.rest.into();
            if self.recently_active {
                self.removed = Some(page.removed);
            }
            if self.format == TorrentGetFormat::Table {
                self.rows.push(Value::Array(
                    page.fields.into_iter().map(Value::String).collect(),
                ));
            }
        }
        self.rows.extend(page.rows);
        if !self.pending.is_empty() {
            return Ok(None);
        }
        Ok(Some(TorrentGetResult {
            torrents: Value::Array(std::mem::take(&mut self.rows)),
            removed: self.removed.take(),
        }))
    }
}

/// Project one RPC page from the given snapshot; each page is as fresh as its snapshot.
pub fn torrent_get_page(
    request: &TorrentGetReq,
    mode: TorrentGetMode,
    now: i64,
    torrents: &[TorrentView<'_>],
    removals: &[(u32, i64)],
) -> Result<TorrentGetPage, CodecError> {
    let fields: Vec<_> = request
        .fields
        .iter()
        .map(String::as_str)
        .filter(|field| is_torrent_get_field(field))
        .collect();
    if fields.is_empty() {
        return Err(CodecError::Invalid("no fields specified".into()));
    }
    let cutoff = now.saturating_sub(RECENTLY_ACTIVE_SECONDS);
    let first = !matches!(mode, TorrentGetMode::Rows(_));
    let mut selected = Vec::new();
    let limit = match mode {
        TorrentGetMode::Rows(ids) => {
            let by_id: BTreeMap<_, _> = torrents
                .iter()
                .map(|view| (view.entry.torrent.id, view))
                .collect();
            selected.extend(ids.iter().filter_map(|id| by_id.get(id).copied()));
            usize::MAX
        }
        TorrentGetMode::First => {
            select(&request.ids, cutoff, torrents, &mut selected);
            TORRENT_GET_CHUNK_SIZE
        }
        TorrentGetMode::SyncSnapshot => {
            select(&request.ids, cutoff, torrents, &mut selected);
            usize::MAX
        }
    };
    let rest = selected.iter().skip(limit);
    let rest = rest.map(|view| view.entry.torrent.id).collect();
    let rows = selected
        .into_iter()
        .take(limit)
        .map(|view| view.project(&fields, request.format, now))
        .collect();
    let mut removed = Vec::new();
    if first && request.ids == TorrentGetIds::RecentlyActive {
        removed.extend(
            removals
                .iter()
                .filter(|(_, at)| *at >= cutoff)
                .map(|(id, _)| *id),
        );
        removed.sort_unstable();
        removed.dedup();
    }
    Ok(TorrentGetPage {
        fields: if first {
            fields.into_iter().map(str::to_owned).collect()
        } else {
            Vec::new()
        },
        rows,
        removed,
        rest,
    })
}

fn select<'s, 'a>(
    ids: &TorrentGetIds,
    cutoff: i64,
    torrents: &'s [TorrentView<'a>],
    selected: &mut Vec<&'s TorrentView<'a>>,
) {
    let recent = |view: &&TorrentView<'_>| view.entry.torrent.date_changed() > cutoff;
    match ids {
        TorrentGetIds::All => selected.extend(torrents),
        TorrentGetIds::RecentlyActive => selected.extend(torrents.iter().filter(recent)),
        TorrentGetIds::Selected(ids) => {
            for id in ids {
                selected.extend(torrents.iter().filter(|view| {
                    let torrent = &view.entry.torrent;
                    match id {
                        TorrentGetId::Id(id) => torrent.id.0 == u64::from(*id),
                        TorrentGetId::Hash(hash) => torrent.info_hash == *hash,
                        TorrentGetId::RecentlyActive => recent(view),
                    }
                }));
            }
        }
    }
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    object_from(&mut fields.into_iter())
}

/// Non-generic insert loop so `BTreeMap::from_iter`'s sort is not instantiated.
pub(crate) fn object_from(fields: &mut dyn Iterator<Item = (&str, Value)>) -> Value {
    let mut map = tr_codec::json::Map::new();
    for (key, value) in fields {
        map.insert(key.to_owned(), value);
    }
    Value::Object(map)
}

fn strings<'a>(values: impl IntoIterator<Item = &'a str>) -> Value {
    Value::Array(values.into_iter().map(Value::from).collect())
}

fn base64(bytes: &[u8]) -> String {
    tr_codec::base64_encode(bytes)
}
