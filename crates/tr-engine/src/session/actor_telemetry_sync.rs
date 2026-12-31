//! Synchronous subsystem drains and open-file accounting for the telemetry layer.

use crate::bandwidth::{BandwidthScope, Direction};
use crate::discovery::dht::{DhtHandle, DhtTelemetrySnapshot};
use crate::disk::open_files::{OpenFiles, OpenFilesDeltas};
use crate::session::actor::actor_work::{VerifyCompletion, VerifySlot, VerifyWork};
use crate::session::actor::{Network, SessionActor};
use crate::stats::telemetry::{ProcessTelemetry, Telemetry, add_all};

pub(in crate::session) fn add1(slot: &mut u64, n: u64) {
    *slot = slot.saturating_add(n);
}

/// Folds already-taken `OpenFilesDeltas` into the monotonic process counters.
#[inline(never)]
pub(in crate::session) fn fold_file_deltas(p: &mut ProcessTelemetry, d: OpenFilesDeltas) {
    add1(&mut p.open_files_hits, d.hits);
    add1(&mut p.open_files_misses, d.misses);
    add1(&mut p.open_files_evict_idle, d.evict_idle);
    add1(&mut p.open_files_evict_cap, d.evict_cap);
}

/// Folds an `OpenFiles` cache's counter deltas into the monotonic process counters and
/// returns how many files it currently holds open.
#[inline(never)]
pub(in crate::session) fn fold_files(p: &mut ProcessTelemetry, files: &mut OpenFiles) -> u64 {
    let d = files.take_deltas();
    fold_file_deltas(p, d);
    d.now
}

/// Folds monotonic DHT snapshot deltas; when `closing` or absent, resets baseline & node gauge.
#[inline(never)]
pub(in crate::session::actor) fn fold_dht_snapshot(
    tel: &mut Telemetry,
    seen: &mut DhtTelemetrySnapshot,
    snap: Option<DhtTelemetrySnapshot>,
    closing: bool,
) {
    let d = &mut tel.discovery;
    if let Some(s) = snap {
        let bump = |dst: &mut u64, cur: u64, prev: u64| add1(dst, cur.saturating_sub(prev));
        bump(&mut d.dht_queries_sent, s.queries_sent, seen.queries_sent);
        bump(&mut d.dht_queries_ok, s.queries_ok, seen.queries_ok);
        bump(
            &mut d.dht_queries_timeout,
            s.queries_timeout,
            seen.queries_timeout,
        );
        bump(
            &mut d.dht_rate_limit_drops,
            s.rate_limit_drops,
            seen.rate_limit_drops,
        );
        bump(&mut d.dht_peers_found, s.peers_found, seen.peers_found);
        d.dht_nodes_now = s.nodes_now;
        *seen = s;
    }
    if closing || snap.is_none() {
        d.dht_nodes_now = 0;
        *seen = DhtTelemetrySnapshot::default();
    }
}

/// Folds the live handle's latest snapshot; see `fold_dht_snapshot`.
#[inline(never)]
pub(in crate::session::actor) fn fold_dht(
    tel: &mut Telemetry,
    seen: &mut DhtTelemetrySnapshot,
    dht: Option<&DhtHandle>,
    closing: bool,
) {
    fold_dht_snapshot(tel, seen, dht.map(DhtHandle::telemetry_snapshot), closing);
}

/// Drains the per-network transport/discovery deltas; also used on the network being replaced.
#[inline(never)]
pub(in crate::session::actor) fn drain_net(tel: &mut Telemetry, n: &mut Network) {
    let u = n.utp.take_telemetry();
    let t = &mut tel.transport;
    add1(&mut t.utp_rto, u.rto);
    add1(&mut t.utp_rto_events, u.rto_events);
    add1(&mut t.utp_mtu_probe_failures, u.mtu_probe_failures);
    add1(&mut t.utp_fast_resend, u.fast_resend);
    add1(&mut t.utp_mtu_probes, u.mtu_probes);
    add1(&mut t.utp_sack, u.sack);
    add1(&mut t.utp_burst_cap_hits, u.burst_cap_hits);
    add1(&mut t.utp_rx_drops, u.rx_drops);
    add_all(&mut t.utp_rx_drops_by_reason, &u.rx_drops_by_reason);
    add1(&mut t.utp_malformed_closes, u.malformed_closes);
    t.utp_buffered_bytes_now = u.inflight_bytes_now;
    t.utp_buffered_bytes_peak = t.utp_buffered_bytes_peak.max(u.inflight_bytes_peak);
    tel.swarm.unchoked_peers_now = n.book.unchoked_count();
    add1(&mut tel.discovery.pex_peers, n.book.take_pex_peers());
    n.manager.drain_telemetry(tel);
    n.discovery.udp_tracker.drain_timeouts(tel);
    if let Some(pm) = n.discovery.portmap.as_mut() {
        pm.drain_telemetry(tel);
    }
}

