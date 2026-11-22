# BUG-103 code review (A106, worker 109-RC103, COORD 109)

Reviewed: `git log 18a879c2..f4d49008` on A106-C103 (161d0b33 test, 0d5fbeb9 test SAFETY, d7d8dd2b fix, 6fe994d2 records, f4d49008 logs).
Inputs: BUG-103-note.md, DEV session.627, UB-session-555, D-19062, C103-*.log, upstream/libtransmission/session.cc, webseed.cc, announcer.cc, daemon/daemon.cc.
Line numbers are those of f4d49008 unless marked "base" (18a879c2; f4d49008 = base + 47 after session.rs:4790).
Read only; no build.

## Verdict

**PASS (code), with one process MUST.** The fix is correct and minimal, adds no lock-order edge, and keeps upstream behaviour. The test discriminates (ASan heap-use-after-free in all three on the base, pass on head, 20/20 repeats). The unsafe booking checks out. The record claims match the logs. The SHOULDs are text and coverage items. None blocks the gate.

## Part A: checks

| Check | Result |
|---|---|
| Correctness | All five reads in the timers run under the session lock: `count_queue_free_slots` walk (session.rs:4792, guard to function end, so the `return 0` at 4834 also holds it), candidate vector (4880-4881), the two by-id lookups (4890-4891, 4897-4898), save snapshot (4944-4949), `to_file` (4965-4966). `addTorrent` writes `by_id_.push`, `by_hash_.insert` (torrents.rs:422/425) and `torrent_queue_.add` (session.rs:8389) under the lock that `tr_torrent::init` holds. The locked scopes therefore also cover the `torrent_queue_` readers: `to_file`'s walk of `queue_` and `CompareQueuePosition` -> `queue_position` (torrent.rs:2018) in the candidate sort. Pointers taken under the guard stay valid after it ends, because removal (`freeTorrent`, torrent.rs:4299) runs only on the session thread. |
| Lock order | Only the recursive session mutex is new. Under it the scopes call field reads (`activity`, `idle_seconds`, `is_queued`, `queueEnabled`), the vector build and sort, `get`, `store_filename`, and the JSON file write with its possible log line. The session -> log edge already exists (initImpl logs under the lock, session.rs:4644). No guard spans `tr_torrentStartNow`, `queue_start_callback_`, `save_resume_file` or `save_if_dirty`. The off-thread lock holder (daemon add in `init`) never waits on the session thread: from another thread, `run_in_session_thread` only posts (session_thread.rs:851-858). Each blocking wait on the session thread (`tr_sessionSet` 5478, `tr_sessionClose` 6690, `tr_sessionLoadTorrents` 6883) is entered with no session lock held, and `tr_sessionInit` drops its guard before `recv` (4656-4657). The session thread already takes this lock on its own timers (peer_mgr.rs:5714/6115/6435, announcer.rs:3690), so no new cycle is possible. |
| Behaviour vs upstream | session.cc:665-751 takes no lock. The port adds the guard only, with the same order of starts, callbacks and saves. The one observable change is timing: a timer can wait for a daemon add to leave `init`, and an add can wait for one queue-file write. |
| Test discriminates | C103-base-fail-asan-detail.log shows heap-use-after-free in all three tests: save_walk Inspect/collect, `count_queue_free_slots` session.rs:4792, `get_matching` torrents.rs:197. C103-head-pass.log shows 3 passed, C103-head-pass-asan.log overall rc=0, and C103-repeat.log 20/20. Each test parks for BUG103_STALL (2 s) on head by design. |
| SAFETY texts | Each block has its SAFETY line. A `[deviation: session.627]` comment sits between the SAFETY text and the block at 4878, 4887, 4942 and 4963; count-unsafe accepts this (rc 0). The texts do not say that the table read now runs under the session lock (S2). |
| Unsafe booking | Production session.rs is 290 -> 290: the guards sit inside blocks that already exist, and `count_queue_free_slots` is safe code. Tests add +4 in bug103_regress.rs (`addr_of`, `run_in_session_thread`, two timer wrappers). The total is 2341 -> 2345 (C103-count-booking.txt, C103-count-unsafe.log). This matches the diff. |
| Records vs logs | DEV session.627 anchors 4791/4878/4887/4942/4963 are the `[deviation: session.627]` lines, and devcheck shows 0 findings (C103-devcheck.log). fmt rc 0. Module tests pass: session 95, torrent 100, rpc 122 (2 ignored), from C103-t-*.log. |

### MUST

