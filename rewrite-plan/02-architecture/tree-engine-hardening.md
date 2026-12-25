# 02c. `crates/tr-engine` H3 Hardening Integration Tests (`58` `.rs`, `7,034`L)

Sibling manifest to [tree-engine.md](tree-engine.md) covering Wave H3 regression suites under
`crates/tr-engine/tests/`.

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `tests/hardening_scale.rs` | Integ: 10k/10 TiB/100k-file scale root (H3) | W5 | 22 |
| `tests/hardening_scale/announcer.rs` | Integ: 10k Announcer tick & removal (H3) | W5 | 81 |
| `tests/hardening_scale/common.rs` | Integ: 10 TiB torrent geometry fixtures (H3) | W5 | 55 |
| `tests/hardening_scale/open_files.rs` | Integ: 100k-file <=32 FD & LayoutCache (H3) | W5 | 125 |
| `tests/hardening_scale/queue.rs` | Integ: 10k TorrentQueue mutations (H3) | W5 | 118 |
| `tests/hardening_scale/resume.rs` | Integ: 10 TiB .resume roundtrip (H3) | W5 | 89 |
| `tests/hardening_scale/tib_refill.rs` | Integ: 10 TiB SessionActor::refill_peer (H3) | W5 | 203 |
| `tests/hardening_scale/tib_view.rs` | Integ: 10 TiB torrent_get_page O(1) views (H3) | W5 | 195 |
| `tests/hardening_scale/tib_wishlist.rs` | Integ: 10 TiB Wishlist planning (H3) | W5 | 119 |
| `tests/hardening_adversarial.rs` | Integ: adversarial hardening suite root (H3) | W5 | 28 |
| `tests/hardening_adversarial/addr_policy.rs` | Integ: VpnStrict V6Only & SSRF/blocklist (H3) | W5 | 158 |
| `tests/hardening_adversarial/engine_rst.rs` | Integ: TCP RST keeps Engine alive (H3) | W5 | 172 |
| `tests/hardening_adversarial/handshakes.rs` | Integ: PendingHandshakes 32/32 & <=4/IP (H3) | W5 | 73 |
| `tests/hardening_adversarial/magnet.rs` | Integ: lazy 16K magnet & mismatch reset (H3) | W5 | 133 |
| `tests/hardening_adversarial/peer_uploads.rs` | Integ: Request+Cancel & Choke upload clear (H3) | W5 | 231 |
| `tests/hardening_adversarial/strikes.rs` | Integ: 950/1000 troll StrikeMap ban/evict (H3) | W5 | 145 |
| `tests/hardening_adversarial/upload_credit.rs` | Integ: 12 slow peers vs control frames (H3) | W5 | 103 |
| `tests/hardening_adversarial/utp_isolation.rs` | Integ: 48 unauth uTP <=64K isolation (H3) | W5 | 74 |
| `tests/hardening_adversarial/utp_pair.rs` | Integ: simulated uTP loopback test pair (H3) | W5 | 119 |
| `tests/hardening_adversarial/utp_throughput.rs` | Integ: uTP >>1 MiB/s, Reset cap, Linger (H3) | W5 | 112 |
| `tests/hardening_chaos.rs` | Integ: chaos hardening suite root (H3) | W5 | 23 |
| `tests/hardening_chaos/boot.rs` | Integ: corrupt resume, RolledForward, unmounted (H3) | W5 | 157 |
| `tests/hardening_chaos/cache.rs` | Integ: 16 MiB cache wire_pool_ceiling (H3) | W5 | 132 |
| `tests/hardening_chaos/clock.rs` | Integ: NTP -1h/+10y limiter/announcer/queue (H3) | W5 | 192 |
| `tests/hardening_chaos/common.rs` | Integ: chaos test harness fixtures (H3) | W5 | 139 |
| `tests/hardening_chaos/dnd.rs` | Integ: DND .part/completeness/seed limits (H3) | W5 | 208 |
| `tests/hardening_chaos/dnd_peer.rs` | Integ: DND cancels reqs & drops Interested (H3) | W5 | 173 |
| `tests/hardening_chaos/enospc.rs` | Integ: ENOSPC stops torrent & truthful resume (H3) | W5 | 202 |
| `tests/timing_transfer_a.rs` | Integ: W3 transfer lifecycle suite A root | W5 | 14 |
| `tests/timing_transfer_a/announce.rs` | Integ: W3 verify -> Started & periodic announces | W5 | 73 |
| `tests/timing_transfer_a/common.rs` | Integ: W3 transfer test fixtures | W5 | 174 |
| `tests/timing_transfer_a/reloc.rs` | Integ: W3 same-fs relocate failure rollback | W5 | 58 |
| `tests/timing_transfer_a/webseed.rs` | Integ: W3 tail flush, setup retry & complete move | W5 | 139 |
| `tests/timing_transfer_b.rs` | Integ: W3 transfer lifecycle suite B root | W5 | 11 |
| `tests/timing_transfer_b/complete.rs` | Integ: W3 unwanted move & set_location reverify | W5 | 111 |
| `tests/timing_transfer_b/seed.rs` | Integ: W3 upload layout cache & move ENOENT | W5 | 88 |
| `tests/timing_peers_bw.rs` | Integ: W3 bandwidth caps, alt-speed, DND, backpressure | W5 | 186 |
| `tests/timing_net_utp.rs` | Integ: W3 UDP mux survival, uTP SYN/budget, rebind | W5 | 184 |
| `tests/timing_chaos_clocks.rs` | Integ: W3 chaos/clocks regression suite root | W5 | 17 |
| `tests/timing_chaos_clocks/clocks.rs` | Integ: W3 NTP -1h/+10y & IpCache checks | W5 | 83 |
| `tests/timing_chaos_clocks/common.rs` | Integ: W3 chaos/clocks test fixtures | W5 | 186 |
| `tests/timing_chaos_clocks/flush.rs` | Integ: W3 failed shutdown flush restart verify | W5 | 76 |
| `tests/timing_chaos_clocks/stall.rs` | Integ: W3 hung adds & metadata WORK_CAPACITY | W5 | 120 |
| `tests/basic_views_selection.rs` | Integ: live wire rates, lazy views & piece selection | W5 | 298 |
| `tests/basic_persist_boot.rs` | Integ: periodic save, restart bandwidth & mtime verify | W5 | 248 |
| `tests/basic_net_cmds.rs` | Integ: SOCKS5h/webseed caps, choke, rename/remove/set | W5 | 299 |
| `tests/cross_seed_verify.rs` | Integ: cross-seed paused verify, hardlink & strict paths | W5 | 261 |
| `tests/cross_seed_verify/magnet.rs` | Integ: magnet over pre-existing files verify & seed | W5 | 105 |
| `tests/parity_swarm_queue.rs` | Integ: parity swarm/queue regression suite root | W5 | 117 |
| `tests/parity_swarm_queue/candidate_reset.rs` | Integ: stop->start candidate cooldown & fail reset | W5 | 37 |
| `tests/parity_swarm_queue/persist_tmp.rs` | Integ: failed save_state cleans *.tmp files | W5 | 84 |
| `tests/parity_swarm_queue/poison_peers.rs` | Integ: poisoner block rejection & peer strike/ban | W5 | 131 |
| `tests/parity_swarm_queue/queue_dup.rs` | Integ: 1,000x dup magnet & tracker_add in 5 stages | W5 | 155 |
| `tests/parity_swarm_queue/queue_misc.rs` | Integ: X-07 left/numwant=0, X-08 shrink, X-16 empty dir | W5 | 148 |
| `tests/parity_swarm_queue/seed_hook.rs` | Integ: seed limit stop invokes DoneSeeding hook once | W5 | 51 |
| `tests/parity_swarm_queue/seed_restart.rs` | Integ: seed-limit stop persists paused, manual restart runs | W5 | 124 |
| `tests/parity_swarm_queue/webseed_partial.rs` | Integ: webseeds_sending_to_us & PartialSeed skip fetch | W5 | 190 |
| `tests/persona_remove_failure.rs` | Integ: failed torrent-remove re-announces Started | W5 | 164 |
| `tests/persona_move_cleanup.rs` | Integ: failed move keeps destination files & sources | W5 | 63 |
| `tests/persona_peer_limit.rs` | Integ: per-torrent peer limit enforced on live swarm | W5 | 134 |
| `tests/persona_seed_limits.rs` | Integ: ratio stop survives restart, manual start sticks | W5 | 144 |
| **Subtotal (`61` files)** | **H3 `tr-engine` hardening integration suites** | **W5** | **7,879** |