impl SessionActor {
    #[inline(never)]
    fn sample_speed_peaks(&mut self) {
        let now_ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let bw = &self.inbox.state.bandwidth;
        let rate = |d| {
            bw.rates(BandwidthScope::Session, d, now_ms)
                .map_or(0, |r| r.piece_bytes_per_second)
        };
        let (down, up) = (rate(Direction::Download), rate(Direction::Upload));
        self.network.manager.telemetry_mut().note_speed(down, up);
    }

    /// Drains all synchronous subsystem deltas into `self.telemetry`.
    #[inline(never)]
    pub(in crate::session) fn drain_subsystems(&mut self) {
        self.sync_disk_stats();
        self.sample_speed_peaks();
        drain_net(&mut self.telemetry, &mut self.network);
        fold_dht(
            &mut self.telemetry,
            &mut self.tel_aux.dht_seen,
            self.network.discovery.dht.as_ref(),
            false,
        );
        let tel = &mut self.telemetry;
        self.network.strikes.drain_telemetry(tel);
        self.tel_aux.mse_counts.drain_telemetry(tel);
        self.network.discovery.announcer.drain_telemetry(tel);
        self.inbox.state.blocklist.drain_telemetry(tel);
        let webseed_errs = self.work.webseeds.take_error_deltas();
        let by_reason = &mut self.telemetry.discovery.webseed_errors_by_reason;
        add_all(by_reason, &webseed_errs);
        let (mut meta_bytes, mut buf_bytes, mut resume_bytes) = (0u64, 0u64, 0u64);
        for e in self.inbox.state.torrents.torrents.values() {
            let (m, b) = e.torrent.memory_gauges();
            meta_bytes = meta_bytes.saturating_add(m);
            buf_bytes = buf_bytes.saturating_add(b);
            resume_bytes = resume_bytes.saturating_add(e.resume_memory_bytes());
        }
        self.telemetry.process.mem_metainfo_bytes = meta_bytes;
        self.telemetry.process.mem_torrent_buffers_bytes = buf_bytes;
        self.telemetry.process.mem_torrent_resume_bytes = resume_bytes;
        self.telemetry.process.mem_block_pool_bytes = (self.inbox.state.blocks.used_bytes() as u64)
            .saturating_add(self.inbox.state.blocks.spare_bytes());
        self.telemetry.process.mem_peer_buffers_bytes = self.network.book.memory_bytes();
        self.telemetry.process.mem_peer_mgr_bytes = self.network.manager.memory_bytes();
        self.telemetry.process.mem_utp_bytes = self.network.utp.memory_bytes();
        self.telemetry.process.mem_work_queues_bytes = self.work_queues_memory_bytes();
        self.telemetry.process.mem_blocklist_bytes = self.inbox.state.blocklist.memory_bytes();
        let (enters, clears, skips) = self.inbox.state.tel.take_preserve();
        let uq_now = self.work.upload_queue.len() as u64;
        let peak = self.work.upload_queue_peak.max(uq_now);
        let sw = &mut self.telemetry.swarm;
        sw.upload_queue_depth_now = uq_now;
        sw.upload_queue_depth_peak = sw.upload_queue_depth_peak.max(peak);
        let t = self.tel();
        add1(&mut t.preserve_resume_enters, enters);
        add1(&mut t.preserve_resume_clears, clears);
        add1(&mut t.preserve_resume_skips, skips);
    }

