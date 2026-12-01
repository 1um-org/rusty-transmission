//! Pure request, result, and revision cursor for torrent RPC projections.

use tr_codec::json::Value;
use tr_codec::{CodecError, InfoHash};

pub const TORRENT_GET_CHUNK_SIZE: usize = 32;
pub const TORRENT_GET_MAX_ATTEMPTS: u8 = 3;
pub const RECENTLY_ACTIVE_SECONDS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorrentGetId {
    Id(u32),
    Hash(InfoHash),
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
