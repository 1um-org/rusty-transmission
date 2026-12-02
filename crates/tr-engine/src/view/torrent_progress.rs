#![forbid(unsafe_code)]

use tr_codec::bitfield::Bitfield;
use tr_codec::json::{Value, sanitize_non_finite_f64 as scalar};

use crate::torrent::TorrentState;
use crate::torrent::peers_stats::{EtaValue, RatioValue};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::file_wanted;
use crate::view::torrent_nested::completed_bytes;

#[derive(Default)]
pub(super) struct Progress {
    pub(super) pieces: Bitfield,
    pub(super) completed: u64,
    pub(super) valid: u64,
    pub(super) wanted: u64,
}

impl Progress {
    pub(super) fn from_entry(entry: &TorrentEntry) -> Self {
        let torrent = &entry.torrent;
        let mut progress = Self {
            pieces: Bitfield::new(torrent.blocks.piece_count() as usize),
            ..Self::default()
        };
        for piece in 0..torrent.blocks.piece_count() {
            let span = torrent.blocks.byte_span_for_piece(piece);
            let size = span.end - span.begin;
            let completed = completed_bytes(entry, span);
            let wanted = torrent.file_pieces.as_ref().is_some_and(|map| {
                let span = map.file_span_for_piece(piece);
                (span.begin..span.end).any(|file| file_wanted(entry, file))
            });
            if completed == size && torrent.checked_pieces.test(piece as usize) {
                progress.pieces.set(piece as usize, true);
                progress.valid += completed;
            }
            progress.wanted += if wanted { size } else { completed };
            progress.completed += completed;
        }
        progress
    }

    pub(super) fn availability(&self, peers: &[i8]) -> Value {
        Value::Array(
            (0..self.pieces.size())
                .map(|piece| {
                    if self.pieces.test(piece) {
                        -1
                    } else {
                        peers.get(piece).copied().unwrap_or_default().max(0)
                    }
                    .into()
                })
                .collect(),
        )
    }
}

pub(super) fn eta(value: EtaValue) -> Value {
    match value {
        EtaValue::NotAvailable => (-1).into(),
        EtaValue::Unknown => (-2).into(),
        EtaValue::Seconds(secs) => secs.into(),
    }
}

pub(super) fn ratio(value: RatioValue) -> Value {
    match value {
        RatioValue::NotAvailable => (-1).into(),
        RatioValue::Infinite => (-2).into(),
        RatioValue::Finite(ratio) => scalar(ratio),
    }
}

pub(super) fn fraction(n: u64, d: u64) -> Value {
    scalar(if d == 0 { 0.0 } else { n as f64 / d as f64 })
}

pub(super) fn duration(entry: &TorrentEntry, now: i64, seeding: bool) -> u64 {
    let resume = &entry.resume;
    let start = entry.date_started;
    let done = resume.done_date.unwrap_or_default();
    let (prior, elapsed) = if seeding {
        (
            resume.seconds_seeding,
            if done == 0 {
                0
            } else {
                now.saturating_sub(done.max(start))
            },
        )
    } else {
        (
            resume.seconds_downloading,
            if done > start {
                done.saturating_sub(start)
            } else if done == 0 {
                now.saturating_sub(start)
            } else {
                0
            },
        )
    };
    let elapsed = if entry.torrent.state == TorrentState::Running && start > 0 {
        elapsed.max(0) as u64
    } else {
        0
    };
    prior.unwrap_or_default().saturating_add(elapsed)
}
