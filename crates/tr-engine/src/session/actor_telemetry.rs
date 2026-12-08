//! Reactor-owned telemetry hooks: tick lag, subsystem drains, live JSON.

use std::time::Duration;
use tokio::time::Instant;

use super::{Completion, SessionActor};
use crate::bandwidth::{BandwidthScope, Direction};
use crate::peer::handshake::mse::MseCounts;
use crate::seams::HookOutcome;
use crate::session::io_faults::IoFault;
use crate::session::on_io::HookOutcomeRx;
use crate::stats::telemetry::{MetaSnapshot, RpcTelemetrySnapshot, bump_bucket};
use crate::stats::{json, proc::sample_proc_self};
use crate::torrent::TorrentState;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::verify::VerifyStep;

#[derive(Default)]
pub(super) struct TelemetryAux {
    pub(super) throttle_since: Option<Instant>,
    pub(super) mse_counts: MseCounts,
}

fn add(dst: &mut [u64], src: &[u64]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d = d.saturating_add(*s);
    }
}

fn add1(slot: &mut u64, n: u64) {
    *slot = slot.saturating_add(n);
}

impl SessionActor {
    /// Mutable reactor/disk counters.
    pub(super) fn tel(&mut self) -> &mut crate::stats::telemetry::ReactorDiskTelemetry {
        &mut self.telemetry.reactor_disk
    }

