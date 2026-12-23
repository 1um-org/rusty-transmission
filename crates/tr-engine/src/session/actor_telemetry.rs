//! Reactor-owned telemetry hooks: tick lag, throttle edges, proc sampling, live JSON.

use std::path::Path;
use std::time::Duration;
use tokio::time::Instant;

use super::actor_work::VerifyCompletion;
use super::{Completion, SessionActor};
use crate::disk::DiskJobKind;
use crate::peer::handshake::{EncryptionMode, mse::MseCounts};
use crate::seams::HookOutcome;
use crate::session::io_faults::IoFault;
use crate::session::on_io::{submit_hook_outcome, transport_prefs};
use crate::session::scripts::ScriptEvent;
use crate::session::settings;
use crate::stats::telemetry::{MetaSnapshot, RpcTelemetrySnapshot, build_commit, bump_bucket};
use crate::stats::{json, proc::ProcSample, proc::sample_proc_self, telemetry::HandlerKind};
use crate::torrent::TorrentId;

#[path = "actor_telemetry_sync.rs"]
pub(super) mod sync;
use sync::add1;

/// Minimum spacing between non-forced `/proc/self` samples.
const PROC_SAMPLE_MIN_GAP: Duration = Duration::from_secs(1);

pub(super) struct TelemetryAux {
    pub(super) boot_instant: Instant,
    pub(super) boot_unix_s: u64,
    pub(super) reactor_busy_us: u64,
    pub(super) throttle_since: Option<Instant>,
    pub(super) mse_counts: MseCounts,
    pub(super) proc_sampling: bool,
    pub(super) proc_sampled_at: Option<Instant>,
    /// Open files held by workers currently checked out to the blocking pool.
    pub(super) inflight_open: u64,
    /// Last cumulative DHT snapshot already folded for the current DHT actor.
    pub(super) dht_seen: crate::discovery::dht::DhtTelemetrySnapshot,
}

impl TelemetryAux {
    pub(super) fn new(boot_unix_s: u64) -> Self {
        Self {
            boot_instant: Instant::now(),
            boot_unix_s,
            reactor_busy_us: 0,
            throttle_since: None,
            mse_counts: MseCounts::default(),
            proc_sampling: false,
            proc_sampled_at: None,
            inflight_open: 0,
            dht_seen: crate::discovery::dht::DhtTelemetrySnapshot::default(),
        }
    }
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

    /// Accumulates active select-arm poll wall microseconds and updates `reactor_busy_ms`.
    #[inline(never)]
    pub(super) fn record_reactor_busy_us(&mut self, us: u64) {
        self.tel_aux.reactor_busy_us = self.tel_aux.reactor_busy_us.saturating_add(us);
        self.telemetry.reactor_disk.reactor_busy_ms = self.tel_aux.reactor_busy_us / 1000;
    }

    /// Records one finished handler; `busy_us` is its poll time when it may have suspended.
    pub(super) fn note_handler(&mut self, kind: HandlerKind, from: Instant, busy_us: Option<u64>) {
        let wall_us = u64::try_from(from.elapsed().as_micros()).unwrap_or(u64::MAX);
        self.record_reactor_busy_us(busy_us.unwrap_or(wall_us));
        self.tel().note_handler(kind, wall_us / 1000);
    }

    /// Cancels a verify completion arriving during shutdown while folding its telemetry.
    #[inline(never)]
    pub(super) fn finish_closing_verify(&mut self, mut done: VerifyCompletion) {
        let t = self.tel();
        t.verify_cancelled = t.verify_cancelled.saturating_add(1);
        self.count_verify_bytes(&done);
        if let Ok((ref mut next, ..)) = done.result {
            self.fold_verify_files(next.as_mut());
        }
        self.work
            .cancel_verify(done.id, &mut self.telemetry.process);
    }

    #[inline(never)]
    fn meta_snapshot(&self) -> MetaSnapshot {
        let raw = &self.inbox.config.raw_settings;
        let cfg_encryption_mode = match self.encryption_mode() {
            EncryptionMode::ClearPreferred => 0,
            EncryptionMode::EncryptionPreferred => 1,
            EncryptionMode::EncryptionRequired => 2,
        };
        MetaSnapshot {
            privacy_profile: self.inbox.config.profile,
            build_commit: build_commit(),
            boot_unix_s: self.tel_aux.boot_unix_s,
            uptime_s: Instant::now()
                .saturating_duration_since(self.tel_aux.boot_instant)
                .as_secs(),
            captured_unix_s: u64::try_from(self.inbox.seams.clock.now_unix()).unwrap_or(0),
            cfg_peer_limit_global: settings::number(raw, "peer_limit_global", 200),
            cfg_peer_limit_per_torrent: u64::try_from(settings::peer_limit_per_torrent(raw))
                .unwrap_or(u64::MAX),
            cfg_cache_size_mib: settings::number(raw, "cache_size_mib", 4).min(64),
            cfg_upload_slots_per_torrent: u64::try_from(settings::upload_slots_per_torrent(raw))
                .unwrap_or(u64::MAX),
            cfg_encryption_mode,
            cfg_utp_enabled: u64::from(transport_prefs(raw).0),
            cfg_dht_enabled: u64::from(settings::flag(raw, "dht_enabled", false)),
            ..self.torrent_counts()
        }
    }

    /// Schedules a non-blocking proc sample, drains subsystems, and renders telemetry JSON.
    #[inline(never)]
    pub(super) fn telemetry_json(&mut self, rpc: &RpcTelemetrySnapshot) -> String {
        self.schedule_proc_sample(false);
        self.drain_subsystems();
        let meta = self.meta_snapshot();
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
#[path = "actor_telemetry_meta_tests.rs"]
mod meta_tests;
#[cfg(test)]
#[path = "actor_telemetry_swarm_tests.rs"]
mod swarm_tests;
#[cfg(test)]
#[path = "actor_telemetry_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "actor_telemetry_transport_tests.rs"]
mod transport_tests;