- **M1 (process, COORD)**: crates/libtransmission/src/tests/mod.rs:392 (`pub mod bug103_regress;`) is a track-B file. Worker rule 10 allows that appended line only "when the task says so", and the worker reports that its task did not (handover/worker-107-C103.md). The COORD ratifies it (or amends the task) before integration. No code change.

### SHOULD

- **S1** BUG-103-note.md, lock-order section: "`tr_sessionLoadTorrents` waits on a promise but runs on the session thread and takes the lock itself" is wrong. It runs on the caller's thread (daemon main, daemon.rs:924) and waits at session.rs:6883 for the posted `session_load_torrents` without holding the lock. The conclusion still holds. Also, UB-session-555 "translated-as" says "the three reads"; the fix covers five.
- **S2** SAFETY texts at session.rs:4875-4877, 4885-4886, 4940-4941, 4962: add "under the session lock, which excludes the off-thread push (addTorrent)" so the SAFETY lines state what actually holds now (rule 11).
- **S3** Records: name the `torrent_queue_` coverage (the `queue_` walk in `to_file` and `queue_position` in the candidate sort, both pushed at session.rs:8389) in DEV session.627 and the note. Today only `torrents_` is named.
- **S4** The test does not cover the two by-id lookups around `tr_torrentStartNow` (session.rs:4890, 4897): all added torrents are paused, so no candidate is started. One queued (not paused) torrent plus a cfg(test) hook before each `get` that records `held_by_current_thread` would cover them deterministically (base false, head true).
- **S5** Consistency (UNS-02/D-081): the raw-receiver timers take the guard with `(*this).session_lock()` (4880, 4890, 4897, 4944, 4965), which forms a whole `&tr_session` before the lock is held. Elsewhere the raw form `tr_session::unique_lock(this)` is used (e.g. torrent.rs:2900, BUG-91). Forming that borrow on the session thread is allowed by the RW-19d contract (DEV session.620), so this is consistency only.
- **S6** Nit: the production loops carry `.inspect(|_| { #[cfg(test)] ... })` (4795, 4945), which is empty in release builds. Fine, but a hook placed inside the existing loop body would keep the production shape identical to the `//|` line.

## Part B: session-thread readers of `torrents_` vs the daemon's watch-dir add

Writer: daemon.rs:359 `tr_torrentNew` on the daemon main thread -> torrent.rs:5235 `init` (guard from `init_dirs_`, 4959) -> session.rs:8381 `addTorrent`: `torrents_.add` 8384 (`by_id_.push`, `by_hash_.insert`), `torrent_queue_.add` 8389.
The window: the watch-dir handler runs only inside `event_base_dispatch` on main (daemon.rs:134). Before that it can run during the watch-dir create (daemon.rs:916), which happens before `load_torrents` (924). It ends when `live.watchdir = None` runs (daemon.rs:891).
Every reader below runs on the session thread with no lock held, unless the table says otherwise. A walk races a reallocation (use after free). A `get` or `get__2` reads a vector that the push may free or shift.

Lock form for every "must lock" row (the BUG-91/BUG-103 pattern): `let _lock = unsafe { tr_session::unique_lock(session) };` inside the existing unsafe block, held for the walk/snapshot or the single lookup. The guard ends before any callback, emit, start, save or fetch, unless the row names a wider scope.
Lock-order argument (common to all rows): the entry is an event-loop dispatch (timer, socket event or posted closure) that holds no lock, and it takes only the recursive session mutex. The only off-thread holders are the daemon add (it never waits on the session thread; it only posts, session_thread.rs:851-858) and the curl thread's `clamp` (session.rs:4095). The session -> web/fetch edge of the wider scopes already exists under the announcer upkeep lock (announcer.rs:3690 -> tierAnnounce -> fetch) and the RPC lock (rpcimpl.rs:2378 -> torrent-add fetch). No new edge.

### Must take the lock (13)

