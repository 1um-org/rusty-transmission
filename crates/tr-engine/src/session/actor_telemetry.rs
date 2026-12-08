//! Reactor-owned telemetry hooks: tick lag, throttle edges, proc sampling, live JSON.

use std::path::Path;
use std::time::Duration;
use tokio::time::Instant;

use super::{Completion, SessionActor};
use crate::disk::DiskJobKind;
use crate::peer::handshake::mse::MseCounts;
use crate::seams::HookOutcome;
use crate::session::io_faults::IoFault;
use crate::session::on_io::submit_hook_outcome;
use crate::session::scripts::ScriptEvent;
use crate::stats::telemetry::{MetaSnapshot, RpcTelemetrySnapshot, bump_bucket};
use crate::stats::{json, proc::ProcSample, proc::sample_proc_self};
use crate::torrent::TorrentId;

#[path = "actor_telemetry_sync.rs"]
pub(super) mod sync;
use sync::add1;

/// Minimum spacing between non-forced `/proc/self` samples.
const PROC_SAMPLE_MIN_GAP: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(super) struct TelemetryAux {
    pub(super) throttle_since: Option<Instant>,
    pub(super) mse_counts: MseCounts,
    pub(super) proc_sampling: bool,
    pub(super) proc_sampled_at: Option<Instant>,
    /// Open files held by workers currently checked out to the blocking pool.
    pub(super) inflight_open: u64,
    /// Last cumulative DHT snapshot already folded for the current DHT actor.
    pub(super) dht_seen: crate::discovery::dht::DhtTelemetrySnapshot,
}

fn ms_since(since: Instant) -> u64 {
    u64::try_from(Instant::now().saturating_duration_since(since).as_millis()).unwrap_or(u64::MAX)
}

impl SessionActor {
    /// Mutable reactor/disk counters.
    pub(super) fn tel(&mut self) -> &mut crate::stats::telemetry::ReactorDiskTelemetry {
        &mut self.telemetry.reactor_disk
    }

    #[inline(never)]
    pub(super) fn record_hook_outcome(&mut self, out: HookOutcome) {
        let t = self.tel();
        add1(&mut t.hook_runs, u64::from(out.ran));
        add1(&mut t.hook_timeouts, u64::from(out.timed_out));
        add1(&mut t.hook_nonzero, u64::from(out.nonzero));
        if let Some(dns) = &mut self.work.dns {
            dns.pump();
        }
    }

    /// Counts a rebind rollback under `VpnStrict`.
    pub(super) fn note_vpn_rollback(&mut self) {
        if self.inbox.config.profile.is_strict() {
            self.network
                .discovery
                .announcer
                .net_counters()
                .vpn_rollback();
        }
    }

    /// Checks the blocklist and bumps `blocklist_hits` on a match (zero atomics).
    pub(super) fn is_ip_blocked(&mut self, ip: std::net::IpAddr) -> bool {
        let blocked = self.inbox.state.blocklist.is_blocked(ip);
        if blocked {
            self.inbox.state.blocklist.note_hit();
        }
        blocked
    }

    #[inline(never)]
    pub(super) fn submit_done_seeding_hook(&mut self, id: TorrentId) {
        self.submit_torrent_dir_hook(id, ScriptEvent::DoneSeeding);
    }

