# Timing, Freeze, Clock & Extreme-Load Regression Checklist

Companion to [BASIC-WORKFLOWS.md](BASIC-WORKFLOWS.md). Permanently records the 13 timing/concurrency domains and
invariants that must hold across CPU/HDD freezes, clock steps, slow storage, and extreme load.

---

## 1. Core Reactor & Freeze Invariants (`T1`)
- **T1.01–T1.07 (CPU freeze `30s`/`10m`/`6h`, cgroup starvation):** `timers::due` resets to `now + interval` (no
  catch-up burst or `sleep_until(past)` spin); timer branch cannot be starved by `biased;` channel floods.
- **T1.02–T1.05 (HDD D-state / hung NFS):** Zero blocking filesystem syscalls (`settings::save`, `open_root`,
  per-file `rename_within`) on the single-threaded reactor or outside shutdown `timeout_at(deadline)`.
- **T1.04 (local `BlockPool` backpressure):** `PoolBackpressure` throttles requests gracefully and **never** calls
  `strike_peer` or bans healthy peers.
- **T1.06 / T1.12 (`WORK_CAPACITY` saturation & late completions):** Hung jobs never leak permits/jobs or reset
  completed magnet metadata to 0; `torrent-stop` and bounded `SIGTERM` remain live; late completions for removed or
  re-added torrents are ignored by generation/epoch.

## 2. Peers, Choking, Strikes & Dialing (`T2`)
- **T2.01–T2.02 (glare & churn):** Simultaneous inbound/outbound dedupes cleanly; disconnect releases slots, FDs,
  requests, upload credit, and `utp_ids`.
- **T2.03–T2.04 (choke & strikes):** Per-torrent choke slots (default 14); `peer_strikes` map is size-bounded with
  periodic pruning (never unbounded `O(N)` per-second scan).
- **T2.05–T2.06 (dial & inbound slowloris):** Both TCP and uTP outbound dials respect pending caps; inbound `per_ip`
  and global caps reject **before** cloning `handshake_context` (`O(torrents)`).
- **T2.07–T2.11 (backpressure, PEX, keepalive, DND):** `Outbound::stalled` honors `STALL_DROP_MS = 30s` (no instant
  drop on first `WouldBlock`); `sync_dnd` runs only on `dnd_epoch` change and cancels unwanted requests without
  re-arming the 25s timeout on wanted requests; `AvailabilityChanged` refreshes peer `Interested` state after
  initial `Bitfield`/`HaveAll`; unproductive established peers can be evicted at capacity.

## 3. Downloading, Cache, Pool & Flush (`T3`)
- **T3.01–T3.03 (duplicate, endgame, hash fail):** Late/duplicate blocks ignored without double-counting; failed
  pieces clear blocks and remain re-downloadable.
- **T3.04–T3.06 / T3.08 (flush & tail stall):** `disk_flush` (`50ms`) always re-arms whenever `pending_pieces` is
  non-empty — including when `wire_disk_active >= 1` or `reserve()` fails — preventing tail-of-download stalls;
  setup errors (`EMFILE`) never silently drop `pending_pieces`.
- **T3.07 / T3.09–T3.12 (webseed, `ENOSPC`, huge piece):** Webseed cancels use monotonic `now_utp()` (never
  wall-clock); `ENOSPC`/`EIO` stops the torrent and clears unflushed `completed_blocks` without retry spin; pieces
  larger than `cache-size-mb` (e.g., `64 MiB` on `16 MiB` cache) spill and stream-hash in `256 KiB` chunks.

## 4. Uploading, Outbound & Bandwidth (`T4`)
- **T4.01–T4.04 (cancel, credit, choke, caps):** `Cancel` / choke cleanly drops pending/in-flight reads without
  leaking `UploadCredit`; `BandwidthTree::allocate` grants are enforced across all `N` peers (no `N * limit` bypass).
- **T4.05–T4.06 (layout reuse & `ENOENT`):** `pump_uploads` reuses cached `ReadyLayout` + pooled `OpenFiles` (never
  per-16 KiB-block `N * find_file` probes); transient read `ENOENT` during relocation does not halt the torrent.
- **T4.07–T4.10 (stall grace, stop, read-after-write):** `STALL_DROP_MS` grace applies on mailbox backpressure;
  `can_serve` requires `checked_pieces` (committed after disk write), preventing read-after-write zeroes.

## 5. Completing (`T5`)
- **T5.01–T5.04 (ordering & partial move):** Verified pieces commit **before** recording any `CompleteMove` fault;
  same-fs `relocate_files` rolls back on mid-batch error; `.part` strips cleanly before moving out of `incomplete_dir`.
- **T5.05–T5.10 (hooks, actions, verify/DND completion):** `recheck_after_commit` executes `MoveTo` and `SaveResume`;
  completion via `finish_verify` or `files_unwanted` triggers move, `AnnounceCompleted`, and `script-torrent-done`
  (once, guarded by `done_date`).

## 6. Starting & Queueing (`T6`)
- **T6.01–T6.02 (churn & post-verify start):** Rapid `Start/Stop/Verify` guarded by `verify_generation` and
  `start_when_stable`; `finish_verify -> Running` queues `AnnounceEvent::Started`.
