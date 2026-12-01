//! Pure request, result, and revision cursor for torrent RPC projections.

pub mod session_view;
pub mod torrent_nested;
pub mod torrent_scalars;

#[cfg(test)]
mod view_tests;

use tr_codec::json::Value;
use tr_codec::rpc_types::is_torrent_get_field;
use tr_codec::{CodecError, InfoHash};

use torrent_scalars::TorrentView;

pub const TORRENT_GET_CHUNK_SIZE: usize = 32;
pub const TORRENT_GET_MAX_ATTEMPTS: u8 = 3;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorrentGetMode {
    Chunk {
        offset: usize,
        expected_revision: Option<u64>,
    },
    SyncSnapshot,
}

/// A chunk has at most 32 rows. The first page supplies the filtered table columns and removals.
pub struct TorrentGetPage {
    pub view_revision: u64,
    pub fields: Vec<String>,
    pub rows: Vec<Value>,
    pub removed: Vec<u32>,
    pub has_more: bool,
}

impl TorrentGetPage {
    /// A revision mismatch can be returned before projecting any rows.
    pub fn changed(view_revision: u64) -> Self {
        Self {
            view_revision,
            fields: Vec::new(),
            rows: Vec::new(),
            removed: Vec::new(),
            has_more: false,
        }
    }
}

pub struct ViewCursor {
    attempt: u8,
    revision: Option<u64>,
    offset: usize,
    rows: Vec<Value>,
    removed: Option<Vec<u32>>,
    format: TorrentGetFormat,
    recently_active: bool,
}

impl ViewCursor {
    pub fn new(req: &TorrentGetReq) -> Self {
        Self {
            attempt: 1,
            revision: None,
            offset: 0,
            rows: Vec::new(),
            removed: None,
            format: req.format,
            recently_active: req.ids == TorrentGetIds::RecentlyActive,
        }
    }

    pub const fn attempt(&self) -> u8 {
        self.attempt
    }

    pub const fn mode(&self) -> TorrentGetMode {
        if self.attempt == TORRENT_GET_MAX_ATTEMPTS {
            TorrentGetMode::SyncSnapshot
        } else {
            TorrentGetMode::Chunk {
                offset: self.offset,
                expected_revision: self.revision,
            }
        }
    }

    pub fn accept(&mut self, page: TorrentGetPage) -> Result<Option<TorrentGetResult>, CodecError> {
        let chunked = matches!(self.mode(), TorrentGetMode::Chunk { .. });
        if chunked
            && self
                .revision
                .is_some_and(|expected| expected != page.view_revision)
        {
            self.attempt += 1;
            self.revision = None;
            self.offset = 0;
            self.rows.clear();
            self.removed = None;
            return Ok(None);
        }
        if chunked && page.rows.len() > TORRENT_GET_CHUNK_SIZE {
            return Err(CodecError::Invalid(
                "torrent view chunk exceeds its row limit".into(),
            ));
        }
        if page.has_more && (!chunked || page.rows.is_empty()) {
            return Err(CodecError::Invalid(
                "torrent view page cannot advance".into(),
            ));
        }
        if self.revision.is_none() {
            self.revision = Some(page.view_revision);
            if self.recently_active {
                self.removed = Some(page.removed);
            }
            if self.format == TorrentGetFormat::Table {
                self.rows.push(Value::Array(
                    page.fields.into_iter().map(Value::String).collect(),
                ));
            }
        }
        self.offset += page.rows.len();
        self.rows.extend(page.rows);
        if page.has_more {
            return Ok(None);
        }
        Ok(Some(TorrentGetResult {
            torrents: Value::Array(std::mem::take(&mut self.rows)),
            removed: self.removed.take(),
        }))
    }
}

/// Project one revision-checked RPC page from the actor's current in-memory snapshot.
pub fn torrent_get_page(
    request: &TorrentGetReq,
    mode: TorrentGetMode,
    revision: u64,
    now: i64,
    torrents: &[TorrentView<'_>],
    removals: &[(u32, i64)],
) -> Result<TorrentGetPage, CodecError> {
    let (offset, limit) = match mode {
        TorrentGetMode::Chunk {
            offset,
            expected_revision,
        } => {
            if expected_revision.is_some_and(|expected| expected != revision) {
                return Ok(TorrentGetPage::changed(revision));
            }
            (offset, TORRENT_GET_CHUNK_SIZE)
        }
        TorrentGetMode::SyncSnapshot => (0, usize::MAX),
    };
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
    let mut selected = Vec::new();
    match &request.ids {
        TorrentGetIds::All => selected.extend(torrents),
        TorrentGetIds::RecentlyActive => {
            selected.extend(
                torrents
                    .iter()
                    .filter(|view| view.entry.torrent.date_changed() > cutoff),
            );
        }
        TorrentGetIds::Selected(ids) => {
            for id in ids {
                selected.extend(torrents.iter().filter(|view| {
                    let torrent = &view.entry.torrent;
                    match id {
                        TorrentGetId::Id(id) => torrent.id.0 == u64::from(*id),
                        TorrentGetId::Hash(hash) => torrent.info_hash == *hash,
                        TorrentGetId::RecentlyActive => torrent.date_changed() > cutoff,
                    }
                }));
            }
        }
    }
    let has_more = selected.len().saturating_sub(offset) > limit;
    let rows = selected
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|view| view.project(&fields, request.format, now))
        .collect();
    let mut removed = Vec::new();
    if offset == 0 && request.ids == TorrentGetIds::RecentlyActive {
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
        view_revision: revision,
        fields: if offset == 0 {
            fields.into_iter().map(str::to_owned).collect()
        } else {
            Vec::new()
        },
        rows,
        removed,
        has_more,
    })
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn strings<'a>(values: impl IntoIterator<Item = &'a str>) -> Value {
    Value::Array(values.into_iter().map(Value::from).collect())
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3).saturating_mul(4));
    let sextet = |value: u8| {
        char::from(
            ALPHABET
                .get(usize::from(value & 63))
                .copied()
                .unwrap_or_default(),
        )
    };
    for chunk in bytes.chunks(3) {
        let mut bytes = chunk.iter().copied();
        let a = bytes.next().unwrap_or_default();
        let b = bytes.next();
        let c = bytes.next();
        encoded.push(sextet(a >> 2));
        encoded.push(sextet((a << 4) | (b.unwrap_or_default() >> 4)));
        encoded.push(b.map_or('=', |b| sextet((b << 2) | (c.unwrap_or_default() >> 6))));
        encoded.push(c.map_or('=', sextet));
    }
    encoded
}