    pub(super) fn record_hook_outcome(&mut self, out: HookOutcome) {
        let t = self.tel();
        add1(&mut t.hook_runs, u64::from(out.ran));
        add1(&mut t.hook_timeouts, u64::from(out.timed_out));
        add1(&mut t.hook_nonzero, u64::from(out.nonzero));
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

    pub(super) fn submit_done_seeding_hook(&mut self, id: crate::torrent::TorrentId) {
        let (Some(entry), Some(dns)) = (
            self.inbox.state.torrents.torrents.get(&id),
            self.work.dns.as_mut(),
        ) else {
            return;
        };
        let ((cfg, seams), r) = ((&self.inbox.config, &self.inbox.seams), &entry.resume);
        let dir = [r.incomplete_dir.as_deref(), r.download_dir.as_deref()]
            .into_iter()
            .flatten()
            .find(|d| !d.is_empty())
            .map_or(cfg.config_dir.as_path(), std::path::Path::new);
        let ev = crate::session::scripts::ScriptEvent::DoneSeeding;
        match crate::session::on_io::submit_hook_outcome(dns, cfg, seams, ev, entry, dir) {
            Ok(Some(rx)) => self.watch_hook(rx),
            Ok(None) => {}
            Err(e) => log::warn!("done-seeding hook: {e}"),
        }
    }

    pub(super) fn watch_hook(&mut self, rx: HookOutcomeRx) {
        if self.work.reserve().is_ok() {
            let _ = self.work.spawn(async move {
                let out = rx.await.ok().and_then(Result::ok).unwrap_or_default();
                Completion::Hook(out)
            });
        } else {
            add1(&mut self.tel().hook_runs, 1);
        }
    }

    #[inline(never)]
    pub(super) fn note_tick_lag(&mut self, armed: Instant) {
        let ms = u64::try_from(Instant::now().saturating_duration_since(armed).as_millis())
            .unwrap_or(u64::MAX);
        let t = self.tel();
        bump_bucket(&mut t.tick_lag_ms_buckets, ms);
        t.tick_lag_max_ms = t.tick_lag_max_ms.max(ms);
    }

    #[inline(never)]
    pub(super) fn count_fault(&mut self, fault: IoFault) {
        if let Some(n) = self.tel().io_faults_by_kind.get_mut(fault.index()) {
            *n = n.saturating_add(1);
        }
    }

    /// Counts preserve-resume transitions: `skip` = Some(unreadable) on a found-data clear.
    pub(super) fn count_preserve(&mut self, skip: Option<bool>, entered: bool) {
        let t = self.tel();
        t.preserve_resume_enters += u64::from(entered);
        match skip {
            Some(true) => t.preserve_resume_skips += 1,
            Some(false) => t.preserve_resume_clears += 1,
            None => {}
        }
    }

    pub(super) fn count_hashed(&mut self, id: crate::torrent::TorrentId, step: &VerifyStep) {
        if let VerifyStep::Piece(piece, ..) = step
            && let Some(e) = self.inbox.state.torrents.torrents.get(&id)
        {
            let span = e.torrent.blocks.byte_span_for_piece(*piece);
            let n = span.end.saturating_sub(span.begin);
            let t = self.tel();
            t.verify_bytes_hashed = t.verify_bytes_hashed.saturating_add(n);
        }
    }

    /// Edge-detects the wire-pool throttle flag into trip and duration counters.
    #[inline(never)]
    pub(super) fn track_throttle(&mut self) {
        let now = Instant::now();
        match (self.work.pool_throttled, self.tel_aux.throttle_since) {
            (true, None) => {
                self.tel_aux.throttle_since = Some(now);
                let t = self.tel();
                t.disk_pool_throttled_trips = t.disk_pool_throttled_trips.saturating_add(1);
            }
            (false, Some(since)) => {
                self.tel_aux.throttle_since = None;
                let ms = now.saturating_duration_since(since).as_millis();
                let t = self.tel();
                t.disk_pool_throttled_ms = t
                    .disk_pool_throttled_ms
                    .saturating_add(u64::try_from(ms).unwrap_or(u64::MAX));
            }
            _ => {}
        }
    }

    #[inline(never)]
    pub(super) fn sample_proc(&mut self) {
        let now = u64::try_from(self.inbox.seams.clock.now_unix()).unwrap_or(0);
        self.telemetry.record_proc_sample(sample_proc_self(), now);
    }

    #[inline(never)]
    fn fold_utp_telemetry(&mut self) {
        let u = self.network.utp.take_telemetry();
        let t = &mut self.telemetry.transport;
        add1(&mut t.utp_rto, u.rto);
        add1(&mut t.utp_fast_resend, u.fast_resend);
        add1(&mut t.utp_mtu_probes, u.mtu_probes);
        add1(&mut t.utp_sack, u.sack);
        add1(&mut t.utp_burst_cap_hits, u.burst_cap_hits);
        add1(&mut t.utp_rx_drops, u.rx_drops);
        add1(&mut t.utp_malformed_closes, u.malformed_closes);
    }

    #[inline(never)]
    fn sample_speed_peaks(&mut self) {
        let now_ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let bw = &self.inbox.state.bandwidth;
        let down = bw
            .rates(BandwidthScope::Session, Direction::Download, now_ms)
            .map_or(0, |r| r.piece_bytes_per_second);
        let up = bw
            .rates(BandwidthScope::Session, Direction::Upload, now_ms)
            .map_or(0, |r| r.piece_bytes_per_second);
        self.network.manager.telemetry_mut().note_speed(down, up);
    }

    /// Drains all synchronous subsystem deltas into `self.telemetry`.
    #[inline(never)]
    pub(super) fn drain_subsystems(&mut self) {
        self.track_throttle();
        self.sync_disk_stats();
        self.sample_speed_peaks();
        self.network.manager.drain_telemetry(&mut self.telemetry);
        self.network.strikes.drain_telemetry(&mut self.telemetry);
        self.tel_aux.mse_counts.drain_telemetry(&mut self.telemetry);
        self.fold_utp_telemetry();
        let pex = self.network.book.take_pex_peers();
        add1(&mut self.telemetry.discovery.pex_peers, pex);
        self.network
            .discovery
            .announcer
            .drain_telemetry(&mut self.telemetry);
        if let Some(pm) = self.network.discovery.portmap.as_mut() {
            pm.drain_telemetry(&mut self.telemetry);
        }
        self.inbox
            .state
            .blocklist
            .drain_telemetry(&mut self.telemetry);
    }

    /// Copies pool and open-file counters from their owners into telemetry.
    #[inline(never)]
    fn sync_disk_stats(&mut self) {
        let pool = self.work.disk.stats();
        let mut files = self.inbox.state.open_files.stats();
        for w in &self.work.upload_workers {
            let s = w.files.stats();
            files.hits += s.hits;
            files.misses += s.misses;
            files.evict_idle += s.evict_idle;
            files.evict_cap += s.evict_cap;
            files.now += s.now;
            files.peak += s.peak;
        }
        let t = self.tel();
        t.disk_queue_depth_now = pool.queue_now;
        t.disk_queue_depth_peak = pool.queue_peak;
        t.disk_pool_full_rejects = pool.full_rejects;
        t.disk_dropped_skips = pool.dropped_skips;
        t.disk_jobs_by_kind = [0; 6];
        add(&mut t.disk_jobs_by_kind, &pool.jobs_by_kind);
        (t.disk_wait_ms_buckets, t.disk_run_ms_buckets) =
            (pool.wait_ms_buckets, pool.run_ms_buckets);
        let p = &mut self.telemetry.process;
        p.open_files_now = files.now;
        p.open_files_peak = p.open_files_peak.max(files.peak);
        p.open_files_hits = files.hits;
        p.open_files_misses = files.misses;
        p.open_files_evict_idle = files.evict_idle;
        p.open_files_evict_cap = files.evict_cap;
    }

    fn torrent_counts(&self) -> MetaSnapshot {
        let mut m = MetaSnapshot::default();
        for e in self.inbox.state.torrents.torrents.values() {
            m.torrents_total += 1;
            m.torrents_errored += u64::from(e.flags.local_error.is_some());
            match e.torrent.state {
                TorrentState::Stopped => m.torrents_paused += 1,
                TorrentState::Running => {
                    m.torrents_active += 1;
                    if completeness(e) == Completeness::Seed {
                        m.torrents_seeding += 1;
                    } else {
                        m.torrents_downloading += 1;
                    }
                }
                _ => {}
            }
        }
        m
    }

    /// Takes a fresh `/proc/self` sample, drains subsystems, and renders telemetry JSON.
    #[inline(never)]
    pub(super) fn telemetry_json(&mut self, rpc: &RpcTelemetrySnapshot) -> String {
        self.sample_proc();
        self.drain_subsystems();
        let clock = &self.inbox.seams.clock;
        let meta = MetaSnapshot {
            privacy_profile: self.inbox.config.profile,
            uptime_s: self.inbox.state.stats.current(clock).seconds_active,
            captured_unix_s: u64::try_from(clock.now_unix()).unwrap_or(0),
            ..self.torrent_counts()
        };
        json::to_json(&self.telemetry, &meta, rpc)
    }

    /// Async entry point used by `EngineCommand::TelemetryJson` to also pull DHT deltas.
    #[inline(never)]
    pub(super) async fn telemetry_json_live(&mut self, rpc: &RpcTelemetrySnapshot) -> String {
        if let Some(dht) = self.network.discovery.dht.clone() {
            let _ = tokio::time::timeout(
                Duration::from_millis(50),
                dht.drain_telemetry(&mut self.telemetry),
            )
            .await;
        }
        self.telemetry_json(rpc)
    }
}

#[cfg(test)]
#[path = "actor_telemetry_tests.rs"]
mod tests;