## 2. Basic-Workflows Hardening Splits (`11` `.rs`, `1001`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/discovery/announcer/stats.rs` | Read-only tracker stats/error getters | W3 | 105 |
| `src/session/actor_dial_select.rs` | Tiered sequential/rarest-first piece selection | W5 | 89 |
| `src/session/actor_metadata_fail.rs` | Bounded metadata parse failure retry cap | W5 | 38 |
| `src/session/actor_restore.rs` | Restored torrent activation & bandwidth re-attach | W5 | 34 |
| `src/session/actor_stop_announce.rs` | Pre-remove `Stopped` announce dispatch | W5 | 54 |
| `src/session/actor_view_metrics.rs` | Lazy `TorrentMetrics` field population | W5 | 134 |
| `src/session/actor_view_scratch.rs` | Scratch buffers for borrowed `TorrentMetrics` slices | W5 | 203 |
| `src/session/cmd_torrent_add_split.rs` | D-23 non-v1 metainfo to magnet split | W5 | 27 |
| `src/session/init_resume.rs` | Resume decode shape validation & stale-file check | W5 | 176 |
| `src/session/init_stat.rs` | Confined regular-file stat probe for boot check | W5 | 101 |
| `src/session/listeners_mask.rs` | Snapshot in-flight/unverified block masking | W5 | 47 |

