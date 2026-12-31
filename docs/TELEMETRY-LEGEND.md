# Telemetry Schema v2 Legend

Static reference matching [`TELEMETRY_LEGEND_JSON`](../crates/tr-engine/src/stats/telemetry_legend.rs) (verified by `telemetry_schema_tests`).

## Process Memory & Context-Switch Semantics

- **Allocator**: Uses default `std::alloc::System` (glibc `malloc` on `debian:trixie-slim`, `MALLOC_ARENA_MAX=2` in `docker/daemon/Dockerfile`; no `#[global_allocator]` override). Because the workspace forbids `unsafe_code`, `mallinfo2()` is not called directly. OS-level rollup gauges from `/proc/self/smaps_rollup` are exposed in KiB (0 on non-Linux):
  - `process.smaps_pss_kib_now` (`Pss:`)
  - `process.smaps_pss_anon_kib_now` (`Pss_Anon:`)
  - `process.smaps_private_dirty_kib_now` (`Private_Dirty:`)
  - `process.smaps_shared_clean_kib_now` (`Shared_Clean:`)
- **Heap attribution gauges (`process.mem_*_bytes`)**: computed on snapshot drain with zero hot-path locks or allocations:
  - `mem_metainfo_bytes`: parsed torrent metainfo (piece hashes, strings, files, trackers, webseeds, file maps)
  - `mem_torrent_buffers_bytes`: live `completed_blocks`/`checked_pieces` bitfields and active relocation journals
  - `mem_torrent_resume_bytes`: per-torrent `ResumeData` (strings, `mtimes`, `dnd`, `file_priorities`, `filenames`, `labels`, peer lists, resume bitfields) and cached `file_stamps`
  - `mem_block_pool_bytes`: `BlockPool` used + spare bytes
  - `mem_peer_buffers_bytes`: active peer wire buffers, outbound queues, availability bitfields, and partial piece I/O
  - `mem_peer_mgr_bytes`: swarm candidate tables, connected peer maps, cooldowns, backoff, strikes, and DH pool
  - `mem_utp_bytes`: uTP mux tables (`connections`, `routes`, `dirty`, `events`), per-connection payload bytes, and `rx`/`tx` queue container overhead
  - `mem_work_queues_bytes`: reactor `upload_queue`/`upload_queued`/`upload_inflight`, `http_queue`, `pending_pieces`, `layouts`, `metadata` downloads, `cache` map-node overhead, and peer/tracker index maps
  - `mem_blocklist_bytes`: blocklist IP range vector capacity
- **Context switches**:
  - `process.ctxt_switches_voluntary` / `process.ctxt_switches_nonvoluntary`: process-wide cumulative counters via `getrusage(RUSAGE_SELF)` (`ru_nvcsw` / `ru_nivcsw`; falls back to `/proc/self/status` if `getrusage` fails). Strictly monotonic across all threads, including exited worker threads (e.g., idle `upload_workers` pruning).
  - `process.task_ctxt_switches_voluntary` / `process.task_ctxt_switches_nonvoluntary`: point-in-time sum over currently live threads in `/proc/self/task/*/status`. May decrease when worker threads exit.

## Enum Scalars

- `meta.cfg_encryption_mode`: `0=clear_preferred`, `1=encryption_preferred`, `2=encryption_required`
- `process.prev_exit_reason`: `0=unknown_or_ordinary`, `1=netns_rejoin`

## Histogram Bounds

- **`ms_6`** (`tick_lag_ms_buckets`, `disk_wait_ms_buckets`, `disk_run_ms_buckets`, `tracker_latency_ms_buckets`, `tracker_latency_ok_ms_buckets`, `tracker_latency_timeout_ms_buckets`, `rpc.latency_ms_buckets`):
  - `0`: `<= 1 ms`
  - `1`: `2..=5 ms`
  - `2`: `6..=25 ms`
  - `3`: `26..=100 ms`
  - `4`: `101..=500 ms`
  - `5`: `> 500 ms`
