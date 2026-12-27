//! Project session and torrent views from the current actor revision.

use std::io;
use std::net::IpAddr;

use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::rpc_types::is_torrent_get_field;

use crate::bandwidth::{BandwidthScope, Direction};
use crate::discovery::announcer::DueAnnounce;
use crate::discovery::tracker_http::AnnounceRequest;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::state::{TorrentEntry, is_complete, is_done};
use crate::view::session_view::SessionStatsView;
use crate::view::{TorrentGetId, TorrentGetIds, TorrentGetMode, TorrentGetPage, TorrentGetReq};

use super::{SessionActor, accepts_wire};
use actor_view_metrics::Lazy;
use actor_view_row::RowCtx;

enum IdMatch<'a, I> {
    One(Option<&'a TorrentEntry>),
    Many(I),
}

impl<'a, I: Iterator<Item = &'a TorrentEntry>> Iterator for IdMatch<'a, I> {
    type Item = &'a TorrentEntry;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::One(item) => item.take(),
            Self::Many(iter) => iter.next(),
        }
    }
}

impl SessionActor {
    pub(super) fn torrent_get(
        &self,
        req: &TorrentGetReq,
        mode: TorrentGetMode,
    ) -> Result<TorrentGetPage, EngineError> {
        let fields: Vec<&str> = req
            .fields
            .iter()
            .map(String::as_str)
            .filter(|field| is_torrent_get_field(field))
            .collect();
        if fields.is_empty() {
            return Err(CodecError::Invalid("no fields specified".into()).into());
        }
        let lazy = Lazy::from_fields(&fields);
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
        let now = self.inbox.seams.clock.now_unix();
        let cutoff = now.saturating_sub(crate::view::RECENTLY_ACTIVE_SECONDS);
        let dir = self.inbox.config.config_dir.join("torrents");
        let torrents = &state.torrents.torrents;
        let ctx = RowCtx {
            fields: &fields,
            format: req.format,
            now,
            dir: &dir,
            limit_defaults,
            lazy,
        };
        let first = !matches!(mode, TorrentGetMode::Rows(_));
        let mut entries: Box<dyn Iterator<Item = &TorrentEntry> + '_> = match (&mode, &req.ids) {
            (TorrentGetMode::Rows(chunk), _) => {
                Box::new(chunk.iter().filter_map(|id| torrents.get(id)))
            }
            (_, TorrentGetIds::All) => Box::new(torrents.values()),
            (_, TorrentGetIds::RecentlyActive) => Box::new(
                torrents
                    .values()
                    .filter(move |e| e.torrent.date_changed() > cutoff),
            ),
            (_, TorrentGetIds::Selected(ids)) => Box::new(ids.iter().flat_map(move |id| {
                match id {
                    TorrentGetId::Id(n) => IdMatch::One(torrents.get(&TorrentId(u64::from(*n)))),
                    TorrentGetId::Hash(hash) => IdMatch::One(
                        state
                            .torrents
                            .id_by_hash(hash)
                            .and_then(|t| torrents.get(&t)),
                    ),
                    TorrentGetId::RecentlyActive => IdMatch::Many(
                        torrents
                            .values()
                            .filter(move |e| e.torrent.date_changed() > cutoff),
                    ),
                }
            })),
        };
        let limit = match mode {
            TorrentGetMode::First => crate::view::TORRENT_GET_CHUNK_SIZE,
            TorrentGetMode::Rows(_) | TorrentGetMode::SyncSnapshot => usize::MAX,
        };
        let rows = self.project_rows(entries.by_ref().take(limit), ctx);
        let rest = entries.map(|e| e.torrent.id).collect();
        Ok(TorrentGetPage {
            fields: if first {
                fields.into_iter().map(str::to_owned).collect()
            } else {
                Vec::new()
            },
            rows,
            removed: if first && req.ids == TorrentGetIds::RecentlyActive {
                self.removed.since(cutoff)
            } else {
                Vec::new()
            },
            rest,
        })
    }

    pub(super) fn session_stats(&self) -> Value {
        let state = &self.inbox.state;
        let torrents = &state.torrents.torrents;
        SessionStatsView {
            stats: &state.stats,
            clock: &self.inbox.seams.clock,
            torrent_count: torrents.len(),
            active_torrent_count: torrents.values().filter(|e| accepts_wire(e)).count(),
            download_bps: self.rate(BandwidthScope::Session, Direction::Download),
            upload_bps: self.rate(BandwidthScope::Session, Direction::Upload),
        }
        .session_stats()
    }

    fn rate(&self, scope: BandwidthScope<'_>, direction: Direction) -> u64 {
        let now = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        self.inbox
            .state
            .bandwidth
            .rates(scope, direction, now)
            .map_or(0, |r| r.piece_bytes_per_second)
    }

    pub(super) fn announce_request<'a>(
        &mut self,
        announce: &'a DueAnnounce,
    ) -> Result<AnnounceRequest<'a>, EngineError> {
        let private = self
            .inbox
            .state
            .torrents
            .id_by_hash(&announce.tier.info_hash)
            .and_then(|id| self.inbox.state.torrents.torrents.get(&id))
            .and_then(|entry| entry.torrent.metainfo.as_ref())
            .is_some_and(|m| m.is_private);
        let (peer_id, key) = announce.retired.unwrap_or_else(|| {
            let (id, key) = if private {
                self.identity.of(announce.tier.info_hash)
            } else {
                (self.network.peer_id, self.network.tracker_key)
            };
            (id.0, key)
        });
        let state = &self.inbox.state;
        let hash = announce.tier.info_hash;
        let entry = state
            .torrents
            .id_by_hash(&hash)
            .and_then(|id| state.torrents.torrents.get(&id))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "tracker torrent is missing"))?;
        let disc = &self.network.discovery;
        let port = disc
            .portmap
            .as_ref()
            .and_then(|portmap| portmap.advertised_port())
            .or(self.network.port)
            .ok_or_else(|| io::Error::other("no peer listener"))?;
        let (full, done) = (is_complete(&entry.torrent), is_done(entry));
        // Magnets have no metadata yet: report a nonzero `left` so trackers return seeders.
        let missing = if !entry.torrent.has_metadata() {
            MAGNET_LEFT_BYTES
        } else if done {
            0
        } else {
            actor_view_row::missing_bytes(&entry.torrent)
        };
        let stopping = announce.event == crate::discovery::announcer::AnnounceEvent::Stopped;
        let ip = |fam| disc.ip_cache.global_addr(fam).ok().flatten();
        let ipv4 = match ip(IpFamily::V4) {
            Some(IpAddr::V4(ip)) => Some(ip),
            _ => None,
        };
        let ipv6 = match ip(IpFamily::V6) {
            Some(IpAddr::V6(ip)) => Some(ip),
            _ => None,
        };
        let raw = &self.inbox.config.raw_settings;
        Ok(AnnounceRequest {
            info_hash: hash,
            peer_id,
            port: port.get(),
            uploaded: announce.bytes.uploaded,
            downloaded: announce.bytes.downloaded,
            left: missing,
            corrupt: announce.bytes.corrupt,
            key,
            num_want: if stopping { 0 } else { 80 },
            event: announce.event,
            partial_seed: done && !full,
            require_crypto: raw.get("encryption").and_then(Value::as_str) == Some("required"),
            ipv4,
            ipv6,
            tracker_id: announce.tracker_token.as_deref(),
        })
    }
}