## 3. Step C Combined Sweep & Optimization Splits (`28` `.rs`, `4,355`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/bandwidth/limiter/band.rs` | Per-scope `Band` refill/consume/webseed state | W2 | 101 |
| `src/bandwidth/limiter/webseed.rs` | Peerless webseed bandwidth reservation & shuffle | W2 | 279 |
| `src/bandwidth/limiter/webseed_tests.rs` | Unit: webseed bandwidth reservation accounting | W2 | 129 |
| `src/discovery/tracker_udp/fallback.rs` | Dual-stack AAAA/A UDP tracker fallback | W3 | 86 |
| `src/net/udp_relay.rs` | Shared UDP relay & drop helpers | W3 | 56 |
| `src/peer/utp/conn_receive.rs` | uTP RX state/SACK handling (`conn` split) | W4 | 144 |
| `src/peer/webseed_accounted.rs` | Bandwidth-accounted webseed range stream | W4 | 69 |
| `src/peer/webseed_range.rs` | Multi-file webseed byte range planner | W4 | 16 |
| `src/peer/wire/outbound_flush.rs` | Peer outbound frame flush helper | W4 | 50 |
| `src/torrent/state/resume.rs` | Resume/state field persistence helpers | W2 | 62 |
| `src/session/actor_dial_refill_tests.rs` | Unit: BDP refill & endgame block planning | W5 | 77 |
| `src/session/actor_stop_move_tests.rs` | Unit: stop/relocation & move fault recovery | W5 | 243 |
| `src/session/actor_verify_refresh.rs` | Off-reactor verified path & FileStamp refresh | W5 | 264 |
| `src/session/actor_wire_rechoke.rs` | Per-torrent upload rechoke scheduler | W5 | 118 |
| `src/session/mediators_webseed_types.rs` | Shared webseed task & range batch types | W5 | 32 |
| `src/session/on_peer_tick_tests.rs` | Unit: peer tick idle, seed-to-seed & DND sync | W5 | 124 |
| `src/session/on_peer_wire_pex.rs` | Bounded PEX peer broadcast helper | W5 | 77 |
| `src/session/on_peer_wire_tests.rs` | Unit: peer wire piece/request/reject checks | W5 | 215 |
| `src/session/settings_tests.rs` | Unit: live settings validation & normalization | W5 | 259 |
| `src/session/timers_webseed_reservation.rs` | Webseed reservation timer & finish accounting | W5 | 140 |
| `tests/hardening_adversarial/live_actor_p1_57.rs` | Integ: live actor stall/slow/fast peer guards | W5 | 252 |
| `tests/hardening_scale/tib_selection.rs` | Integ: 10 TiB piece selection scaling | W5 | 187 |
| `tests/opt_benchmarks.rs` | Integ: Step C hotpath optimization benchmark root | W5 | 73 |
| `tests/opt_benchmarks/{codec_view,session_disk,wire_net}.rs` | Integ: view/disk/wire hotpath benchmarks | W5 | 689 |
| `tests/sweep_p0_p1.rs` | Integ: Step C P0/P1 sweep regression cases | W5 | 294 |
| `tests/tamper_rehash.rs` | Integ: live-start FileStamp tamper rehash root | W5 | 270 |
| `tests/tamper_rehash/cases.rs` | Integ: live-start tamper/replace rehash cases | W5 | 243 |

