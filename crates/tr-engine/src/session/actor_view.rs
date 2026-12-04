//! Project session and torrent views from the current actor revision.

use std::io;
use std::net::IpAddr;

use tr_codec::json::Value;

use crate::bandwidth::{BandwidthScope, Direction};
use crate::discovery::announcer::DueAnnounce;
use crate::discovery::tracker_http::AnnounceRequest;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::view::session_view::SessionStatsView;
use crate::view::{
    TorrentGetId, TorrentGetIds, TorrentGetMode, TorrentGetPage, TorrentGetReq, torrent_get_page,
};

use super::{SessionActor, accepts_wire};
use actor_view_metrics::Lazy;

impl SessionActor {
    pub(super) fn torrent_get(
        &self,
        req: &TorrentGetReq,
        mode: TorrentGetMode,
    ) -> Result<TorrentGetPage, EngineError> {
        if let TorrentGetMode::Chunk {
            expected_revision: Some(exp),
            ..
        } = mode
            && exp != self.revision
        {
            return Ok(TorrentGetPage::changed(self.revision));
        }
        let state = &self.inbox.state;
        let raw = &self.inbox.config.raw_settings;
        let limit_defaults = SessionLimitValues {
            download_bps: settings::number(raw, "speed_limit_down", 100).saturating_mul(1000),
            upload_bps: settings::number(raw, "speed_limit_up", 100).saturating_mul(1000),
            seed_ratio: raw
                .get("ratio_limit")
                .and_then(Value::as_f64)
                .unwrap_or(2.0),
            seed_idle_minutes: u16::try_from(settings::number(raw, "idle_seeding_limit", 30))
                .unwrap_or(u16::MAX),
        };
        let has = |name: &str| req.fields.iter().any(|f| f == name);
        let (need_dl, need_ul, need_qpos, need_pconn) = (
            has("rate_download"),
            has("rate_upload"),
            has("queue_position"),
            has("peers_connected"),
        );
        let lazy = Lazy::from_fields(&req.fields);
        let need_swarm = lazy.needs_swarm()
            || req.fields.iter().any(|f| {
                matches!(
                    f.as_str(),
                    "peers_from"
                        | "peers_sending_to_us"
                        | "peers_getting_from_us"
                        | "webseeds_sending_to_us"
                        | "availability"
                )
            });
        let cutoff = self
            .inbox
            .seams
            .clock
            .now_unix()
            .saturating_sub(crate::view::RECENTLY_ACTIVE_SECONDS);
        let dir = self.inbox.config.config_dir.join("torrents");
        let torrents = &state.torrents.torrents;
        let wanted = |t: &crate::torrent::Torrent| match &req.ids {
            TorrentGetIds::All | TorrentGetIds::Selected(_) => true,
            TorrentGetIds::RecentlyActive => t.date_changed() > cutoff,
        };
        let matched: Vec<&TorrentEntry> = match &req.ids {
            TorrentGetIds::Selected(ids) => ids
                .iter()
                .flat_map(|id| -> Vec<&TorrentEntry> {
                    match id {
                        TorrentGetId::Id(n) => torrents
                            .get(&TorrentId(u64::from(*n)))
                            .into_iter()
                            .collect(),
                        TorrentGetId::Hash(hash) => state
                            .torrents
                            .id_by_hash(hash)
                            .and_then(|tid| torrents.get(&tid))
                            .into_iter()
                            .collect(),
                        TorrentGetId::RecentlyActive => torrents
                            .values()
                            .filter(|e| actor_view_row::matches_id(&e.torrent, id, cutoff))
                            .collect(),
                    }
                })
                .collect(),
            _ => torrents.values().filter(|e| wanted(&e.torrent)).collect(),
        };
        let need = [need_dl, need_ul, need_qpos, need_pconn, need_swarm];
        let now = self.inbox.seams.clock.now_unix();
        let recent = req.ids == TorrentGetIds::RecentlyActive;
        let removed_of = |page: &mut TorrentGetPage| {
            page.removed = self.removed.since(cutoff);
        };
        // `matched` is already pre-filtered by `req.ids`; page building must not
        // filter again, or duplicate Selected IDs would multiply rows.
        let all = TorrentGetReq {
            ids: TorrentGetIds::All,
            fields: req.fields.clone(),
            format: req.format,
        };
        match mode {
            TorrentGetMode::Chunk { offset, .. } => {
                let end = offset
                    .saturating_add(crate::view::TORRENT_GET_CHUNK_SIZE)
                    .min(matched.len());
                let has_more =
                    matched.len() > offset.saturating_add(crate::view::TORRENT_GET_CHUNK_SIZE);
                let slice = matched.get(offset.min(end)..end).unwrap_or(&[]);
                let scratch = self.view_scratches(slice, lazy);
                let peers = self.peer_view_rows(&scratch);
                let views =
                    self.torrent_views(slice, (&scratch, &peers), &dir, limit_defaults, need, lazy);
                let mut page = torrent_get_page(
                    &all,
                    TorrentGetMode::SyncSnapshot,
                    self.revision,
                    now,
                    &views,
                    &[],
                )?;
                page.has_more = has_more;
                if offset != 0 {
                    page.fields.clear();
                } else if recent {
                    removed_of(&mut page);
                }
                Ok(page)
            }
            TorrentGetMode::SyncSnapshot => {
                let scratch = self.view_scratches(&matched, lazy);
                let peers = self.peer_view_rows(&scratch);
                let views = self.torrent_views(
                    &matched,
                    (&scratch, &peers),
                    &dir,
                    limit_defaults,
                    need,
                    lazy,
                );
                let mut page = torrent_get_page(&all, mode, self.revision, now, &views, &[])?;
                if recent {
                    removed_of(&mut page);
                }
                Ok(page)
            }
        }
    }

