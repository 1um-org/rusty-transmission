# BUG-103 residual readers + BUG-106 + BUG-107: joint design (worker 109-D103, opus; read only, no builds)

Base: A106-D103 = f4d49008 (A106-C103). Line numbers are at f4d49008 unless marked. "S" = the session thread, "D" = the
daemon main thread. Inputs: BUG-103-code-review.md Part B (a15349cd), BUG-106-design.md (A106-D106 c36b39a8, folded in:
its pair tables R1-R10 / B1-B5 / W1-W4 are not repeated, only cited), PLAN-units-bugs BUG-106, upstream/ (C++).
Scope (OWNER rulings via COORD 109): BUG-103 Part B (13 readers), BUG-106 (5 readers), F1 (addTorrent's other off-thread
writes), F2 (peer_mgr.rs:6272), F3 (session.rs:8385/8379 texts), BUG-107 (= G1 SIGHUP blocklist reload, G2 settings
save, plus the bandwidth-groups read of the save), G3 (tr_ctorNew), G4 (BUG-103's own lock forms).
Status of every test and model below: **designed, not written or run** (BUG-106's model file is written, not run).

## 0. Facts the forms rest on

- **The lock is recursive.** `tr_session::unique_lock` (session.rs:1717) / `session_lock(&self)` (1732) /
  `tr_sessionLock` (4333) all lock `shim::RecursiveMutex` (shim/conc.rs:237): owner thread + depth (acquire 296-314,
  release 316-323). Re-entry on the owning thread never blocks. `held_by_current_thread` exists only under `cfg(test)`
  (conc.rs:287-293).
- **No other mutex in announcer, peer_mgr, DHT or LPD.** `grep Mutex|.lock()` over announcer*.rs, peer_mgr.rs, tr_dht.rs,
  tr_lpd.rs: none in production (tr_lpd.rs:1523 is a test). Their only lock is the session lock (and peer_mgr's
  `unique_lock` is the session lock: peer_mgr.rs:4816, 6280). Other production locks reached from S under the session
  lock: the verify mutex (verify.rs:558-702; the verify thread never takes the session lock, it posts, verify.rs:474/538),
  the web state mutex (web.rs:276; held only for queue bookkeeping, web.rs:556/617, never across `clamp` at 331), the
  work-queue mutex and registry lock (session_thread.rs:771 order note), the log mutex (leaf). So the only lock-order
  edges into the session lock come from D (add, init) and the curl thread (`clamp`, session.rs:4090, a reader).
- **Posting.** `SessionLoops::run` (session_thread.rs:851) runs inline on S, else pushes and returns; on a registry miss
  the closure is dropped unrun (`missed`, 819). A closure pushed but never run is dropped with the queue after the join
  (session_thread.rs:480-484). Existing post-and-wait entries: `tr_sessionSet` (session.rs:5451, `recv` ignores `Err`),
  `tr_sessionLoadTorrents` (6868), `tr_sessionClose` (6667, waits at ~6690), the daemon's `raw_speed_on_session_thread`
  (daemon.rs:461, 5 s timeout). So "D posts to S and waits" is an existing edge; S never waits on D (the RPC callback
  only signals a StopHandle, daemon.rs:663).
- **The writer.** daemon.rs:359 `tr_torrentNew` on D -> torrent.rs:5324 (duplicate check 5348 unlocked) -> `init`
  (5235; lock from `init_dirs_` 4959, held to the end) -> `addTorrent` session.rs:8381: `torrents_.add` 8384,
  `set_bandwidth_share` 8385, `torrent_queue_.add` 8389, `tr_peerMgrAddTorrent` 8392 -> peer_mgr.rs:4807 ->
  `add_swarm` 3910: **`swarms_.insert` into a `HashMap`** (3867). Then resume load, announcer register, start decision
  (callbacks: completeness BUG-86, queue start, verify-done) — all on D. Upstream: daemon.cc:242 the same direct call;
  torrent.cc:900-904 `init` takes the lock; the S readers take none (BUG-106-design sec. 3).

## 1. Form A: locks at the readers (writer stays on D)

### 1.1 The 13 `torrents_` readers of BUG-103 Part B

Form per row: `let _l = unsafe { tr_session::unique_lock(session) };` (raw form, before any `&tr_session` is formed;
**not** `session_lock(&self)`, which is G4's shape), inside the existing unsafe block, 0 unsafe.

| # | reader (f4d49008) | entry on S | while iterating / looked-up | scope | lock-order note | upstream |
|---|---|---|---|---|---|---|
| B1 | session.rs:5861 `onAdvertisedPeerPortChanged` snapshot | port-forwarding timer -> port_forwarding.rs:485 -> session.rs:513 | snapshot only; after it `tr_torrentChangeMyPort` (announcer) per torrent, unlocked | snapshot | none: field reads | session.cc onAdvertisedPeerPortChanged, no lock |
| B2 | session.rs:3821 DHT `torrents_allowing_dht` walk | tr_dht.rs:922 | field reads | walk | none | session.cc:213, no lock |
| B3 | session.rs:3852 DHT `get(id)` | tr_dht.rs:935/950 | one lookup | lookup | none | no lock |
| B4 | session.rs:3874 DHT `add_pex` `get__2` | libdht callback in UDP read (tr_dht.rs:1052/1062) | lookup, then `tr_peerMgrAddPex` | lookup (may span AddPex: re-entry, already done under peer_io.rs:1543) | recursive | no lock |
| B5 | session.rs:3920 LPD `onPeerFound` | tr_lpd.rs:1076 | as B4 | as B4 | recursive | session.cc:280ff, no lock |
| B6 | session.rs:3956 LPD `torrents()` walk | tr_lpd.rs:1105 | field reads | walk | none | no lock |
| B7 | session.rs:4000 LPD `setNextAnnounceTime` | tr_lpd.rs:1196 | lookup + field write | lookup+write | none | no lock |
| B8 | announcer.rs:2435 `getTier`, 3125 `onScrapeDone_now`, 784 `deliver`, 1518 `torrent_ptr` | HTTP done (announcer_http.rs:552/611/1122), UDP (announcer_udp.rs:1474) | tier code, torrent callbacks, fetch | one guard at the gated entries announcer.rs:737/749 (as upkeep 3690) | session -> web edge exists already (3690) | announcer.cc locks only upkeep (:1615) |
| B9 | torrent.rs:6482 `on_piece_checked`, 6567 `on_verify_done` | closures posted by the verify thread | lookup | lookup | the verify thread holds no session lock | no lock |
| B10 | torrent.rs:4444 `run_for_torrent_with`, 5394 `set_location_in_session_thread` | posted closures | lookup; 5394 then `verify_remove` (waits on verify condvar, 7870) | lookup only (not across verify_remove) | session -> verify exists (4572/4620/6298) | no lock |
| B11 | torrent_magnet.rs:756 | `queue_session_thread` closure | lookup | lookup | none | no lock |
| B12 | peer_mgr.rs:6963 `set_utp_failed` | handshake.rs:771 error path | lookup + peer-info write via `swarm_ptr` | lookup+write | none | no lock |
| B13 | torrent.rs:5348 `tr_torrentNew` duplicate check | S (rpcimpl.rs:1421, session.rs:6814/6820) **and D** | lookup | lookup | init re-takes (recursive) | torrent.cc:1081, no lock |

### 1.2 BUG-106's five (and its R/B rows)
R1 tr_utp.rs:297 (lock first, as ruled), R6 net.rs:2047, R7 net.rs:1777, R8 session.rs:3723 (`update_bandwidth`),
R9 session.rs:7870 (`verify_remove`; 7823 at 18a). Under A each must take the lock **before** the `&tr_session` is
formed (at the caller: tr_utp.rs:296, session.rs:4196, peer_io.rs:1308, session.rs:6005-6006, torrent.rs:5421). R9
holds the lock across a piece check (the verify condvar wait). Plus R2/R3 (tr_utp.rs:161, tr_udp.rs:427, per UDP packet),
R4/R5 (G4 below), and **R10: every other unlocked `&tr_session` on S — hundreds of sites**, which A cannot close one by
one (BUG-106-design sec. 1.2). D106's B5 (`cache_run` session.rs:7944/7956) needs its callers' lock state verified.

### 1.3 F1: addTorrent's other off-thread writes, against every S reader
- `torrent_queue_.add` (8389): readers (7 sites, `grep torrent_queue_\.|torrent_queue__2()|torrent_queue()`): RPC
  (locked, rpcimpl.rs:2378), BUG-103's timer scopes (locked), `queue_position` torrent.rs:2018 via those. No unlocked
  S reader. 0 sites.
- `set_bandwidth_share` (8385): read by `clamp` (curl thread, locked at 4090). 0 sites.
- `tr_peerMgrAddTorrent` (8392) -> `swarms_.insert` (peer_mgr.rs:3912): a **HashMap insert may rehash**, so every
  unlocked S lookup of `swarms_` is a use after free, not just a borrow. Readers: `swarm_of`/`swarms_` 16 sites, and
  `tr_torrent::swarm_ptr` (peer_mgr.rs:3947, a `swarms_` lookup) 21 call sites (`grep -c`), many on unlocked S paths
  (B12 above, the handshake mediator, announcer `tr_peerMgrAddPex`, webseed). Under A every one needs a lock or proof:
  **37 sites, not audited one by one** (Part B's review missed this class).
- `bandwidth_groups_` push via resume (BUG-106 W3): no unlocked S reader (D106). The D-side reader is G2 (BUG-107).

### 1.4 F2: peer_mgr.rs:6272
`pulse_peer_info` forms `&*self.torrents_` (a `&tr_torrents`) at 6272, takes the lock at 6280 (inside `peer_info_pulse`).
Under A an off-thread add under the lock could write `by_id_` while that `&` is live (SB/TB protected? not protected: a
local, but live and used after the write -> UB on use). Form: move the lock to `pulse_peer_info` before 6272
(`let _l = self.unique_lock();`, re-entered at 6280), 0 unsafe. Under B: nothing needed (no writer off S).

### 1.5 Count for A
Sites to change: 13 (Part B) + 5 (BUG-106) + 2 (R2/R3) + 6 (G4 reorder) + 1 (F2) + 37 (swarms_ class, to audit) + B5 =
**~64 sites, plus R10 (hundreds) left unproven**. DEV rows: one per file group (session.rs, announcer.rs, torrent.rs,
torrent_magnet.rs, peer_mgr.rs, tr_utp.rs, net.rs/peer_io.rs) = 7 new or amended. Unproven under A: R10 (aliasing UB
under SB/TB stays: D writes `torrents_` bytes while S holds `&tr_session` elsewhere), the swarms_ class until audited,
the reverse rows inside init on D (torrent.rs:4990/5001/5030/5051 reads vs S writes), and callbacks running on D.

## 2. Form B: no off-thread writer (the add runs on S)

### 2.1 Where: inside the library entry `tr_torrentNew` (torrent.rs:5324), not at daemon.rs:359
- The library entry covers every caller (daemon, any front-end using the C-API, tests) and matches the existing library
  pattern: `tr_sessionSet` and `tr_sessionLoadTorrents` marshal inside the library, not at the call site.
- `addTorrent`'s contract already says "the caller is on the session thread" (session.rs:8379); the entry then makes it
  true for every path. A daemon-only fix leaves the contract false for other callers.
- Shape: BUG-106-design sec. 2 F1 (code given there): inline when `am_in_session_thread() != Some(false)` (S: RPC
  1421 and load 6814/6820 run inline as today; registry miss = construction/teardown, inline) or when the caller holds the
  session lock; else `SessionLoops::run` + `rx.recv()`. Needs `held_by_current_thread` made non-test (conc.rs:287;
  one `cfg` removed, 0 unsafe). **Production unsafe +1** (the closure's re-forming of `&mut tr_ctor` / the duplicate
  slot).
- daemon.rs:359 itself is unchanged.

### 2.2 Deadlock argument
- D waits on S holding no lock: the daemon holds no session lock at 359 (onFileAdded, daemon.rs:326-378, takes none).
  A caller that holds the lock takes the inline path (`held_by_current_thread`), so "caller holds L, waits for S; S waits
  for L" cannot form.
- S never waits on D (sec. 0). RPC adds and the load already run on S and stay inline (no self-wait).
- The marshalled body is the current body; its lock is taken on S recursively; no new edge.
- Verdict: **no new cycle.**

### 2.3 Close / refused post
- Registry miss (session gone or not yet registered): the closure is dropped unrun, `tx` drops, `recv()` -> `Err`,
  `tr_torrentNew` returns null (the existing "couldn't add" form: daemon.rs:361 logs and keeps the file).
- Pushed but never run (loop stopped): dropped with the queue at session_thread.rs:484, same result. No hang.
- The daemon drops the watch dir (daemon.rs:891) before the session close (895 -> 100), and the watch-dir handler runs
  only inside D's dispatch (daemon.rs:134), so a daemon add during close cannot occur anyway.
- Verdict: **no hang; refused = null, an existing error form.**

### 2.4 What then needs nothing
With B (plus BUG-107 below), the complete table in sec. 6 has **no production off-S writer of session bytes**. Every
reader on S is then serialized with every writer (all on S). Per site:

| site | needs after B | reason |
|---|---|---|
| Part B B1-B12 | nothing | the only off-S writer of `torrents_` (D's add) now runs on S; other off-S `torrents_` users only read (clamp, locked C-API wrappers) |
| B13 torrent.rs:5348 | nothing | the check runs inside the marshalled closure, on S |
| BUG-106 R1 tr_utp.rs:297 | lock first (as ruled; 0 unsafe) | not needed for the daemon; kept for the RW-19d "lock before reference" rule for library users who write under the lock off S |
| BUG-106 R6/R7/R8/R9, R2/R3, R10 | nothing | no off-S writer during the borrow |
| D106 B5 cache_run | nothing | as Part B |
| F1 queue / share / swarms_ | nothing | `tr_peerMgrAddTorrent` and the queue add run on S |
| F2 peer_mgr.rs:6272 | nothing (optional reorder) | no writer to `torrents_` off S |
| reverse rows torrent.rs:4990/5001/5030/5051 | nothing | init runs on S |
| G4 BUG-103 lock forms | see sec. 4 | |
| BUG-103 timer locks (4792, 4880/4890/4897/4944/4965) | stay as coded (OWNER) | redundant for the daemon after B |

Still needs work under B: G1/G2 (BUG-107, sec. 3), G3 (sec. 4), the ctor init window (BUG-101, sec. 6). DEV rows: torrent.596
(F1; the callbacks of init run on S, a behaviour change), tr_utp.013 amended (R1), plus BUG-107's two.

### 2.5 Recommendation
**Form B** at the library entry, plus R1 lock-first as ruled. A needs ~64 sites and still leaves R10 and the swarms_
class unproven; B is one site (+1 unsafe), closes every pair of sec. 1 by construction, and turns "no off-thread writer"
into a checked table (sec. 6). UPSTREAM row either way (upstream has the same race: daemon.cc:242, torrent.cc:1081,
session.cc:213/280).

## 3. BUG-107 (G1, G2, groups read): same form as the add

| id | entry (D) | race | upstream | form |
|---|---|---|---|---|
| G1 | daemon.rs:786 -> session.rs:7306 `tr_sessionReloadBlocklists` (SIGHUP) | writes `blocklists_` with **no lock** (`load_quiet(&mut)` 7313) and runs the blocklist observers (peer_mgr.rs:3681) on D; S reads the rules for every peer: byte-level race (Vec replace under a reader = UAF), plus observers off S | session.cc:1835-1838, no lock, same shape | marshal: body runs in `run_in_session_thread`, caller waits (`tr_sessionSet` pattern, 5451); inline on S. 0 unsafe beyond the existing block (SessionPtr already used); refused post = no reload (log line) |
| G2 | daemon.rs:82 (from 98 and 859) -> session.rs:4447 `tr_sessionSaveSettings(&tr_session)` | reads `settings_` (`tr_sessionGetSettings` 4381) and `bandwidth_groups_` (`bandwidthGroupWrite`) unlocked while S writes them under the lock (RPC session-set, group-set; RPC is live at 859 and at 98, before the close) | session.cc:529, no lock | marshal: `tr_sessionSaveSettings` takes the raw session (upstream's `tr_session*`), posts the whole body to S and waits; inline on S. The `&tr_session` is formed only on S. +1 unsafe (the closure's deref); refused post = settings not saved, logged (only after close, which cannot happen at 98/859) |
| G2b | daemon.rs:56-59 (`as_ref`), 80-82, 98, 859: the `&tr_session` of the save reads `bandwidth_groups_` (session.rs:3711 `bandwidthGroupWrite`) unlocked while RPC group-set pushes on S (BUG-104 review; RW-19d-reach.md:47 on A106-A19d) | as G2 | as G2 | covered by G2's marshal |

Lock-first was considered for G2 (upstream locks nowhere here): it would keep file I/O on D under the lock, block S for
the write, and still need the borrow formed after the lock (signature change anyway). Marshal is chosen: same edge as
`tr_sessionSet`.

Tests (container; ASan for the base run):
- **T-G1** `bug107_reload_vs_reader`: S runs a blocklist reader (`tr_sessionIsAddressBlocked` -> rules walk) parked in a
  `cfg(test)` hook at the last rule; a second thread calls `tr_sessionReloadBlocklists` with a new list file; the test
  waits up to 2 s, releases, asserts the rules buffer `(ptr,len)` did not change during the park and the reload did not
  finish before the release. Base: reload finishes during the park (fails, ASan UAF possible -> container only). Fix:
  the reload queues behind the parked reader. Deterministic (no timing on the pass path).
- **T-G1b**: the observer hook records `am_in_session_thread()` (base false, fix true).
- **T-G2** `bug107_save_on_session_thread`: a hook in `tr_sessionGetSettings` records `am_in_session_thread()` when called
  from `tr_sessionSaveSettings` on the test thread (base false, fix true); plus the park form as T-G1 with an S-side
  `setSettings` download-dir write against a parked D read (base: write lands during the park).

## 4. G3 and G4: does B remove the overlap, or is a reorder needed

| site | shape | after B | form |
|---|---|---|---|
| G3 torrent_ctor.rs:596-605 `tr_ctor::new(&tr_session)` from `tr_ctorNew` (710), daemon.rs:334/920 | D holds a protected `&tr_session` while waiting for the lock in `shouldPauseAddedTorrents` (session.rs:2497-2500) while S writes under it; and `downloadDir()` (1817) is read **unlocked** while RPC session-set may replace `settings_.download_dir` on S: a byte-level race (copy of a freed Vec) | **not removed** (the ctor is built on D before `tr_torrentNew`) | reorder: `tr_ctorNew` takes the raw `*mut tr_session` (upstream's `tr_session*`); body `let _l = unsafe { tr_session::unique_lock(session) }; let session = unsafe { &*session };` then the existing body (the nested lock re-enters). Callers pass `session.as_ptr()` (daemon.rs:334, 920) / the raw session (rpcimpl, tests). +1 unsafe (one block). DEV torrent_ctor.107. Alternative (marshal the ctor creation) rejected: the ctor is used and freed on D. |
| G4 session.rs:4792 (`count_queue_free_slots(&self)` waits in `session_lock`) | S holds protected `&tr_session` while waiting | removed for the daemon (no off-S writer holds the lock) | optional reorder at the caller 4869 (`unique_lock(this)` before `(*this).count_queue_free_slots`), 0 unsafe |
| G4 session.rs:4880, 4890, 4897, 4944, 4965 (`(*this).session_lock()`) | same | removed for the daemon | optional: `tr_session::unique_lock(this)` (same scope; review S5), 0 unsafe; OWNER: the locks stay, so this is text-only and may be left |

After B + BUG-107 + G3, the only off-S lock holders are the curl thread (`clamp`, reads) and D's `tr_ctorNew` (reads):
S waiting while they read is not UB. G4 is therefore closed by B; the reorder only serves library users who write under
the lock off S.

## 5. Evidence plan (either form; written for B)

1. **Test commit** (fails on base): `bug106_model.rs` (A106-D106, as is) + `bug103_106_regress.rs`:
   - deterministic UAF walk tests for Part B B1 (5861), B2 (3821), B6 (3956): BUG-103's hook pattern (park S in the walk
     at the last element, D-thread adds 10 torrents, 2 s window, assert table `(ptr,len)` unchanged and adds not done
     before release). Base fails (container, ASan), fix passes. D106's T2a/T2b are the same tests for 3821/3956: one copy.
   - T1 (D106): addTorrent hook asserts `am_in_session_thread()`; covers every single-lookup row (B3-B5, B7-B13) at once
     (they all need the writer off S). Lock-held assertions per lookup are **not** needed under B.
   - T-swarm: hook in `add_swarm` records the thread (base D, fix S) — covers F1's swarms_ class.
   - T-G1/T-G1b/T-G2 (sec. 3), T-G3: hook in `tr_ctor::new` records `held_by_current_thread()` at the `downloadDir` read
     (base false, fix true).
   - `cfg(test)` hooks in session.rs / torrent.rs / peer_mgr.rs / blocklist path; two lines in src/tests/mod.rs (COORD
     must name them in the task; Track B rule 10).
   - Logs: `C107-base-fail.log` (container, ASan).
2. **Miri M5** (bug106_model.rs): base cases fail SB and TB; F1 marshalled cases clean SB and TB
   (`MIRI_ONLY=bug106 scripts/miri.sh tests::bug106_model`, then `MIRI_TREE=1`, each with `--ignored` for base).
3. **Daemon and watch-dir tests**: crates/daemon tests (watch-dir add end to end, SIGHUP reload, bug89_daemon), t-session,
   t-torrent, t-rpc, t-blocklist, bug103_regress (unchanged; Track B), rw19d_regress.
4. **GS** (the cell's gate set) after integration.

## 6. Complete table: every production entry into the session off the session thread

Method: (1) threads: `grep -rn "thread::spawn|thread::Builder|async_launch(|spawn("` over crates/libtransmission/src and
crates/daemon/src, each hit checked against the file's first `#[cfg(test)]` module line; production threads found:
session thread (session_thread.rs:399), curl worker (web.rs:729), verify (verify.rs:624), UPnP discover
(port_forwarding_upnp.rs:519), UDP tracker DNS (announcer_udp.rs:917), makemeta (makemeta.rs:83; not used by the daemon),
child reaper (subprocess_posix.rs:46), daemon main and the forked/foreground runtime (daemon.rs:1012). Signals are
signal-hook handlers writing a self-pipe read by D (daemon_posix.rs:5), so they add no thread that touches the session.
The RPC server runs on S (libevent on the session base). (2) D's calls: every `tr_session*`/`tr_torrent*`/`tr_ctor*`/
`SessionRef` use in crates/daemon/src/daemon.rs outside its test module (grep listed above, lines 54-925).

| thread | entry (file:line) | touches | today | after the fix |
|---|---|---|---|---|
| D | daemon.rs:846 `tr_sessionInitWithRPCCallback` | builds the session; initImpl runs on S (posted, session.rs:~4615-4657) | ctor-thread work before the post: `bandwidthGroupRead` session.rs:4611 (-> 3570, writes `bandwidth_groups_`) runs on D after S is spawned (8246) and timers armed (8358-8362): **overlap** | **BUG-101 commit**: move the `bandwidthGroupRead` call from 4611 into the head of the posted initImpl closure (before `initImpl_head`), so it runs on S before any timer callback can observe the groups; 0 unsafe (the closure already holds the raw session); `//|` line moves with it; DEV row amended (session.610). Test: hook in `bandwidthGroupRead` records `am_in_session_thread()` (base false, fix true). |
| D | daemon.rs:851 -> session.rs:5617 `tr_sessionConfigDirIsContended` | field set in the ctor, never written after | read only, immutable | unchanged |
| D | daemon.rs:74/782 -> session.rs:5601 `tr_sessionGetConfigDir` | `config_dir_c_`, immutable after ctor | read only | unchanged |
| D | daemon.rs:82 (98, 859) `tr_sessionSaveSettings` | `settings_`, `bandwidth_groups_` | unlocked read: race | **marshal (BUG-107 G2)** |
| D | daemon.rs:66/785 `tr_sessionSet` | settings | marshals (session.rs:5451) | unchanged |
| D | daemon.rs:70/786 `tr_sessionReloadBlocklists` | `blocklists_` write + observers | unlocked write: race | **marshal (BUG-107 G1)** |
| D | daemon.rs:86/924 `tr_sessionLoadTorrents` | torrents | marshals (6868) | unchanged |
| D | daemon.rs:100/856 `tr_sessionClose` | close | marshals, waits (6667) | unchanged |
| D | daemon.rs:461-473 raw speed | bandwidth | marshals, 5 s timeout | unchanged |
| D | daemon.rs:334/920 `tr_ctorNew` | settings reads | `&tr_session` before lock; `downloadDir` unlocked: race | **lock first, raw receiver (G3)** |
| D | daemon.rs:337/350/364/922/356/377 `tr_ctorSet*`/`tr_ctorGetDeleteSource`/`tr_ctorFree` | the ctor only (no session access in 727-800) | — | unchanged |
| D | daemon.rs:359 `tr_torrentNew` | `torrents_`, queue, swarms_, groups, announcer, callbacks | under lock on D; S readers unlocked: races | **marshal in the library (form B)** |
| D | logging (`tr_logAdd*`, pumpLogMessages) | log mutex, not session | — | unchanged |
| S-callback to D | daemon.rs:663 `on_rpc_callback` | runs on S, touches only StopHandle | — | unchanged |
| curl | session.rs:4090 `clamp` | `torrents_.bandwidth_share` | locked read | unchanged (reader) |
| curl | web done functions | posted to S (`mediator.run`, web.rs:553) | — | unchanged |
| verify | verify.rs:474/538 completions | posted to S; the thread reads the torrent's metainfo/files, not session bytes | — | unchanged |
| UPnP | port_forwarding_upnp.rs:519 | miniupnpc only; result via a promise polled on S | — | unchanged |
| DNS | announcer_udp.rs:917 | owned inputs, no tracker/mediator (BUG-24) | — | unchanged |
| reaper | subprocess_posix.rs:46 | the child only | — | unchanged |
| C-API wrappers (any thread) | transmission.rs:1000/1338/1341 | `torrents_` reads | locked | unchanged |

After the fix every off-S entry is a marshal, a locked read, or touches no session byte written after construction;
**no off-S writer is left** once the BUG-101 ctor-window commit lands.

## 7. Commit plan for the fixer

1. Test commit (sec. 5.1), base-fail logs.
2. torrent.rs: form B in `tr_torrentNew` (+1 unsafe) and conc.rs `held_by_current_thread` un-gated; DEV torrent.596;
   session.rs:8379 `# Safety` and 8385 comment corrected (F3: "on the session thread under the session lock" is then
   true for every path).
3. tr_utp.rs:296-297 R1 lock first (0 unsafe), DEV tr_utp.013 amended.
4. session.rs: BUG-107 G1 (`tr_sessionReloadBlocklists` marshal) and G2 (`tr_sessionSaveSettings` raw + marshal, +1);
   daemon.rs:82 passes `self.0`. DEV session.628/629 (COORD assigns).
5. torrent_ctor.rs: G3 raw receiver + lock first (+1); callers daemon.rs:334/920, rpcimpl, tests. DEV torrent_ctor.107.
5b. BUG-101 commit: `bandwidthGroupRead` into the initImpl closure (sec. 6, row 1), 0 unsafe; correct RW-19d-reach.md "nothing concurrent" at 117/139 (A106-RD19d): the read overlaps the running session thread and its armed timers.
6. Optional, text-only: G4 reorder (session.rs:4869, 4880, 4890, 4897, 4944, 4965), DEV session.627 amended. F2 reorder
   peer_mgr.rs:6272 optional.
7. Records: UPSTREAM rows: UB-torrent-next (off-thread `tr_torrentNew`: daemon.cc:242, torrent.cc:1081, session.cc:213/280),
   UB-session-next (session.cc:1835 reload unlocked; session.cc:529 save unlocked); PLAN-units-bugs BUG-106 **corrected:
   torrent.rs:4990/5001/5030/5051 are D-side reads (shared retags under the lock), not writes** (D106 sec. 0); BUG-103
   Part B closed by BUG-106 F1 (each row's reason, sec. 2.4); BUG-107 entry; RW-19d "Rests"/DEV session.625 "closed by
   BUG-106 F1". Unsafe booking: production +3 (torrentNew, saveSettings, ctorNew), tests +N counted on formatted files.
8. Head logs: tests pass, Miri SB/TB fix cases clean, daemon tests, count-unsafe, devcheck, fmt, line-check; then GS.

## 8. Findings outside (rule 12; not fixed, not numbered)
- peer_mgr.rs:3912 / 3947: `swarms_` is a `HashMap` written on D by `add_swarm` (via session.rs:8392) and read unlocked
  on S through `swarm_ptr` (21 sites) and `swarm_of` (16): a rehash is a use after free. Not in Part B's list; closed by
  form B only.
- session.rs:1817 `downloadDir()` returns `&Vec` from an unlocked `&self` getter; any off-S caller (G3) reads a buffer S
  may replace.