## 4. Post-Sweep Hardening Unit Tests (`2` `.rs`, `163`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/peer/io_tests.rs` | Unit: framed `PeerIo` `read_allowance` saturation & EOF | W4 | 103 |
| `src/session/cmd_torrent_wire_job_tests.rs` | Unit: `CompleteMove` `.part` & `DiskWorker` hash clear | W5 | 60 |

## 5. Adversarial Memleak Hardening Integration Tests (`3` `.rs`, `884`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `tests/hardening_chaos/memleak_session.rs` | Integ: AGY-01/02A/03/08/NOTE-1 session leak guards | W5 | 297 |
| `tests/hardening_adversarial/memleak_magnet.rs` | Integ: PEER-BONUS-P1 magnet lockup/stall guards | W5 | 291 |
| `tests/hardening_scale/memleak_disk_groups.rs` | Integ: AGY-04/09/NOTE-3 disk/tracker/group caps | W5 | 296 |

## 6. Final 16-Category Hardening Splits (`22` `.rs`, `5,730`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/log_tests.rs` | Unit: hourly log budget reset & `set_max_level` | W2 | 120 |
| `src/disk/confined_sync.rs` | Confined dir sync fsync/ENOSYS tolerance helper | W2 | 70 |
| `src/disk/lock_recover.rs` | State file backup recovery & atomic write helper | W2 | 294 |
| `src/disk/relocate_same_fs.rs` | Same-FS O(1) FD relocate & rollback helper | W2 | 281 |
| `src/disk/disk_relocate_rollback_tests.rs` | Unit: same-FS rollback, journal cap & leaf clamp | W2 | 297 |
| `src/net/net_privacy_tests.rs` | Unit: IPv4-mapped canonicalization, SSRF & TLS CA | W3 | 264 |
| `src/discovery/announcer_tier_err.rs` | Tracker error classification & backoff helpers | W3 | 249 |
| `src/discovery/dht_bootstrap_tests.rs` | Unit: DHT 60s bootstrap re-seed & dual-stack ready | W3 | 299 |
| `src/peer/utp/utp_mux_reserve_tests.rs` | Unit: uTP OOO caps, 0B/post-close drop & WouldBlock | W4 | 286 |
| `src/session/actor_dial_prime.rs` | Outbound peer priming & LTEP version handshake | W5 | 269 |
| `src/session/actor_fetch_tls.rs` | Lazy webseed TLS init & backoff helper | W5 | 300 |
| `src/session/actor_layout_tests.rs` | Unit: missing download-dir, layout & verify faults | W5 | 286 |
| `src/session/actor_rebind_bind.rs` | Async listener drain, same-port rebind & rollback | W5 | 279 |
| `src/session/actor_reload_pin.rs` | Boot security pin & deferred reload/remove queues | W6 | 293 |
| `src/session/actor_upload_done.rs` | Upload queue caps & NotFound FextReject dispatch | W5 | 300 |
| `src/session/actor_verify_start.rs` | Unified `fail_torrent_io` & verify start helper | W5 | 206 |
| `src/session/actor_view_runtime_tests.rs` | Unit: runtime view, PartialSeed & tracker errors | W5 | 300 |
| `src/session/cmd_torrent_location.rs` | `set-location` drain, remove & rename guards | W5 | 295 |
| `src/session/cmd_torrent_set_validate.rs` | `torrent-set` pre-validation & Relocating skip | W5 | 289 |
| `src/session/init_layout_root.rs` | Boot layout root creation & read-only probe helper | W5 | 243 |
| `src/session/listeners_bind.rs` | Listener bind & unsupported-family tolerance | W5 | 244 |
| `tests/basic_net_cmds_extra.rs` | Integ: extra net commands split (`basic_net_cmds`) | W5 | 266 |