    pub(super) fn session_stats(&self) -> Value {
        let state = &self.inbox.state;
        SessionStatsView {
            stats: &state.stats,
            clock: &self.inbox.seams.clock,
            torrent_count: state.torrents.torrents.len(),
            active_torrent_count: state
                .torrents
                .torrents
                .values()
                .filter(|entry| accepts_wire(entry))
                .count(),
            download_bps: self.rate(BandwidthScope::Session, Direction::Download),
            upload_bps: self.rate(BandwidthScope::Session, Direction::Upload),
        }
        .session_stats()
    }

    fn rate(&self, scope: BandwidthScope<'_>, direction: Direction) -> u64 {
        self.inbox
            .state
            .bandwidth
            .rates(
                scope,
                direction,
                i64::try_from(self.now_utp()).unwrap_or(i64::MAX),
            )
            .map_or(0, |r| r.piece_bytes_per_second)
    }
}

pub(super) use super::actor_reload::IpRouteDone;
pub(super) use super::actor_wire::port_result;

/// Nonzero `left` announced for magnets whose metadata is still unknown.
const MAGNET_LEFT_BYTES: u64 = 16_384;

impl SessionActor {
    pub(super) fn announce_request<'a>(
        &self,
        announce: &'a DueAnnounce,
    ) -> Result<AnnounceRequest<'a>, EngineError> {
        let state = &self.inbox.state;
        let hash = announce.tier.info_hash;
        let entry = state
            .torrents
            .id_by_hash(&hash)
            .and_then(|id| state.torrents.torrents.get(&id))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "tracker torrent is missing"))?;
        let port = self
            .network
            .discovery
            .portmap
            .as_ref()
            .and_then(|portmap| portmap.advertised_port())
            .or(self.network.port)
            .ok_or_else(|| io::Error::other("no peer listener"))?;
        // Magnets have no metadata yet: report a nonzero `left` so trackers return seeders.
        let missing = if entry.torrent.has_metadata() {
            actor_view_row::missing_bytes(&entry.torrent)
        } else {
            MAGNET_LEFT_BYTES
        };
        let done = is_complete(&entry.torrent);
        let stopping = matches!(
            announce.event,
            crate::discovery::announcer::AnnounceEvent::Stopped
        );
        let ip = |fam| {
            self.network
                .discovery
                .ip_cache
                .global_addr(fam)
                .ok()
                .flatten()
        };
        let ipv4 = match ip(IpFamily::V4) {
            Some(IpAddr::V4(ip)) => Some(ip),
            _ => None,
        };
        let ipv6 = match ip(IpFamily::V6) {
            Some(IpAddr::V6(ip)) => Some(ip),
            _ => None,
        };
        Ok(AnnounceRequest {
            info_hash: hash,
            peer_id: self.network.peer_id.0,
            port: port.get(),
            uploaded: entry.resume.uploaded.unwrap_or_default(),
            downloaded: entry.resume.downloaded.unwrap_or_default(),
            left: missing,
            corrupt: entry.resume.corrupt.unwrap_or_default(),
            key: u32::from(port.get()),
            num_want: if stopping || done { 0 } else { 80 },
            event: announce.event,
            partial_seed: !done
                && crate::torrent::completion::completeness(entry)
                    == crate::torrent::completion::Completeness::PartialSeed,
            require_crypto: self
                .inbox
                .config
                .raw_settings
                .get("encryption")
                .and_then(tr_codec::json::Value::as_str)
                == Some("required"),
            ipv4,
            ipv6,
            tracker_id: announce.tracker_token.as_deref(),
        })
    }
}

#[path = "actor_view_tracker.rs"]
mod actor_view_tracker;

#[cfg(test)]
#[path = "actor_view_tests.rs"]
mod tests;

#[path = "actor_view_metrics.rs"]
mod actor_view_metrics;
#[path = "actor_view_row.rs"]
mod actor_view_row;
#[path = "actor_view_scratch.rs"]
mod actor_view_scratch;
