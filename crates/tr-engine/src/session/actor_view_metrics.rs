//! Lazily computed scalar `TorrentMetrics` fields for `torrent_get` rows.

use crate::session::actor::SessionActor;
use crate::session::settings;
use crate::torrent::limits::SessionLimitValues;
use crate::torrent::peers_stats::{EtaEstimate, EtaInput, EtaSmoother};
use crate::torrent::queue::{idle_seconds_mono, is_stalled_stat};
use crate::torrent::state::{Activity, TorrentEntry};
use crate::view::torrent_scalars::TorrentMetrics;

use super::actor_view_row::missing_bytes;

/// Which lazy fields the request asked for.
#[derive(Clone, Copy, Default)]
pub(super) struct Lazy {
    eta: bool,
    stalled: bool,
    recheck: bool,
    metadata: bool,
    finished: bool,
    peer_limit: bool,
    pub(super) peers: bool,
    pub(super) trackers: bool,
    pub(super) availability: bool,
    pub(super) error: bool,
    pub(super) desired: bool,
    pub(super) announce_time: bool,
}

impl Lazy {
    pub(super) fn from_fields(fields: &[String]) -> Self {
        let has = |names: &[&str]| fields.iter().any(|f| names.contains(&f.as_str()));
        Self {
            eta: has(&["eta", "eta_idle"]),
            stalled: has(&["is_stalled"]),
            recheck: has(&["recheck_progress"]),
            metadata: has(&["metadata_percent_complete"]),
            finished: has(&["is_finished"]),
            peer_limit: has(&["peer_limit", "max_connected_peers"]),
            peers: has(&["peers"]),
            trackers: has(&["tracker_stats"]),
            availability: has(&["availability"]),
            error: has(&["error", "error_string"]),
            desired: has(&["desired_available"]),
            announce_time: has(&["manual_announce_time"]),
        }
    }
}

impl Lazy {
    pub(super) fn needs_rates(self) -> bool {
        self.eta
    }

    pub(super) fn needs_swarm(self) -> bool {
        self.eta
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
        let now_ms = self.now_utp();
        if lazy.stalled {
            let idle = idle_seconds_mono(activity, entry.flags.last_active_mono_ms, now_ms);
            m.is_stalled = is_stalled_stat(
                idle,
                queue.queue_stalled_enabled,
                queue.queue_stalled_minutes,
            );
        }
        if lazy.eta {
            m.eta = self.eta_for(entry, defaults, activity, m);
        }
    }

    fn eta_for(
        &self,
        entry: &TorrentEntry,
        defaults: SessionLimitValues,
        activity: Activity,
        m: &TorrentMetrics<'_>,
    ) -> EtaEstimate {
        let raw = &self.inbox.config.raw_settings;
        let global_ratio =
            settings::flag(raw, "ratio_limit_enabled", false).then_some(defaults.seed_ratio);
        let global_idle = settings::flag(raw, "idle_seeding_limit_enabled", false)
            .then_some(defaults.seed_idle_minutes);
        let left = missing_bytes(&entry.torrent);
        let size = entry.torrent.blocks.total_size();
        let state = entry.seed_limit_state(
            false,
            left == 0,
            size,
            self.inbox.seams.clock.now_unix(),
            Some(self.now_utp()),
        );
        let limits = entry.limits(defaults);
        // Without a swarm-wide piece map, a peer actively sending to us counts as full availability.
        let desired_available = if m.swarm.peers_sending_to_us > 0 {
            left
        } else {
            0
        };
        let input = EtaInput {
            download_bps: m.rate_download,
            upload_bps: m.rate_upload,
            left_until_done: left,
            desired_available,
            webseed_count: usize::from(self.work.webseeds.sending_to(entry.torrent.id)),
            seed_ratio: limits.seed_ratio_progress(global_ratio, state),
            idle_seconds_left: limits.idle_seconds_left(global_idle, state.idle_seconds),
        };
        EtaSmoother::default().estimate(activity, input, &self.inbox.seams.clock)
    }
}