## 7. Telemetry Waves 0-3 Splits (`15` `.rs`, `2,907`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/stats/telemetry.rs` | Telemetry structs, schema v1 & array indices (BASIC-WORKFLOWS §1.8) | W2 | 218 |
| `src/stats/proc.rs` | Process RSS/FD/thread/CPU/IO sampler (Linux `/proc`) | W2 | 236 |
| `src/stats/json.rs` | Hand-rolled integer-only telemetry JSON writer (single `String` buffer) | W2 | 200 |
| `src/spawner/pool.rs` | Spawner pool occupancy counters | W2 | 245 |
| `src/discovery/announcer/telemetry.rs` | Tracker announce ok/err counters | W3 | 79 |
| `src/discovery/blocklist_telemetry.rs` | Blocklist rule/hit/reload counters | W3 | 122 |
| `src/discovery/dht_telemetry.rs` | DHT query/node counters & exit wait | W3 | 253 |
| `src/discovery/telemetry.rs` | Discovery section aggregation (PEX/LPD/webseed/portmap) | W3 | 240 |
| `src/net/telemetry.rs` | Network privacy & bind/proxy counters | W3 | 223 |
| `src/peer/mgr/telemetry.rs` | Peer mgr peers/strikes/bans, piece hash ok/fail & corrupt bytes | W4 | 247 |
| `src/peer/utp/utp_telemetry_tests.rs` | Unit: uTP RTO/SACK/MTU/inflight counters | W4 | 164 |
| `src/peer/wire/piece_counts.rs` | Stack-returned block/dup-block byte deltas (`PieceCounts`, 0B per-conn) | W4 | 54 |
| `src/peer/wire/piece_storage.rs` | Piece block storage (no telemetry counters) | W4 | 55 |
| `src/session/actor_telemetry.rs` | Session actor telemetry snapshot assembly | W5 | 297 |
| `src/session/actor_telemetry_tests.rs` | Unit: actor telemetry snapshot & zero-PII | W5 | 274 |

## 8. Telemetry Peer-Review Fix Splits (`24` `.rs`, `3,086`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/disk/open_files/stats.rs` | Monotonic `OpenFilesDeltas` take/fold counters | W2 | 61 |
| `src/net/http_client_wire.rs` | HTTP/proxy connect wire helpers & counted DNS | W3 | 74 |
| `src/net/http_client_counters_tests.rs` | Unit: proxy connect, pool reuse & HTTP DNS counters | W3 | 206 |
| `src/discovery/dht_handle.rs` | `DhtHandle` command methods split from `dht.rs` | W3 | 55 |
| `src/discovery/portmap_upnp.rs` | `UpnpLease` per-transport mapping split | W3 | 62 |
| `src/discovery/portmap_outcome_tests.rs` | Unit: UPnP partial failure & NAT-PMP/PCP outcomes | W3 | 87 |
| `src/peer/utp/send_queue.rs` | uTP `SendQueue`/`SentPacket` split (O(1) telemetry) | W4 | 140 |
| `src/session/actor_discovery_job.rs` | `TrackerJob` dispatch timestamp & kind split | W5 | 54 |
| `src/session/actor_fetch_job.rs` | `FetchJob` HTTP/webseed execution split | W5 | 111 |
| `src/session/actor_fetch_tests.rs` | Unit: SSRF single-count & non-SSRF rejection | W5 | 164 |
| `src/session/actor_peer_pre.rs` | Pre-handshake dial failure marker & TCP dial outcome helpers | W5 | 162 |
| `src/session/actor_peer_retry_tests.rs` | Unit: transport fallback & pre-handshake MSE tests | W5 | 145 |
| `src/session/actor_publish.rs` | `SessionActor` view-touch & event publish split | W5 | 31 |
| `src/session/actor_rebind_bind_tests.rs` | Unit: rebind retry, stale portmap & DHT exit fold | W5 | 193 |
| `src/session/actor_restore_tests.rs` | Unit: restored torrent & done-hook tests split | W5 | 188 |
| `src/session/actor_telemetry_counter_tests.rs` | Unit: faults, open-files, proc, throttle & hooks | W5 | 292 |
| `src/session/actor_telemetry_sync.rs` | Subsystem drains, open-file/cache/DHT/transport/swarm fold | W5 | 290 |
| `src/session/actor_upload_batch.rs` | Upload batch worker checkout/return helper split | W5 | 140 |
| `src/session/actor_upload_drain.rs` | Upload queue drain & block-cache hits served on the reactor | W5 | 127 |
| `src/session/actor_upload_drain_rig.rs` | Test rig: seeding actor with an in-memory uTP peer | W5 | 239 |
| `src/session/actor_upload_drain_tests.rs` | Unit: upload cache hit, miss, crossing & telemetry | W5 | 111 |
| `src/session/actor_verify_start_tests.rs` | Unit: verify generation lifecycle & hashed bytes | W5 | 231 |
| `src/session/actor_view_tracker_kind.rs` | `TrackerErrorKind` classification split | W5 | 60 |
| `src/session/actor_work_verify.rs` | `VerifySlot`/`VerifyWork`/`VerifyCompletion` split | W5 | 51 |
| `src/session/init_aux.rs` | `StartupTelemetry` preserve-resume counters & bandwidth saves | W5 | 101 |
| `src/session/mediators_blocklist_tests.rs` | Unit: UDP/DHT/LPD/PEX/manager blocklist hit counts | W5 | 113 |
| `src/session/timers_webseed_apply.rs` | `apply_webseed_blocks` & swarm download accounting | W5 | 75 |