- **`tracker_latency_gt500_buckets[4]`**: `0: 501ms..=1s`, `1: 1001ms..=3s`, `2: 3001ms..=10s`, `3: >10s`
- **`transport.peer_session_duration_ms_buckets[6]`**: `0: <5s`, `1: 5s..30s`, `2: 30s..5m`, `3: 5m..30m`, `4: 30m..2h`, `5: >=2h`
- **`network_privacy.http_pool_idle_age_ms_buckets[6]`**: `0: <=1s`, `1: 1s..=5s`, `2: 5s..=15s`, `3: 15s..=30s`, `4: 30s..=60s`, `5: >60s`
- **`process.rss_kib_48h_{min,max}[48]`**: indexed by `(unix_s / 3600) % 48`

## Enum-Indexed Arrays

- `reactor_disk.disk_jobs_by_kind[8]`: `0=Read`, `1=Verify`, `2=DurableWrite`, `3=Io`, `4=Upload`, `5=Metadata`, `6=Layout`, `7=Sample`
- `reactor_disk.disk_{wait,run}_ms_by_kind[48]`: flattened `8 disk_jobs_by_kind` rows x `6 ms_6` columns
- `reactor_disk.io_faults_by_kind[4]`: `0=Read`, `1=Write`, `2=Verify`, `3=Layout`
- `reactor_disk.slow_handlers_by_kind[10]`: `0=Timer`, `1=Command`, `2=Completion`, `3=DiskWait`, `4=Peer`, `5=Udp`, `6=UtpCommand`, `7=Handshake`, `8=Tcp`, `9=Dht`
- `transport.peers_by_source[6]`: `0=Incoming`, `1=Lpd`, `2=Tracker`, `3=Dht`, `4=Pex|Ltep`, `5=Resume`
- `transport.peer_disconnects_by_reason[8]`: `0=IdleTimeout`, `1=RemoteEof`, `2=IoError`, `3=ProtocolError`, `4=ChokeOrLimit`, `5=Banned`, `6=Duplicate`, `7=StopOrShutdown`
- `transport.{mse,plain}_failed_by_reason[4]`: `0=Eof`, `1=Timeout`, `2=Protocol`, `3=IoOther`
- `transport.utp_rx_drops_by_reason[3]`: `0=Window`, `1=Reorder`, `2=Space`
- `transport.peer_redials_by_reason[4]`: `0=Fresh`, `1=ShortSessionBackoff`, `2=DialRetry`, `3=RedundantSeedRetry`
- `transport.pre_admission_rejects_by_reason[5]`: `0=DuplicateIp`, `1=PendingDialRace`, `2=LimitRefusal`, `3=BannedOrBlocked`, `4=UnavailableTorrent`
- `swarm.strikes_by_reason[3]`: `0=Wire`, `1=Metadata`, `2=PieceHash`
- `swarm.{corrupt_bytes,piece_hash_fail}_by_source[3]`: `0=Peer`, `1=Webseed`, `2=MixedOrUnattributed`
- `discovery.dht_queries_by_kind[4]`: `0=Bootstrap`, `1=Maintenance`, `2=Lookup`, `3=Announce`
- `discovery.tracker_{outcomes,udp_outcomes}_by_reason[12]`: `0=Ok`, `1=Dns`, `2=Tcp`, `3=Tls`, `4=Timeout`, `5=Http4xx`, `6=Http5xx`, `7=Reject`, `8=Malformed`, `9=Privacy`, `10=Local`, `11=UdpSend`
- `discovery.tracker_udp_timeouts_by_phase[3]`: `0=Connect`, `1=Announce`, `2=Scrape`
- `discovery.webseed_errors_by_reason[5]`: `0=HttpStatus`, `1=Timeout`, `2=RangeMismatch`, `3=Hash`, `4=Other`
- `network_privacy.ssrf_blocks_by_reason[8]`: `0=LocalRpc`, `1=RestrictedProxyHost`, `2=RedirectLimit`, `3=HttpsDowngrade`, `4=Nat64Local`, `5=PrivateAddress`, `6=NonRoutable`, `7=Reserved`
- `rpc.by_method[24]`: order of `tr_codec::rpc_types::METHODS` (`0=free_space` .. `23=torrent_rename_path`)
- `rpc.http_status[10]`: `0=200`, `1=204`, `2=301`, `3=401`, `4=403`, `5=404`, `6=405`, `7=409`, `8=421`, `9=other`