    /// Submits the torrent-added hook for a freshly committed torrent.
    #[inline(never)]
    pub(super) fn submit_added_hook(&mut self, hash: tr_codec::InfoHash) {
        if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash) {
            self.submit_torrent_dir_hook(id, ScriptEvent::Added);
        }
    }

    #[inline(never)]
    fn submit_torrent_dir_hook(&mut self, id: TorrentId, ev: ScriptEvent) {
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let (cfg, r) = (&self.inbox.config, &entry.resume);
        let dir = [r.incomplete_dir.as_deref(), r.download_dir.as_deref()]
            .into_iter()
            .flatten()
            .find(|d| !d.is_empty())
            .map_or(cfg.config_dir.as_path(), Path::new)
            .to_path_buf();
        self.run_hook_event(id, ev, &dir);
    }

    /// Submits a hook and tracks its outcome; a full work queue skips the hook untracked.
    #[inline(never)]
    pub(super) fn run_hook_event(&mut self, id: TorrentId, ev: ScriptEvent, dir: &Path) {
        let Ok(handle) = self.work.reserve_handle() else {
            return log::warn!("hook skipped: session work queue is full");
        };
        let (Some(entry), Some(dns)) = (
            self.inbox.state.torrents.torrents.get(&id),
            self.work.dns.as_mut(),
        ) else {
            return;
        };
        match submit_hook_outcome(dns, &self.inbox.config, &self.inbox.seams, ev, entry, dir) {
            Ok(Some(rx)) => self.work.spawn_reserved(&handle, async move {
                Completion::Hook(rx.await.unwrap_or_default())
            }),
            Ok(None) => {}
            Err(e) => log::warn!("hook: {e}"),
        }
    }

    #[inline(never)]
    pub(super) fn note_tick_lag(&mut self, armed: Instant) {
        let ms = ms_since(armed);
        let t = self.tel();
        bump_bucket(&mut t.tick_lag_ms_buckets, ms);
        t.tick_lag_max_ms = t.tick_lag_max_ms.max(ms);
    }

    /// The single place an I/O fault is counted; callers go through `fail_torrent_io`.
    #[inline(never)]
    pub(super) fn count_fault(&mut self, fault: IoFault) {
        if let Some(n) = self.tel().io_faults_by_kind.get_mut(fault.index()) {
            *n = n.saturating_add(1);
        }
    }

    /// Records wire-pool throttle edges exactly: a trip on entry, elapsed ms on exit.
    #[inline(never)]
    pub(super) fn set_pool_throttled(&mut self, throttled: bool) {
        if self.work.pool_throttled == throttled {
            return;
        }
        self.work.pool_throttled = throttled;
        if throttled {
            self.tel_aux.throttle_since = Some(Instant::now());
            add1(&mut self.tel().disk_pool_throttled_trips, 1);
        } else if let Some(since) = self.tel_aux.throttle_since.take() {
            add1(&mut self.tel().disk_pool_throttled_ms, ms_since(since));
        }
    }

    /// Schedules one coalesced, off-reactor `/proc/self` sample (<= 1/s unless forced).
    #[inline(never)]
    pub(super) fn schedule_proc_sample(&mut self, force: bool) {
        let aux = &self.tel_aux;
        let fresh = aux
            .proc_sampled_at
            .is_some_and(|at| Instant::now().saturating_duration_since(at) < PROC_SAMPLE_MIN_GAP);
        if aux.proc_sampling || (!force && fresh) {
            return;
        }
        let job = |r: Result<ProcSample, _>| Completion::ProcSample(r.ok());
        if self
            .work
            .disk(DiskJobKind::Read, sample_proc_self, job)
            .is_ok()
        {
            self.tel_aux.proc_sampling = true;
        }
    }

    #[inline(never)]
    pub(super) fn finish_proc_sample(&mut self, sample: Option<ProcSample>) {
        self.tel_aux.proc_sampling = false;
        self.tel_aux.proc_sampled_at = Some(Instant::now());
        // A failed or all-zero read must not clobber the last good sample.
        let Some(sample) = sample else {
            return;
        };
        if cfg!(target_os = "linux") && sample == ProcSample::default() {
            return;
        }
        let now = u64::try_from(self.inbox.seams.clock.now_unix()).unwrap_or(0);
        self.telemetry.record_proc_sample(sample, now);
    }

    /// Schedules a non-blocking proc sample, drains subsystems, and renders telemetry JSON.
    #[inline(never)]
    pub(super) fn telemetry_json(&mut self, rpc: &RpcTelemetrySnapshot) -> String {
        self.schedule_proc_sample(false);
        self.drain_subsystems();
        let clock = &self.inbox.seams.clock;
        let meta = MetaSnapshot {
            privacy_profile: self.inbox.config.profile,
            uptime_s: self.inbox.state.stats.current(clock).seconds_active,
            captured_unix_s: u64::try_from(clock.now_unix()).unwrap_or(0),
            ..self.torrent_counts()
        };
        // Report a still-open throttle interval without committing it twice later.
        let open_ms = self.tel_aux.throttle_since.map_or(0, ms_since);
        let committed = self.tel().disk_pool_throttled_ms;
        self.tel().disk_pool_throttled_ms = committed.saturating_add(open_ms);
        let out = json::to_json(&self.telemetry, &meta, rpc);
        self.tel().disk_pool_throttled_ms = committed;
        out
    }
}

#[cfg(test)]
#[path = "actor_telemetry_counter_tests.rs"]
mod counter_tests;
#[cfg(test)]
#[path = "actor_telemetry_tests.rs"]
mod tests;
