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

/// One batch of projected rows. Table columns and optional removals appear on the first chunk.
#[derive(Default)]
pub struct TorrentGetChunk {
    pub rows: Vec<Value>,
    pub removed: Option<Vec<u32>>,
}

impl TorrentGetChunk {
    pub(crate) fn append(&mut self, chunk: Self) {
        self.rows.extend(chunk.rows);
        if chunk.removed.is_some() {
            self.removed = chunk.removed;
        }
    }

    pub(crate) fn finish(self) -> TorrentGetResult {
        TorrentGetResult {
            torrents: Value::Array(self.rows),
            removed: self.removed,
        }
    }
}

/// Pages through one selection. Rows are current as of their chunk. Removed torrents drop out
/// and newly added torrents wait for the next request.
pub(crate) struct ViewSelection {
    pending: Option<VecDeque<TorrentId>>,
    format: TorrentGetFormat,
    recently_active: bool,
}

impl ViewSelection {
    pub(crate) fn new(req: &TorrentGetReq) -> Self {
        Self {
            pending: None,
            format: req.format,
            recently_active: req.ids == TorrentGetIds::RecentlyActive,
        }
    }

    pub(crate) fn mode(&self) -> TorrentGetMode {
        match &self.pending {
            Some(pending) => TorrentGetMode::Rows(
                pending
                    .iter()
                    .take(TORRENT_GET_CHUNK_SIZE)
                    .copied()
                    .collect(),
            ),
            None => TorrentGetMode::First,
        }
    }

    pub(crate) fn accept(
        &mut self,
        mut page: TorrentGetPage,
    ) -> Result<(TorrentGetChunk, bool), CodecError> {
        if page.rows.len() > TORRENT_GET_CHUNK_SIZE {
            return Err(CodecError::Invalid(
                "torrent view chunk exceeds its row limit".into(),
            ));
        }
        let mut removed = None;
        let pending = if let Some(pending) = &mut self.pending {
            // The requested IDs are consumed even if every row disappeared.
            let done = pending.len().min(TORRENT_GET_CHUNK_SIZE);
            pending.drain(..done);
            pending
        } else {
            if self.recently_active {
                removed = Some(page.removed);
            }
            if self.format == TorrentGetFormat::Table {
                let header = Value::Array(page.fields.into_iter().map(Value::String).collect());
                page.rows.insert(0, header);
            }
            self.pending.insert(page.rest.into())
        };
        let chunk = TorrentGetChunk {
            rows: page.rows,
            removed,
        };
        Ok((chunk, pending.is_empty()))
    }
}

/// Accumulates the chunks of one selection into a single result.
pub struct ViewCursor {
    selection: ViewSelection,
    result: TorrentGetChunk,
}

impl ViewCursor {
    pub fn new(req: &TorrentGetReq) -> Self {
        Self {
            selection: ViewSelection::new(req),
            result: TorrentGetChunk::default(),
        }
    }

    pub fn mode(&self) -> TorrentGetMode {
        self.selection.mode()
    }

    pub fn accept(&mut self, page: TorrentGetPage) -> Result<Option<TorrentGetResult>, CodecError> {
        let (chunk, done) = self.selection.accept(page)?;
        self.result.append(chunk);
        Ok(done.then(|| std::mem::take(&mut self.result).finish()))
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