| # | Reader (read site) | Entry (unlocked) | Form | Upstream | Deterministic test |
|---|---|---|---|---|---|
| B1 | `onAdvertisedPeerPortChanged` snapshot, session.rs:5861 (base 5814) | port-forwarding timer -> port_forwarding.rs:485 -> session.rs:513 | guard over the snapshot only | same, no lock | yes: BUG-103 pattern (an `inspect` hook in the walk, park, add 10 torrents from the test thread). Base fails with ASan UAF; head passes the lock-held check. Call `tr_session::onAdvertisedPeerPortChanged` in `run_in_session_thread`. |
| B2 | DhtMediator `torrents_allowing_dht` walk, session.rs:3821-3829 | tr_dht.rs:922 `on_announce_timer` | guard over the walk (field reads only) | same | yes: walk hook, as B1, on a `tr_session__DhtMediator` of the test session |
| B3 | DhtMediator `torrent_info_hash` get(id), session.rs:3852 | tr_dht.rs:935, 950 | guard per lookup | same | lock-held assertion only: a hook before `get` records `held_by_current_thread` (base false, head true). A UAF inside one `get` cannot be forced. |
| B4 | DhtMediator `add_pex` get__2(hash), session.rs:3874 | libdht callback tr_dht.rs:1052/1062 during `handle_message` (tr_udp socket read) | guard over the lookup. It may span `tr_peerMgrAddPex`, which re-enters the same recursive lock (the peer-wire path calls it under peer_io.rs:1543). | same | lock-held assertion (as B3) |
| B5 | LpdMediator `onPeerFound` get__2, session.rs:3920 | tr_lpd.rs:1076 `onCanRead` | as B4 | same | lock-held assertion |
| B6 | LpdMediator `torrents()` walk, session.rs:3956-3976 | tr_lpd.rs:1105 `announceUpkeep` | guard over the walk | same | yes: walk hook, as B1 |
| B7 | LpdMediator `setNextAnnounceTime` get__2, session.rs:4000 | tr_lpd.rs:1196 | guard over lookup and field write | same | lock-held assertion |
| B8 | Announcer completions: `getTier` get__2 announcer.rs:2435 (via 2520/2537), `onScrapeDone_now` get__2 3125, `deliver` get(id) 784, `torrent_ptr` 1518 when reached from them | HTTP done announcer_http.rs:552/611/1122 (web completion on the session thread); UDP announcer_udp.rs:1474 `handle_message` (tr_udp read) -> `onAnnounceDone_gated`/`onScrapeDone_gated` (announcer.rs:737/749) | either one guard per lookup, or one guard at the gated entry (737/749). The second matches upkeep (announcer.rs:3690), which already holds the lock over the same tier code, fetches and torrent callbacks. | same (announcer.cc locks only `upkeep`, :1615) | lock-held assertion at each lookup (a mock tracker response through `onAnnounceDone_gated`) |
| B9 | Verify completions: `on_piece_checked` get(id) torrent.rs:6482; `on_verify_done` get(id) torrent.rs:6567 | closures posted from the verify thread (verify.rs:474, 538) | guard per lookup | same | lock-held assertion (run one verify of a small torrent) |
| B10 | `run_for_torrent_with` get(id) torrent.rs:4444 (start_in_session_thread 4422, stop_now 4700, set_verify_state 6455, 8111); `set_location_in_session_thread` get(id) torrent.rs:5394 | posted closures | guard per lookup (`stop_now` takes its own lock after) | same | lock-held assertion |
| B11 | magnet `on_have_all_metainfo` closure get(id), torrent_magnet.rs:756 | `queue_session_thread` closure (torrent_magnet.rs:751) | guard per lookup | same | lock-held assertion |
| B12 | HandshakeMediator `set_utp_failed` get__2, peer_mgr.rs:6963 | handshake.rs:771 `handle_error` <- peer_io `call_error_callback` (peer_io.rs:602; the error paths 1468/1713 run outside the read guard at 1543) or the handshake timeout | guard over the lookup and the peer-info write | same | lock-held assertion (a uTP handshake error in a unit test) |
| B13 | `tr_torrentNew` duplicate check get__2, torrent.rs:5348 | on the session thread: RPC torrent-add URL completion rpcimpl.rs:1459 `onMetadataFetched` -> 1421 (outside the RPC exec lock). Also on daemon main itself, an off-thread reader vs session-thread writes. | guard over the lookup (init takes it again, recursively for a session-thread caller) | same (torrent.cc `tr_torrentNew`) | lock-held assertion |

### Cannot overlap (4) and already locked (13)

