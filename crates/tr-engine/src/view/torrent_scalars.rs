#![forbid(unsafe_code)]

use std::path::Path;

use tr_codec::json::{Value, sanitize_non_finite_f64 as scalar};
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};

use crate::peer::mgr::DEFAULT_TORRENT_PEER_LIMIT;
use crate::torrent::limits::{SessionLimitValues, TorrentLimits};
use crate::torrent::peers_stats::{EtaEstimate, RatioValue, SwarmStats, TrackerTierStats};
use crate::torrent::queue::QueueConfig;
use crate::torrent::state::{TorrentEntry, derive_activity};

use super::torrent_nested::{self as nested, PeerView};
use super::{TorrentGetFormat, base64, strings};

#[path = "torrent_progress.rs"]
mod torrent_progress;

use torrent_progress::{Progress, duration, eta, fraction, ratio};

#[derive(Default)]
pub enum TrackerError<'a> {
    #[default]
    None,
    Warning(&'a str),
    Error(&'a str),
}

/// Runtime state supplied by the actor. Persistent fields are projected from TorrentEntry.
#[derive(Default)]
pub struct TorrentMetrics<'a> {
    pub availability: &'a [i8],
    pub peers: &'a [PeerView<'a>],
    pub tracker_stats: &'a [TrackerTierStats],
    pub magnet: Option<&'a MagnetMetainfo>,
    pub swarm: SwarmStats,
    pub error: TrackerError<'a>,
    pub eta: EtaEstimate,
    pub desired_available: u64,
    pub rate_download: u64,
    pub rate_upload: u64,
    pub metadata_percent_complete: f64,
    pub queue_position: usize,
    pub manual_announce_time: i64,
    pub recheck_progress: f64,
    pub is_finished: bool,
    pub is_stalled: bool,
    pub peer_limit: Option<u16>,
}

pub struct TorrentView<'a> {
    pub entry: &'a TorrentEntry,
    pub queue: &'a QueueConfig,
    pub limit_defaults: SessionLimitValues,
    pub torrent_dir: &'a Path,
    pub metrics: TorrentMetrics<'a>,
}