    /// Copies pool counters, folds open-file deltas, and refreshes the combined occupancy.
    #[inline(never)]
    pub(in crate::session) fn sync_disk_stats(&mut self) {
        self.drain_upload_reads();
        if self.work.wire_disk_active == 0
            && self.inbox.state.cache.cached_blocks() == 0
            && let Some(last) = self.work.last_download_write
        {
            let idle = tokio::time::Instant::now().saturating_duration_since(last);
            self.inbox.state.blocks.trim_idle(idle);
        }
        let pool = self.work.disk.stats();
        let p = &mut self.telemetry.process;
        let mut open = fold_files(p, &mut self.inbox.state.open_files);
        for w in &mut self.work.upload_workers {
            open = open.saturating_add(fold_files(p, &mut w.files));
        }
        for w in &mut self.work.disk_workers {
            open = open.saturating_add(fold_files(p, w.files_mut()));
        }
        match &mut self.work.verifying {
            VerifySlot::Paused(_, _, w) => open = open.saturating_add(fold_files(p, &mut w.files)),
            VerifySlot::Running(_, _, count) => open = open.saturating_add(*count),
            VerifySlot::Idle => {}
        }
        open = open.saturating_add(self.tel_aux.inflight_open);
        p.open_files_now = open;
        p.open_files_peak = p.open_files_peak.max(open);
        let cache_deltas = self.inbox.state.cache.take_telemetry_deltas();
        let spare_bytes = self.inbox.state.blocks.spare_bytes();
        self.tel().reactor_busy_ms = self.tel_aux.reactor_busy_us / 1000;
        let t = self.tel();
        t.disk_queue_depth_now = pool.queue_now;
        t.disk_queue_depth_peak = pool.queue_peak;
        t.disk_pool_full_rejects = pool.full_rejects;
        t.disk_dropped_skips = pool.dropped_skips;
        t.disk_worker_failures = pool.worker_failures;
        t.block_cache_bytes_now = cache_deltas.bytes_now;
        t.block_cache_bytes_peak = t.block_cache_bytes_peak.max(cache_deltas.bytes_peak);
        add1(&mut t.block_cache_hits, cache_deltas.hits);
        add1(&mut t.block_cache_misses, cache_deltas.misses);
        add1(&mut t.block_cache_evictions, cache_deltas.evictions);
        t.block_pool_spare_bytes = spare_bytes;
        t.disk_jobs_by_kind = pool.jobs_by_kind;
        t.disk_wait_ms_by_kind = pool.wait_ms_by_kind;
        t.disk_run_ms_by_kind = pool.run_ms_by_kind;
        (t.disk_wait_ms_buckets, t.disk_run_ms_buckets) =
            (pool.wait_ms_buckets, pool.run_ms_buckets);
    }

    /// Records files held by a worker leaving for the blocking pool; returns the count to
    /// pass back to `note_checkin` when it returns (or is lost).
    #[inline(never)]
    pub(in crate::session) fn note_checkout(&mut self, files: &mut OpenFiles) -> u64 {
        let open = fold_files(&mut self.telemetry.process, files);
        self.tel_aux.inflight_open = self.tel_aux.inflight_open.saturating_add(open);
        open
    }

    /// Drains completed upload-worker batch counts into reactor and logical-read telemetry.
    fn drain_upload_reads(&mut self) {
        while let Ok((jobs, bytes)) = self.work.upload_read_rx.try_recv() {
            add1(&mut self.telemetry.reactor_disk.upload_read_jobs, jobs);
            add1(&mut self.telemetry.reactor_disk.upload_read_bytes, bytes);
            add1(&mut self.telemetry.process.logical_disk_read_bytes, bytes);
        }
    }

    /// Adds logically read bytes (offline verify, piece-check disk readback) to telemetry.
    pub(in crate::session) fn record_logical_disk_read(&mut self, bytes: u64) {
        add1(&mut self.telemetry.process.logical_disk_read_bytes, bytes);
    }

    /// Adds logically written download bytes to process-level logical disk write telemetry.
    pub(in crate::session) fn record_logical_disk_write(&mut self, bytes: u64) {
        add1(&mut self.telemetry.process.logical_disk_write_bytes, bytes);
    }

    /// Settles a checked-out worker: drops its in-flight occupancy and folds returned deltas.
    #[inline(never)]
    pub(in crate::session) fn note_checkin(&mut self, out: u64, back: Option<&mut OpenFiles>) {
        self.drain_upload_reads();
        self.tel_aux.inflight_open = self.tel_aux.inflight_open.saturating_sub(out);
        if let Some(files) = back {
            fold_files(&mut self.telemetry.process, files);
        }
    }

    /// Adds the bytes a verify slice actually hashed (also for cancelled or superseded slices).
    #[inline(never)]
    pub(in crate::session::actor) fn count_verify_bytes(&mut self, c: &VerifyCompletion) {
        if let Ok((.., n)) = &c.result {
            add1(&mut self.tel().verify_bytes_hashed, *n);
            add1(&mut self.telemetry.process.logical_disk_read_bytes, *n);
        }
    }