- **T6.04–T6.10 (queue, deleted files, boot):** Queue stall checks use monotonic `idle_seconds_mono`; live-start
  layout checks compare `FileStamp` (`tamper.rs`) and `cursor.rs` checks `m.nlink() > 0` so tampered, replaced, or
  unlinked files trigger tamper rehash rather than seeding zeroes; corrupt `.resume` falls back to cold verify.

## 7. Adding New Torrents & Magnets (`T7`)
- **T7.01–T7.03 (dedup & non-blocking persist):** Concurrent same-hash adds deduped by `pending_adds`; hung
  `torrent_add` persist must **not** stall unrelated HTTP trackers, webseeds, URL fetches, or proxied dials.
- **T7.04–T7.08 (magnets & rollback):** Completed magnet metadata survives `WORK_CAPACITY` saturation via retry;
  permanent parse failures (>2M nodes) cap retries and stop cleanly; failed `commit_add` rolls back registration.

## 8. uTP, UDP Mux, MSE & Port Rebind (`T8`)
- **T8.01–T8.04 (uTP freeze, wrap, FIN/RST, 48-uTP):** `u16` seq and 32-bit us timestamp wraparound (`71.6 min`)
  safe; RTO backs off once per epoch; global `12 MiB` budget applies backpressure instead of disconnecting healthy
  peers after `Ok(len)`.
- **T8.05–T8.09 (UDP mux survival, SYN flood, rebind):** Transient UDP `recv_from` errors never kill the UDP mux
  task; uTP `SynReceived` defers `Connected` until handshake completes (spoofed SYNs cannot exhaust 32 inbound slots);
  `rebind_network` fails/cleans old `tracker_jobs` and `ip_cache` pending state so tiers never wedge.

## 9. Discovery — Trackers, DHT, LPD, Webseeds, DNS (`T9`)
- **T9.01–T9.04 (UDP/HTTP trackers & failover):** Stale UDP `connection_id` reconnects cleanly; `manual_announce`
  honors `min_interval` while in flight; local queue saturation defers without penalizing healthy trackers.
- **T9.05–T9.10 (DHT, LPD, webseed, IP cache):** DHT recovers after `1h` freeze; webseed `429`/`503` backs off;
  `finish_ip` clears pending state on port mismatch; `tracker_list` edit preserves safety on stale replies.

## 10. Verify, Move, Rename & Remove (`T10`)
- **T10.01–T10.06 (races):** `start_verify` drains dirty `BlockCache` first; `MoveJob` cross-fs source-unlink error
  warns without reverting `download_dir`; `rename` fails on collision; `remove` blocks while wire/move jobs run.
- **T10.08–T10.10 (off-reactor & `move=false`):** `refresh_verified_paths` runs off the reactor; `set_location`
  with `move: false` schedules verify; verify chunks (`VERIFY_CHUNK_SIZE`) yield cooperatively between jobs.

## 11. RPC Server, Watchdir, `SIGHUP` & Shutdown (`T11`)
- **T11.01–T11.06 (RPC & shutdown):** Absolute RPC response deadline blocks slow-drain slot pinning; transient
  `accept()` errors retry; `shutdown` runs `open_root` within deadline and clears unflushed/unsettled blocks from
  `.resume` before saving; full `DiskPool` never silently skips `save_session`.
- **T11.07–T11.10 (watchdir & load):** Watchdir checks identity before unlink/rename; large RPC JSON parses off
  reactor; `shutdown_stop_all` continues saving remaining torrents after a single failure.

## 12. Clocks, NTP Jumps & Limits (`T12`)
- **T12.01–T12.03 (`-1h` / `+10y` NTP & clock domains):** All rate-limiters, idle timers, peer keepalives, and
  webseed cancels use monotonic time (never mix `now_millis()` with `now_utp()` or write uptime seconds into
  `mark_changed`/`mark_edited`).
- **T12.04–T12.10 (alt-speed, buckets, backoff):** `alt_speeds.check_scheduler` ticks on a live timer; token buckets
  assign (never overflow) after freezes; backoffs use bounded tables / `checked_add`.

## 13. Combined Extreme-Load Scenarios (`T13`)
- **T13.01–T13.12:** Verify combined stress across: `10k` torrents + `10s` freeze + `1s` `torrent-get`; `100k`-file
  `100 MiB/s` upload + `CompleteMove`; `950/1000` troll peers + `30s` HDD freeze; `cache=16 MiB` + `64 MiB` piece +
  slow disk; `500` watchdir adds + `ENOSPC` + `SIGTERM`; NTP `-1h`/`+10y` + `VpnStrict` flap + `SIGHUP` rebind.

## 14. Release Gate Wiring
- All `timing_*` suites in `crates/tr-engine/tests/` and `crates/transmission-daemon/tests/` are auto-discovered by
  full `cargo xtask tier t2` via `--tests` (see [BASIC-WORKFLOWS.md](BASIC-WORKFLOWS.md) §5).