## 9. Telemetry Tier 1+2 Splits (`8` `.rs`, `1,695`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/disk/cache_stats.rs` | `BlockCache` single-owner hit/miss/evict/bytes deltas | W2 | 85 |
| `src/stats/telemetry_process.rs` | `ProcessTelemetry` 48h min/max rings, `MetaSnapshot` & commit | W2 | 194 |
| `src/stats/telemetry_tests.rs` | Unit: 48h min/max ring wrap/guards & `build_commit` sanitize | W2 | 164 |
| `src/stats/json_tests.rs` | Unit: Tier 1+2 telemetry JSON writer schema & zero-PII checks | W2 | 160 |
| `src/peer/mgr/telemetry_tests.rs` | Unit: live TCP/uTP peer counts & disconnect-reason counters | W4 | 264 |
| `src/session/actor_telemetry_meta_tests.rs` | Unit: `boot_unix_s`, `cfg_*`, cache & `reactor_busy_ms` | W5 | 265 |
| `src/session/actor_telemetry_swarm_tests.rs` | Unit: upload queue/credit/blocks, unchoked & requests | W5 | 298 |
| `src/session/actor_telemetry_transport_tests.rs` | Unit: TCP/uTP dials, inflight peak & disconnects | W5 | 265 |

## 10. Tracker Error & Line-Cap Splits (`11` `.rs`, `1684`L)

| Path (`crates/tr-engine/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/discovery/announcer/accounting.rs` | Per-tier announce payload accounting | W3 | 53 |
| `src/discovery/announcer/stats_tests.rs` | Unit: torrent error only when every tier fails | W3 | 117 |
| `src/peer/io_progress.rs` | One poll step of the `PeerIo` pump | W4 | 86 |
| `src/session/actor_transfer_reply.rs` | Wire disk batch reply & unfinished-job recovery | W5 | 52 |
| `src/session/actor_transfer_reply_tests.rs` | Unit: rejected, lost & partly finished batches | W5 | 157 |
| `src/disk/relocate_guard.rs` | Refuse moves that would replace their own files; recovery source ownership | W3 | 102 |
| `src/disk/relocate_guard_tests.rs` | Unit: nested & aliased moves, reused source names | W3 | 232 |
| `src/session/actor_pending_piece_tests.rs` | Unit: pending checks across moves, removes & layout loss | W5 | 225 |
| `src/session/actor_settings_tests.rs` | Unit: stale work after a rebind & Stopped at close | W5 | 247 |
| `src/session/actor_shutdown_held_tests.rs` | Unit: final save with stuck disk jobs | W5 | 208 |
| `src/session/actor_webseed_tests.rs` | Unit: bad-piece blame & webseed backoff | W5 | 263 |
| `src/session/actor_fetch_payload_tests.rs` | Unit: webseed payload vs limiter charge | W5 | 81 |
| `src/session/actor_dial_undo_tests.rs` | Unit: undialed candidates keep no attempt stamp | W5 | 79 |