impl TorrentView<'_> {
    pub(super) fn project(&self, fields: &[&str], format: TorrentGetFormat, now: i64) -> Value {
        let need_pieces = fields
            .iter()
            .any(|f| matches!(*f, "pieces" | "availability"));
        let progress = if need_pieces
            || fields.iter().any(|field| {
                matches!(
                    *field,
                    "have_unchecked"
                        | "have_valid"
                        | "left_until_done"
                        | "percent_complete"
                        | "percent_done"
                        | "size_when_done"
                        | "upload_ratio"
                        | "status"
                )
            }) {
            Progress::from_entry(self.entry, need_pieces)
        } else {
            Progress::default()
        };
        let limits = self.entry.limits(self.limit_defaults);
        let value = |field: &str| self.field(field, &progress, limits, now);
        match format {
            TorrentGetFormat::Object => Value::Object(
                fields
                    .iter()
                    .map(|&field| (field.to_owned(), value(field)))
                    .collect(),
            ),
            TorrentGetFormat::Table => {
                Value::Array(fields.iter().map(|&field| value(field)).collect())
            }
        }
    }

    fn field(&self, key: &str, progress: &Progress, limits: TorrentLimits, now: i64) -> Value {
        let entry = self.entry;
        let torrent = &entry.torrent;
        let resume = &entry.resume;
        let meta = torrent.metainfo.as_ref();
        let m = &self.metrics;
        let error = || self.error();
        let trackers = || nested::announce_entries(self.announce_list());
        let peer_limit = resume
            .max_peers
            .or(m.peer_limit)
            .unwrap_or(DEFAULT_TORRENT_PEER_LIMIT as u16);
        match key {
            "activity_date" => resume.activity_date.unwrap_or_default().into(),
            "added_date" => resume.added_date.unwrap_or_default().into(),
            "availability" => progress.availability(m.availability),
            "bandwidth_priority" => resume
                .bandwidth_priority
                .unwrap_or_default()
                .clamp(-1, 1)
                .into(),
            "bytes_completed" | "file_stats" | "files" | "priorities" | "wanted" => {
                nested::files(entry, key)
            }
            "comment" => meta.map_or("", |meta| meta.comment.as_str()).into(),
            "corrupt_ever" => resume.corrupt.unwrap_or_default().into(),
            "creator" => meta.map_or("", |meta| meta.creator.as_str()).into(),
            "date_created" => meta.map_or(0, |meta| meta.date_created).into(),
            "desired_available" => m.desired_available.into(),
            "done_date" => resume.done_date.unwrap_or_default().into(),
            "download_dir" => resume.download_dir.as_deref().unwrap_or_default().into(),
            "download_limit" => (limits.download.desired_bps / 1000).into(),
            "download_limited" => limits.download.enabled.into(),
            "downloaded_ever" => resume.downloaded.unwrap_or_default().into(),
            "edit_date" => torrent.date_edited().into(),
            "error" => error().0.into(),
            "error_string" => error().1.into(),
            "eta" => eta(m.eta.eta),
            "eta_idle" => eta(m.eta.eta_idle),
            "file_count" => meta.map_or(0, |meta| meta.files.len()).into(),
            "group" => resume.group.as_deref().unwrap_or_default().into(),
            "hash_string" => torrent.info_hash.to_hex().into(),
            "have_unchecked" => (progress.completed - progress.valid).into(),
            "have_valid" => progress.valid.into(),
            "honors_session_limits" => limits.honors_session_limits().into(),
            "id" => torrent.id.0.into(),
            "is_finished" => m.is_finished.into(),
            "is_private" => meta.is_some_and(|meta| meta.is_private).into(),
            "is_stalled" => m.is_stalled.into(),
            "labels" => strings(resume.labels.iter().map(String::as_str)),
            "left_until_done" => (progress.wanted - progress.completed).into(),
            "magnet_link" => self.magnet().into(),
            "manual_announce_time" => m.manual_announce_time.into(),
            "max_connected_peers" | "peer_limit" => peer_limit.into(),
            "metadata_percent_complete" => scalar(if meta.is_some() {
                1.0
            } else {
                m.metadata_percent_complete
            }),
            "name" => self.name(),
            "peers" => nested::peers(m.peers),
            "peers_connected" => m.swarm.peers_connected.into(),
            "peers_from" => nested::peers_from(m.swarm.peers_from),
            "peers_getting_from_us" => m.swarm.peers_getting_from_us.into(),
            "peers_sending_to_us" => m.swarm.peers_sending_to_us.into(),
            "percent_complete" => fraction(progress.completed, torrent.blocks.total_size()),
            "percent_done" => fraction(progress.completed, progress.wanted),
            "piece_count" => torrent.blocks.piece_count().into(),
            "piece_size" => torrent.blocks.piece_size().into(),
            "pieces" => base64(&progress.pieces.raw()).into(),
            "primary_mime_type" => meta
                .map_or("application/octet-stream", |meta| meta.primary_mime_type())
                .into(),
            "queue_position" => m.queue_position.into(),
            "rate_download" => m.rate_download.into(),
            "rate_upload" => m.rate_upload.into(),
            "recheck_progress" => scalar(m.recheck_progress),
            "seconds_downloading" => duration(entry, now, false).into(),
            "seconds_seeding" => duration(entry, now, true).into(),
            "seed_idle_limit" => limits.idle_minutes.into(),
            "seed_idle_mode" => (limits.idle_mode as u8).into(),
            "seed_ratio_limit" => scalar(limits.seed_ratio()),
            "seed_ratio_mode" => (limits.ratio_mode as u8).into(),
            "sequential_download" => resume.sequential_download.unwrap_or_default().into(),
            "sequential_download_from_piece" => resume
                .sequential_download_from_piece
                .unwrap_or_default()
                .into(),
            "size_when_done" => progress.wanted.into(),
            "source" => meta.map_or("", |meta| meta.source.as_str()).into(),
            "start_date" => entry.date_started.into(),
            "status" => (derive_activity(
                &torrent.state,
                &entry.flags,
                torrent.has_metadata() && progress.completed == progress.wanted,
                self.queue.download_queue_enabled,
                self.queue.seed_queue_enabled,
            ) as u8)
                .into(),
            "torrent_file" => self
                .torrent_dir
                .join(format!("{}.torrent", torrent.info_hash.to_hex()))
                .to_string_lossy()
                .as_ref()
                .into(),
            "total_size" => torrent.blocks.total_size().into(),
            "tracker_list" => nested::tracker_list(trackers()),
            "tracker_stats" => nested::tracker_stats(trackers(), m.tracker_stats),
            "trackers" => nested::trackers(trackers()),
            "upload_limit" => (limits.upload.desired_bps / 1000).into(),
            "upload_limited" => limits.upload.enabled.into(),
            "upload_ratio" => ratio(RatioValue::from_bytes(
                resume.uploaded.unwrap_or_default(),
                progress.wanted,
            )),
            "uploaded_ever" => resume.uploaded.unwrap_or_default().into(),
            "webseeds" => strings(self.webseeds().iter().map(String::as_str)),
            "webseeds_sending_to_us" => m.swarm.webseeds_sending_to_us.into(),
            _ => Value::Null,
        }
    }

    fn name(&self) -> Value {
        self.entry
            .resume
            .name
            .as_deref()
            .filter(|name| !name.is_empty())
            .or_else(|| {
                self.entry
                    .torrent
                    .metainfo
                    .as_ref()
                    .map(|meta| meta.name.as_str())
            })
            .or_else(|| self.metrics.magnet.map(|magnet| magnet.name.as_str()))
            .filter(|name| !name.is_empty())
            .map_or_else(|| self.entry.torrent.info_hash.to_hex().into(), Value::from)
    }

    fn magnet(&self) -> String {
        self.entry
            .torrent
            .metainfo
            .as_ref()
            .and_then(|meta| meta.to_magnet())
            .or_else(|| self.metrics.magnet.and_then(MagnetMetainfo::to_magnet))
            .or_else(|| {
                MagnetMetainfo {
                    info_hash: Some(self.entry.torrent.info_hash),
                    name: self.entry.resume.name.clone().unwrap_or_default(),
                    ..MagnetMetainfo::default()
                }
                .to_magnet()
            })
            .unwrap_or_default()
    }

    fn announce_list(&self) -> Option<&AnnounceList> {
        self.entry
            .torrent
            .metainfo
            .as_ref()
            .map(|meta| &meta.announce_list)
            .or_else(|| self.metrics.magnet.map(|magnet| &magnet.announce_list))
    }

    fn webseeds(&self) -> &[String] {
        self.entry
            .torrent
            .metainfo
            .as_ref()
            .map(|meta| meta.webseeds.as_slice())
            .or_else(|| self.metrics.magnet.map(|magnet| magnet.webseeds.as_slice()))
            .unwrap_or_default()
    }

    fn error(&self) -> (u8, &str) {
        if let Some(error) = self.entry.flags.local_error.as_deref() {
            return (3, error);
        }
        match self.metrics.error {
            TrackerError::None => (0, ""),
            TrackerError::Warning(text) => (1, text),
            TrackerError::Error(text) => (2, text),
        }
    }
}