pub(super) use super::actor_reload::IpRouteDone;
pub(super) use super::actor_wire::port_result;

/// Nonzero `left` announced for magnets whose metadata is still unknown.
const MAGNET_LEFT_BYTES: u64 = 16_384;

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

#[cfg(test)]
#[tokio::test(flavor = "current_thread")]
async fn f19_tracker_key_partial_seed_left_and_f02_magnet_defaults()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::discovery::announcer::AnnounceEvent;
    use crate::torrent::lifecycle::AddTorrentParams;
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};

    let clock = crate::seams::ManualClock::new(10_000);
    let (mut a, _tmp) = super::actor_verify::post::memleak_tests::make_actor(&clock, "f19")?;
    let port = tr_codec::Port::new(51_413)?;
    a.network.port = Some(port);
    let m = parse_torrent(&makemeta(&MakemetaInput {
        name: "pair",
        files: &[("a", 16_384), ("b", 16_384)],
        piece_size: 16_384,
        piece_hashes: &[[5; 20], [6; 20]],
        ..Default::default()
    })?)?;
    let hash = m.info_hash.ok_or("hash")?;
    let add = |a: &mut SessionActor, info_hash, metainfo| {
        a.inbox.state.torrents.add(AddTorrentParams {
            info_hash,
            metainfo,
            resume_bytes: None,
            is_new_torrent: true,
            ctor_paused: Some(true),
            download_dir: "/dl".into(),
            incomplete_dir: None,
            now_unix: 10,
            has_local_data_override: None,
        })
    };
    let id = add(&mut a, hash, Some(m))?;
    let mag = tr_codec::InfoHash::from_bytes([9; 20]);
    let _ = add(&mut a, mag, None)?;
    let raw = a.inbox.config.raw_settings.as_object_mut().ok_or("obj")?;
    raw.insert("default_trackers".into(), "http://def.example/ann".into());
    a.register_torrents();
    assert!(a.network.discovery.announcer.tracker_stats(mag).is_empty());
    let ann = &mut a.network.discovery.announcer;
    ann.queue_event(hash, AnnounceEvent::Started, 10);
    let due = ann.tick(10).announces.into_iter().next().ok_or("due")?;
    let entries = &mut a.inbox.state.torrents.torrents;
    let resume = &mut entries.get_mut(&id).ok_or("e")?.resume;
    resume.uploaded = Some(500);
    resume.downloaded = Some(600);
    let leech = a.announce_request(&due)?;
    assert_eq!((leech.uploaded, leech.downloaded), (0, 0));
    assert_eq!((leech.key, leech.left), (a.network.tracker_key, 32_768));
    assert_ne!(leech.key, u32::from(port.get()));
    let e = a.inbox.state.torrents.torrents.get_mut(&id).ok_or("e")?;
    e.torrent.completed_blocks.set(0, true);
    e.resume.dnd = vec![false, true];
    let partial = a.announce_request(&due)?;
    assert_eq!((partial.left, partial.partial_seed), (0, true));
    Ok(())
}