    /// Folds counters of a verify work item that is about to be dropped or reused.
    #[inline(never)]
    pub(in crate::session::actor) fn fold_verify_files(
        &mut self,
        work: Option<&mut Box<VerifyWork>>,
    ) -> u64 {
        let Some(w) = work else {
            return 0;
        };
        let open = fold_files(&mut self.telemetry.process, &mut w.files);
        let peak = self.other_open_files().saturating_add(open);
        let p = &mut self.telemetry.process;
        p.open_files_peak = p.open_files_peak.max(peak);
        open
    }

    /// Open files held by every cache except verify work.
    #[inline(never)]
    fn other_open_files(&self) -> u64 {
        let mut open = self.inbox.state.open_files.open_count();
        for w in &self.work.upload_workers {
            open = open.saturating_add(w.files.open_count());
        }
        for w in &self.work.disk_workers {
            open = open.saturating_add(w.open_count());
        }
        open.saturating_add(self.tel_aux.inflight_open)
    }

    /// Drops a paused verify slot after folding its open-file counters.
    #[inline(never)]
    pub(in crate::session) fn release_paused_verify(&mut self) {
        if let VerifySlot::Paused(_, _, w) = &mut self.work.verifying {
            fold_files(&mut self.telemetry.process, &mut w.files);
        }
        self.work.verifying = VerifySlot::Idle;
    }

    /// Estimates heap bytes across reactor work queues, cache map nodes, metadata downloads,
    /// layouts, and peer/tracker index maps (zero locks, zero allocations).
    #[inline(never)]
    fn work_queues_memory_bytes(&self) -> u64 {
        let w = &self.work;
        let n = &self.network;
        let upload_q = w
            .upload_queue
            .capacity()
            .saturating_mul(std::mem::size_of::<(
                crate::peer::PeerConnectionId,
                crate::torrent::TorrentId,
                crate::peer::BlockRequest,
            )>())
            .saturating_add(
                w.upload_queued
                    .len()
                    .saturating_mul(std::mem::size_of::<(crate::peer::PeerConnectionId, usize)>()),
            )
            .saturating_add(
                w.upload_inflight
                    .len()
                    .saturating_mul(std::mem::size_of::<(crate::peer::PeerConnectionId, usize)>()),
            );
        let http_q = w.http_queue.capacity().saturating_mul(std::mem::size_of::<
            crate::session::actor::actor_fetch::HttpWork,
        >());
        let pending_pieces: usize = w
            .pending_pieces
            .values()
            .map(|v| {
                std::mem::size_of::<(crate::torrent::TorrentId, Vec<u32>)>()
                    .saturating_add(v.capacity().saturating_mul(std::mem::size_of::<u32>()))
            })
            .sum();
        let layouts: usize = n
            .layouts
            .values()
            .map(|l| {
                std::mem::size_of::<(
                    crate::torrent::TorrentId,
                    crate::session::on_io::ReadyLayout,
                )>()
                .saturating_add(l.root_path.as_os_str().len())
                .saturating_add(
                    l.paths
                        .iter()
                        .map(|p| std::mem::size_of::<std::path::PathBuf>() + p.as_os_str().len())
                        .sum::<usize>(),
                )
                .saturating_add(l.stamps.capacity().saturating_mul(std::mem::size_of::<
                    Option<crate::torrent::state::FileStamp>,
                >()))
            })
            .sum();
        let metadata: u64 = n
            .metadata
            .values()
            .map(|(_, dl)| dl.memory_bytes())
            .fold(0u64, u64::saturating_add);
        let maps = n
            .peers_by_id
            .len()
            .saturating_mul(std::mem::size_of::<(
                crate::peer::PeerConnectionId,
                crate::torrent::TorrentId,
            )>())
            .saturating_add(n.utp_ids.len().saturating_mul(std::mem::size_of::<(
                crate::peer::PeerConnectionId,
                crate::peer::utp::UtpConnectionId,
            )>()))
            .saturating_add(n.tracker_jobs.len().saturating_mul(std::mem::size_of::<(
                u32,
                crate::session::actor::actor_discovery::TrackerJob,
            )>()))
            .saturating_add(n.chokers.len().saturating_mul(std::mem::size_of::<(
                crate::torrent::TorrentId,
                crate::peer::choke::ChokeScheduler,
            )>()));
        u64::try_from(
            upload_q
                .saturating_add(http_q)
                .saturating_add(pending_pieces)
                .saturating_add(layouts)
                .saturating_add(maps),
        )
        .unwrap_or(u64::MAX)
        .saturating_add(metadata)
        .saturating_add(self.inbox.state.cache.overhead_bytes())
    }
}