| Reader | Why it cannot overlap the daemon add |
|---|---|
| `closeImplPart1` `to_file` session.rs:6504 and `get_all` 6511 (base 6457/6464) | The daemon drops the watch-dir at daemon.rs:891 (`live.watchdir = None`), before `live.session = None` (895) -> `SessionGuard::drop` -> `tr_sessionClose` (daemon.rs:100). Main is then blocked at session.rs:6690 until close ends. The other close (daemon.rs:856) runs before any watch-dir exists. No test needed. |
| `session_load_torrents` `from_file` session.rs:6830 | It runs while main is blocked in `tr_sessionLoadTorrents` (daemon.rs:924 -> session.rs:6883). The watch-dir handler runs only on main (daemon.rs:134), and its create-time scan (daemon.rs:916) finishes before 924. The `tr_torrentNew` calls inside take the lock in `init`. |
| `on_block_received` torrent.rs:3025 | Test only (`cfg_attr(not(test), allow(dead_code))`, torrent.rs:3020). |
| `tr_sessionGetAllTorrents` session.rs:6914; `tr_torrentFindFromMetainfo`/`FromMagnetLink` torrent.rs:3448/3460 | No production caller outside a lock (transmission.rs:1000/1338/1341 wrappers lock). |
| Already locked: queue and save timers | BUG-103 (this unit) |
| Already locked: `clamp` session.rs:4099 | 4095 (curl thread) |
| Already locked: peer_mgr pulses 5727-5751, 6133-6182 (via `reconnect_pulse` 6115), 6272 (`pulse_peer_info`; the guard is at 6280), 6390/6458-6473, 6918/6935 | 5714, 6115, 6280, 6435, 6907 |
| Already locked: `on_handshake_done` / `get_existing_swarm` 3743, peer_msgs.rs:1119 | peer_mgr.rs:4132 |
| Already locked: handshake read path `torrent__2`/`torrent_from_obfuscated` peer_mgr.rs:1492/1502 | peer_io.rs:1543 (`can_read_wrapper`) |
| Already locked: `on_blocklists_changed` peer_mgr.rs:3800 | every emitter holds the lock: session.rs:7385, 4620, setSettings, RPC 2378, `tr_blocklistSetEnabled` |
| Already locked: announcer upkeep `scrapeAndAnnounceMore` announcer.rs:3586 | 3690 |
| Already locked: RPC readers rpcimpl.rs:339/389/889/1717, `apply` 1109, `set_queue_position` torrent.rs:2035 (rpc queue moves) | rpcimpl.rs:2378 |
| Already locked: `setDefaultTrackers__raw` get_all session.rs:7188 | setSettings__2 (lock), RPC (2378). The C-API `tr_sessionSetDefaultTrackers` (7218) has no production caller. |
| Already locked: `drain_pending_signals_`/`registration`/`registered_torrent_gone` torrent.rs:2901/2925/2948/2960 | BUG-91 guards |
| Already locked: `freeTorrent` 4299, `start_by_id` 4336, `verify_by_id` 6290 | 4266, 4335, 6286 |
| Already locked: peer-wire cache paths (`add_next_block` peer_msgs.rs:4820, `client_got_block` 4248) | peer_io.rs:1543 / bandwidth pulse 6435 |
| Already locked: webseed `Block` step: `on_block` `tr_torrentFindFromId` webseed.rs:610 -> torrent.rs:3434, `cache_write_block` webseed.rs:312 -> `cache_run` session.rs:7960/7969/7977, `GotBlock` -> `on_block_received_queued` torrent.rs:7562 -> `on_piece_completed` 7482 / `on_file_completed` 7451 / `cache_read` 8008 | Block steps come only from `use_fetched_blocks` (lock at webseed.rs:580), called from the done function `on_partial_data_fetched`, which holds the lock at 641. That runs on the session thread, so the step closure's `run_in_session_thread` (webseed.rs:303) runs inline under that guard (session_thread.rs:851-858). This is stricter than upstream: webseed.cc:366 locks only the cut. |

Counts: lock needed **13** (B1-B13), no overlap **4**, already locked **13** groups.
Deterministic UAF test (the BUG-103 walk hook): B1, B2, B6. The other rows are single lookups, where a deterministic test is the lock-held assertion; it discriminates without ASan.

## Findings outside BUG-103 (not fixed, not numbered)

- session.rs:8385 comment: "on the session thread under the session lock". The daemon's add runs `addTorrent` on main (daemon.rs:359), so "on the session thread" is wrong.
- `addTorrent`'s other off-thread writes have the same reader class and were not audited here: `torrent_queue_.add` (session.rs:8389; the readers seen are locked), `set_bandwidth_share` (8385; read by `clamp`, locked), and `tr_peerMgrAddTorrent` (8392; swarm creation; B12 reads `tor->swarm` unlocked).
- peer_mgr.rs:6272: `pulse_peer_info` forms `&tr_torrents` before the guard at 6280. The reads happen under the guard; only the borrow is formed early.
