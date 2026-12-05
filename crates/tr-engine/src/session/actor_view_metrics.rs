//! Lazily computed scalar `TorrentMetrics` fields for `torrent_get` rows.

use crate::session::actor::SessionActor;
use crate::session::settings;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::peers_stats::{EtaEstimate, EtaInput, EtaSmoother};
use crate::torrent::queue::{idle_seconds_mono, is_stalled_stat};
use crate::torrent::state::{Activity, TorrentEntry};
use crate::view::torrent_scalars::TorrentMetrics;

use super::actor_view_row::missing_bytes;

/// Which requested fields need non-default metrics or scratch work.
#[derive(Clone, Copy, Default)]
pub(super) struct Lazy {
    eta: bool,
    stalled: bool,
    recheck: bool,
    metadata: bool,
    finished: bool,
    peer_limit: bool,
    pub(super) rate_download: bool,
    pub(super) rate_upload: bool,
    pub(super) queue_position: bool,
    pub(super) peers_connected: bool,
    swarm: bool,
    pub(super) peers: bool,
    pub(super) trackers: bool,
    pub(super) availability: bool,
    pub(super) error: bool,
    pub(super) desired: bool,
    pub(super) announce_time: bool,
}

impl Lazy {
    pub(super) fn from_fields(fields: &[&str]) -> Self {
        let mut lazy = Self::default();
        for &field in fields {
            match field {
                "eta" | "eta_idle" => lazy.eta = true,
                "is_stalled" => lazy.stalled = true,
                "recheck_progress" => lazy.recheck = true,
                "metadata_percent_complete" => lazy.metadata = true,
                "is_finished" => lazy.finished = true,
                "peer_limit" | "max_connected_peers" => lazy.peer_limit = true,
                "rate_download" => lazy.rate_download = true,
                "rate_upload" => lazy.rate_upload = true,
                "queue_position" => lazy.queue_position = true,
                "peers_connected" => lazy.peers_connected = true,
                "peers_from"
                | "peers_sending_to_us"
                | "peers_getting_from_us"
                | "webseeds_sending_to_us" => lazy.swarm = true,
                "peers" => lazy.peers = true,
                "tracker_stats" => lazy.trackers = true,
                "availability" => {
                    lazy.availability = true;
                    lazy.swarm = true;
                }
                "error" | "error_string" => lazy.error = true,
                "desired_available" => lazy.desired = true,
                "manual_announce_time" => lazy.announce_time = true,
                _ => {}
            }
        }
        lazy
    }

    pub(super) fn needs_rates(self) -> bool {
        self.eta
    }

    pub(super) fn needs_swarm(self) -> bool {
        self.swarm
    }

    pub(super) fn needs_scratch(self) -> bool {
        self.peers
            || self.trackers
            || self.availability
            || self.error
            || self.desired
            || self.announce_time
    }
}

impl SessionActor {
    /// Fill the lazily requested scalar metrics. Fields not requested stay defaulted.
    pub(super) fn fill_lazy_metrics(
        &self,
        entry: &TorrentEntry,
        defaults: SessionLimitValues,
        lazy: Lazy,
        m: &mut TorrentMetrics<'_>,
    ) {
        let id = entry.torrent.id;
        if lazy.finished {
            m.is_finished = entry.flags.finished_by_limit;
        }
        if lazy.peer_limit {
            let raw = &self.inbox.config.raw_settings;
            let default = u16::try_from(settings::peer_limit_per_torrent(raw)).unwrap_or(u16::MAX);
            m.peer_limit = entry.resume.max_peers.or(Some(default));
        }
        if lazy.recheck {
            m.recheck_progress = self.work.verifying.progress(id);
        }
        if lazy.metadata {
            m.metadata_percent_complete = self
                .network
                .metadata
                .get(&id)
                .map_or(0.0, |(_, download)| download.percent());
        }
        if !(lazy.stalled || lazy.eta) {
            return;
        }
        let queue = &self.inbox.state.torrents.queue_cfg;
        let activity = entry.activity(queue);
        if lazy.stalled {
            let idle = idle_seconds_mono(activity, entry.flags.last_active_mono_ms, self.now_utp());
            m.is_stalled = is_stalled_stat(
                idle,
                queue.queue_stalled_enabled,
                queue.queue_stalled_minutes,
            );
        }
        if lazy.eta {
            m.eta = self.eta_for(entry, defaults, activity, lazy.needs_swarm(), m);
        }
    }

    fn eta_for(
        &self,
        entry: &TorrentEntry,
        defaults: SessionLimitValues,
        activity: Activity,
        has_swarm: bool,
        m: &TorrentMetrics<'_>,
    ) -> EtaEstimate {
        if !matches!(activity, Activity::Download | Activity::Seed) {
            return EtaEstimate::default();
        }
        let left = missing_bytes(&entry.torrent);
        let input = match activity {
            Activity::Download => {
                // Without a swarm-wide piece map, a peer actively sending to us counts as full availability.
                let sending = m.swarm.peers_sending_to_us > 0
                    || (!has_swarm && self.has_sending_peer(entry.torrent.id));
                EtaInput {
                    download_bps: m.rate_download,
                    left_until_done: left,
                    desired_available: if sending { left } else { 0 },
                    webseed_count: usize::from(self.work.webseeds.sending_to(entry.torrent.id)),
                    ..EtaInput::default()
                }
            }
            Activity::Seed => {
                let raw = &self.inbox.config.raw_settings;
                let global_ratio = settings::flag(raw, "ratio_limit_enabled", false)
                    .then_some(defaults.seed_ratio);
                let global_idle = settings::flag(raw, "idle_seeding_limit_enabled", false)
                    .then_some(defaults.seed_idle_minutes);
                let size = entry.torrent.blocks.total_size();
                let state = entry.seed_limit_state(
                    false,
                    left == 0,
                    size,
                    self.inbox.seams.clock.now_unix(),
                    Some(self.now_utp()),
                );
                let limits = entry.limits(defaults);
                EtaInput {
                    upload_bps: m.rate_upload,
                    seed_ratio: limits.seed_ratio_progress(global_ratio, state),
                    idle_seconds_left: limits.idle_seconds_left(global_idle, state.idle_seconds),
                    ..EtaInput::default()
                }
            }
            _ => return EtaEstimate::default(),
        };
        EtaSmoother::default().estimate(activity, input, &self.inbox.seams.clock)
    }
}
