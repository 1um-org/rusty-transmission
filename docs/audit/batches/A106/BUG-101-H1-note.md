# BUG-101 H1: the session constructor window (worker 109-J3, sonnet; written, not built, not run)

Base fdbc0fde. Lines are at the fix head (commit 48e6598d) in `crates/libtransmission/src/session.rs` unless named.
"D" = the constructing thread (tr_sessionInit's caller), "S" = the session thread. OWNER ruling: H1 is this commit under
BUG-101; it does **not** close the constructor window (joint review M3); the remaining accesses are listed as open.

## 1. Upstream's order (upstream/libtransmission/session.cc, session.h)

- `tr_sessionInit` (session.cc:597-): `new tr_session{...}` (607) runs the member initialisers in declaration order on D.
  `session_thread_` (session.h:1356) is a member initialiser: its `std::thread` starts there (session-thread.cc:164), so S runs
  before the later members (timers, rpc server, peer manager) are built. The timers `now/queue/save` start in the constructor
  body. Then `bandwidthGroupRead(session, config_dir)` (608) on D, then `session->run_in_session_thread(initImpl)` (613) and a
  wait on `done_cv`.
- So upstream has the same window (D writes members and calls bandwidthGroupRead while S runs); it relies on the timer
  intervals. Not a Rust-only defect; Rust makes it a byte race by the Rust model (SB/TB, ASan under the container).

## 2. Every D access to session state after S is spawned

Spawn: `<dyn tr_session_thread>::create()` 8407 (thread started inside, session_thread.rs ~399). Registry entry (S may now be
posted to by address): `register_session_loop` 8485. Constructor tail 8545. tr_sessionInit continues at 4660-4705.

| # | where (D) | access | verdict |
|---|---|---|---|
| 1 | 4676-4694 (was 4660) `bandwidthGroupRead` -> getBandwidthGroup writes `bandwidth_groups_`, reads `top_bandwidth_` | whole-session `&mut` in base 4639-4643 (BUG-104 form), concurrent with S | **MOVED** into the init closure: runs on S, under the session lock, before initImpl_head (this commit). Serialized with every timer callback and RPC call. Not "before" them: a timer may run first; the RPC start is posted by setSettings in the same closure, after the read (BUG-112; joint review M3). 0 new unsafe, -1 unsafe block |
| 2 | 8421-8481 the `Box::new(Self{...})` literal | builds the object | **no overlap**: S holds no pointer to it yet; registry entry comes at 8485 |
| 3 | 8485-8501 field writes (`torrent_queue_`, `alt_speeds_`, `port_forwarding_`, `ip_cache_`, `web_mediator_`, `web_`, `cache`, `announcer_udp_`): S is idle (no timer, no post yet) | `web_` (8494) starts the curl thread (idle until a fetch; reads only through the registry, web.rs, see BUG-103 note) | **no overlap**: nothing is armed or posted before 8502, so S has no work; later S work is ordered after these writes by the loop's state lock (arm or post takes it) |
| 4 | 8502 `announcer_ = tr_announcer::create` (arms upkeep_timer_, 500 ms, announcer.rs:635-640; field write after the arm at 8502 itself) | D writes `announcer_` after the timer is armed | **REMAINING (open)**: ordered only by the 500 ms interval |
| 5 | 8503 `peer_mgr_` write; the manager arms bandwidth (500 ms), peer-info (1 min), rechoke (10 s) timers inside tr_peerMgrNew (peer_mgr.rs:3686-3690) | field write after the arms | **REMAINING (open)**, as 4 |
| 6 | 8504 `rpc_server_` write; `tr_rpc_server::new` (rpc_server.rs:2636) posts `start_server` to S inside, then the field is written | (latent through tr_sessionInit, BUG-112: the constructor gets an empty group map, so no start is posted here; setSettings posts it after the read) start_server runs on S promptly; it reaches the session only through the registry (`SessionLoops::event_base`, rpc_server.rs:2250; the rest of its body was not audited by this note) | **REMAINING (open; BUG-112, latent: only a direct tr_session::new with rpc enabled)**: the post is immediate, no interval protects it; the audited part reads no session byte |
| 7 | 8508-8512 `now_timer_`, `queue_timer_`, `save_timer_` writes; 8519-8523 `start_repeating` through `as_deref_mut` | D writes these three fields after S can already fire the announcer and peer-manager timers (4, 5) | **REMAINING (open)**: S's callbacks of 4/5 do not read these three fields (not proven here); `on_now_timer`/`on_queue_timer`/`on_save_timer` fire only after their own arm (8519-8523), which follows the writes |
| 8 | 8545 `config_dir_lock_.status()` and 8549 `config_dir_` read (ctor tail, after the arms) | field-place reads, no whole-session `&` (BUG-101 session.619) | **no overlap by place**: S never writes either field (as stated in the SAFETY at 8541); a whole-session `&mut` by a timer callback on S (on_*_timer take field places or the raw root, RW-19d) is the RW-19d class, not this window |
| 9 | 8553 return `this_ptr` | pointer copy | **no overlap**: no read |
| 10 | 4668-4672 `tr_session::unique_lock(session)`; 4676 `run_in_session_thread`; 4700 `drop(lock)`; `done_rx.recv()` | registry mutex clone and post by address | **no overlap**: the registry hit (8485) means no session byte is read; no session access after the post |

Counts: moved 1 (row 1), no overlap 5 (rows 2, 3, 8, 9, 10), remaining 4 (rows 4, 5, 6, 7).

## 3. What H1 does and does not close

- Closed: the base overlap between `bandwidthGroupRead`'s `&mut` on D and S (the `bandwidth_groups_` write). RW-19d-reach.md's
  "off S before any post, nothing concurrent" (117, 139) was wrong; corrected there.
- Open (rows 4-7): D's field writes and the field reads behind `start_repeating`, between the first arm (8502) and the end of
  the constructor. They are ordered only by the 500 ms first fire (announcer, bandwidth timers) and by what start_server
  reads (latent through tr_sessionInit, BUG-112: only a direct tr_session::new with rpc enabled posts it there). They are BUG-98 (timers' own state, closed) and the owner object's construction window (F-1). Closing them needs the
  construction order to change (build with S not yet spawned, or hand S a start flag released at the end of the constructor):
  a bigger deviation from the member-initialiser order of upstream, so it is not part of H1. PLAN entry BUG-101 lists them.

## 4. The test

`crates/libtransmission/src/tests/bug101_h1_regress.rs` (one appended `pub mod` line in tests/mod.rs), hook
`session::bwgroup_hooks` (test builds only, next to `close_hooks`): `bandwidthGroupRead` records at entry whether its thread is
the session's loop thread and whether it holds the session lock. `SessionTest::SetUp` runs tr_sessionInit, so the record exists
when the body starts. Base (commit 5936a64e, test and hook, call still on D): expected to fail (`on_session_thread` false, `lock_held`
false). Head: expected to pass. No timing in the test; records of a closed session are dropped in tr_sessionClose (test builds), so a later session at a reused address starts clean (review M-1), which holds in a full lib run; under ASan in the container it also covers the memory side only
as far as the existing session tests do: a deterministic reproduction of the byte race itself would need the timers to fire
inside a 500 ms window and is not offered. Run plan: BUG-101-H1-run-plan.md.
