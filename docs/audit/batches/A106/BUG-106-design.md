# BUG-106 design note (worker 109-D106, opus; read only, no builds)

Base: A106-D106 = f4d49008 (A106-C103: RW-19d 18a879c2 + BUG-103). Line numbers are at f4d49008. BUG-103 shifted session.rs
below line 3890; where the PLAN entry or the RW-19d review cite 18a879c2, the old line is given as "(18a: n)".
Inputs: RW-19d-code-review.md (a922ed89), rw19d_model.rs M5, PLAN-units-bugs BUG-106 (branch A106), upstream/ (C++).
Status of the models and tests below: **written, not run**.

## 0. Threads, and what makes a pair UB

- **S, the session thread** (event loop: timers, socket/UDP/uTP callbacks, queued tasks, RPC).
- **D, the daemon main thread** (watch dir, SIGHUP, status timer, start and shutdown). In the daemon, D is the only thread
  that writes session bytes under the session lock. The curl thread's `clamp` (web mediator, session.rs:4098) only reads
  a field place under the lock. RPC runs on S. `tr_sessionSet` and `tr_sessionLoadTorrents` already marshal to S
  (session.rs:5451, 6868). The status timer marshals too (daemon.rs:461, daemon.253).
- **The writer path:** daemon.rs:359 `tr_torrentNew` (torrent.rs:5324), then `tr_torrent::init` (torrent.rs:5244). The lock
  is taken in `init_dirs_` at torrent.rs:4966 and held until init returns. All of this runs on D.
- **The rule.** A protected `&tr_session` (a function argument, or a `&self` receiver) makes every non-`UnsafeCell` byte
  of the session SharedReadOnly under SB, or Frozen under TB, for the whole call. A write to any such byte from another
  thread during that call is UB under SB and under TB, whatever field the reader reads.
  - SB: "protected item popped". TB: "write access ... forbidden".
  - This is the M5 shape.
  - When the reader also reads the same bytes the writer writes, with no lock on both sides, it is in addition
    **a byte-level race**: a data race, and with a Vec reallocation a use after free.
- **The writes of the writer path** (D, under the lock, all on inline bytes of `tr_session`):

| id | site (18a) | bytes written |
|---|---|---|
| W1 | session.rs:8384-8385 `torrents_.add`, `set_bandwidth_share` (8337) | `torrents_.by_hash_/by_id_/bandwidth_shares_` (Vec ptr/len/cap) |
| W2 | session.rs:8389 `torrent_queue_.add` (8341) | `torrent_queue_.queue_` (Vec), `is_dirty_` |
| W3 | session.rs:7235 `&mut (*this).bandwidth_groups_` (SB write retag), 7248 `push` (7188/7204); reached from resume.rs:595 -> torrent.rs:6995 and session.rs:3616 | `bandwidth_groups_` (Vec) |
| W4 | torrent.rs:5173 `(*session).announcer_.as_mut()` | none (a Unique retag: SB write access, TB read only) |

- **Not writers.** The PLAN entry also lists torrent.rs:4990, 5001, 5030 and 5051 as writers. They are not: they are D's
  *shared* retags under the lock, so they are reads.
  - 4990 is the protected argument of `tr_sessionIsIncompleteDirEnabled` (session.rs:5721).
  - 5001, 5030 and 5051 are `session_ref()` temporaries.
  - They belong to the reverse direction (sec. 1.4).
  - Under the fix F1 they run on S and vanish.
- **Not session bytes.** D also calls `tr_peerMgrAddTorrent` (session.rs:8392) and `set_parent_shared` on `top_bandwidth_`
  (torrent.rs:5001).
  - The first writes the peer manager's heap. The second writes inside `band_`'s mutex, an UnsafeCell.
  - They are not session inline bytes. F1 moves them to S as well.

## 1. Reader/writer pairs

Every reader below pairs with W1-W4 (each makes D write during the reader's borrow). The column "race" says whether the
reader also reads W's bytes without the lock.

### 1.1 Forced overlap: S holds the borrow while it waits for the lock that D holds while it writes

| id | reader (S, no lock held), (18a) | borrow held across | kind |
|---|---|---|---|
| R1 | tr_utp.rs:297 `(*session).allowsUTP()` in restart_timer, from timer_callback tr_utp.rs:347 (unlocked) | the wait at session.rs:7011 (6964) | borrow-only (reads `settings_.utp_enabled`, never written by W) |
| R2 | tr_utp.rs:161 `(*session).allowsUTP()` in the uTP accept callback (libutp, from the UDP read) | session.rs:7011 | borrow-only |
| R3 | tr_udp.rs:427 `(*session).allowsUTP()` in the UDP read callback | session.rs:7011 | borrow-only |
| R4 | session.rs:4869 `(*this).count_queue_free_slots(dir)` (on_queue_timer) -> `&self` waits at 4792 (BUG-103's lock) | session.rs:4792 | borrow-only. The walk after the wait is locked; the race of the walk was BUG-103 |
| R5 | session.rs:4880, 4890, 4897, 4944, 4965 `(*this).session_lock()` (BUG-103): `session_lock(&self)` (1732) blocks in `RecursiveRawGuard::new` while its `&self` is protected | the wait inside session_lock | borrow-only |

- R4 and R5 are new on f4d49008 (BUG-103). They are not in the PLAN entry. Before BUG-103, these walks were R-type
  readers *and* byte-level races; BUG-103 removed the race and left the borrow.
- **No forced overlap on S:**
  - the other `&self` getters that lock (useIncompleteDir 1891, shouldPauseAddedTorrents 2503) have no S caller outside
    a lock (callers: rpcimpl.rs:1941/2087, under the RPC lock; the API wrappers);
  - tr_udp.rs:553/632 run in setSettings__2, under the lock.

### 1.2 Window overlap: S holds the borrow, unlocked, while D may write at any moment

| id | reader (S, no lock held), (18a) | window | kind |
|---|---|---|---|
| R6 | net.rs:2047 `tr_netAccept(&tr_session)` from session.rs:4196 (4194), the listener callback | accept(2) + address reads | borrow-only |
| R7 | net.rs:1777 `tr_net_open_peer_socket(&tr_session)` from peer_io.rs:1308 `reconnect` (handshake.rs:773/782) | socket, setsockopt, bind, connect | borrow-only |
| R8 | session.rs:3723 `update_bandwidth(&self)` from the alt-speed task session.rs:6005-6006 (5953-5960) | alt_speeds_/settings_ reads | borrow-only |
| R9 | session.rs:7870 `verify_remove(&self)` (7823) from torrent.rs:5421, set_location_in_session_thread (unlocked) | **the wait on the verifier's condvar, verify.rs:649**: a whole piece check, so the longest window | borrow-only |
| R10 | every other S `&self` call on tr_session, `session_ref()` and `&*session` outside the lock: hundreds of sites (e.g. peer_io.rs:1291 `allowsTCP`, the mediators below) | each call | borrow-only, except the B rows |

- R10 is a class, not a list. Its members are covered by the form F1, which removes the writer. They are not covered
  one by one.
- **Not overlapping (the reader runs under the lock, so the locked writer cannot run):**
  - peer_io.rs:1075, reached from make_new_peer_connections under peer_mgr.rs:6907;
  - verify_remove from torrent.rs:4572, 4620 and 6298 (each under the lock);
  - update_bandwidth from setSettings__2 (5167);
  - the RPC handlers.

### 1.3 Byte-level races: S reads W1's bytes (`torrents_`) without the lock

These are also borrow pairs, because each one forms a `&tr_session` or a `&tr_torrents`.

| id | reader (S, no lock) | path | kind |
|---|---|---|---|
| B1 | session.rs:3820-3822 DHT mediator `torrents_allowing_dht` walks `torrents__2()` | tr_dht.rs:922, DHT announce timer | **a byte-level race** |
| B2 | session.rs:3852 and 3874 DHT mediator `torrents__2().get(id)` / `get__2(info_hash)` | DHT callbacks | **a byte-level race** |
| B3 | session.rs:3955-3956 LPD mediator `torrents()` (`&(*self.session_).torrents_` walk), 3919-3920 and 3999-4000 `get__2(digest)` | tr_lpd.rs:1105 announceUpkeep, LPD peer found | **a byte-level race** |
| B4 | torrent.rs:5393 `(*session).torrents_.get(id)` in set_location_in_session_thread | RPC set-location, queued to S | **a byte-level race** |
| B5 | session.rs:7944/7956 `cache_run`: `&(*this).torrents_` held across the whole Cache op, and `torrents_.get` | block writes and flushes on S (lock state per caller not verified) | **a byte-level race** where no caller lock is held |

- W2 (`torrent_queue_`) and W3 (`bandwidth_groups_`): no unlocked S reader was found.
  - The queue readers (torrent.rs:2018 and 4179) are reached from RPC or the BUG-103-locked candidate sort.
  - The group readers are RPC (locked) and `bandwidthGroupWrite`, which runs on D in tr_sessionSaveSettings.
  - So W2 and W3 are borrow-only.
- W4 changes no byte, so it is never a byte-level race.
- **Count:**
  - Byte-level races: N = 5 (B1-B5; the per-site lock state of B5's callers is not verified).
  - Borrow-only: M = 9 named (R1-R9), plus the R10 class.

### 1.4 Reverse direction: D holds a `&tr_session` while S writes (outside BUG-106 as ruled; the review's MUST 1)

**On D, inside init.** torrent.rs:4990 (protected), 5001, 5030 and 5051 (`session_ref()`) are shared borrows. They
overlap S's unlocked writes:
- session.rs:4960 `session_stats_.save_if_dirty()`;
- every SB `&mut` retag of a field on S, such as tr_utp.rs:331 `utp_timer.as_mut()`.

These are borrow-only. **F1 removes them** (init runs on S).

**On D, outside init (F1 leaves these in place):**
- **torrent.rs:5348**, the `tr_torrentNew` duplicate check `torrents_.get__2` on D *without the lock*. It reads against
  S's locked writes of `torrents_` (torrent.rs:4299 remove; the RPC torrent-add's W1). This is **a byte-level race**, as
  in upstream torrent.cc:1081. **F1 removes it**: the check runs inside the marshalled closure.
- **torrent_ctor.rs:600**, `session.shouldPauseAddedTorrents()` in `tr_ctorNew` (daemon.rs:334, 920). A protected
  `&tr_session` on D waits at session.rs:2503 while S holds the lock and writes (setSettings__2, RPC add). That is a
  forced overlap, borrow-only. Not fixed by F1. **Finding**, sec. 7.
- **daemon.rs:82** (from 98 and 859), `tr_sessionSaveSettings(&tr_session)`. It runs a long protected call (file I/O)
  on D. It reads `settings_` and `bandwidth_groups_` unlocked while S writes `settings_` under the lock (RPC
  session-set). That is **a byte-level race**, with upstream's form (session.cc:529). **Finding.**
- **daemon.rs:786 -> session.rs:7306** `tr_sessionReloadBlocklists` (SIGHUP). It writes `blocklists_` on D **without
  any lock**: `load_quiet(&mut)`. It runs the `emit_changed` observers (peer_mgr.rs:3681) on D. Meanwhile S reads the
  blocklists for every incoming or outgoing peer. That is **a byte-level race**, with upstream's form (session.cc:1835).
  **Finding.**

## 2. Forms

### F1 (closes BUG-106): `tr_torrentNew` off the session thread runs on the session thread; the caller waits
- **Where:** torrent.rs:5324. The current body becomes a private `tr_torrentNew_here_(ctor, setme)`. `tr_torrentNew`
  then does:
  ```rust
  let session = ctor.session();
  let mutex = SessionLoops::session_mutex(session as usize);
  if SessionLoops::am_in_session_thread(session as usize) == Some(false)
      && !mutex.as_ref().is_some_and(|m| m.held_by_current_thread())
  {
      // [deviation: torrent.596] BUG-106: ...
      let (tx, rx) = std::sync::mpsc::channel::<SendPtr<tr_torrent>>();
      let (ctor_p, dup_p) = (SendPtr::new(ctor as *mut tr_ctor), SendPtr::new(setme.map_or(null_mut(), |r| r as *mut _)));
      let queued = SessionLoops::run(session as usize, Box::new(move || {
          // SAFETY: the caller of tr_torrentNew blocks on `rx` until this closure has run or been dropped, so its
          // `&mut tr_ctor` and duplicate slot are live and not used by it meanwhile
          let (ctor, dup) = unsafe { (&mut *ctor_p.get(), dup_p.get().as_mut()) };
          let _ = tx.send(SendPtr::new(tr_torrentNew_here_(ctor, dup)));
      }));
      return if queued { rx.recv().map_or(null_mut(), |p| p.get()) } else { null_mut() };
  }
  tr_torrentNew_here_(ctor, setme)
  ```
  The registry calls are safe (`SessionLoops::run`, `am_in_session_thread`, `session_mutex`; session_thread.rs:852-891).
  They read no session byte. On S, or on a registry miss (construction or teardown), the call runs inline, as today.
- **Effect:** D writes no session byte. W1-W4 run on S, so they are serialized with every S reader:
  - R1-R10 and B1-B5 are closed;
  - the reverse rows inside init (sec. 1.4: 4990, 5001, 5030 and 5051, and the duplicate check 5348) are closed;
  - `tr_peerMgrAddTorrent` on D is closed.
- **The lock.** `init` still takes the lock (torrent.rs:4966). On S it is uncontended unless the curl thread holds it in
  `clamp`.
- **Production unsafe: +1** (the closure's re-forming of the caller's pointers). There is no new `unsafe fn`.
- **Lock order:**
  - It adds no lock edge. D holds no lock while it waits on `rx`: a caller that holds the session lock takes the inline
    path through the `held_by_current_thread` test, so a "D holds L, waits for S; S waits for L" cycle cannot form.
  - S never waits on D. The daemon's RPC callback only signals a StopHandle (RW-31e). The status timer posts to S and
    waits on S with a 5 s timeout.
  - The marshalled body is the existing body, with its lock taken recursively (RecursiveMutex) as today.
- **No hang on close:**
  - A closure queued after the loop has stopped is dropped unrun: `SessionLoops::missed`, or the queue drained in the
    thread's Drop, session_thread.rs:484. That drops `tx`, `rx.recv()` returns `Err`, and the caller gets null.
  - The daemon drops the watch dir (daemon.rs:891) before `SessionGuard` closes the session.
- **Behaviour change (DEV row).** The callbacks fired inside init run on S instead of the calling thread:
  - the completeness callback (BUG-86);
  - the queue-start callback;
  - the verify-done callback.

  Upstream documents those callbacks as session-thread callbacks.

### F2 (0 unsafe; the OWNER's first candidate; on its own it does not close BUG-106): lock before the borrow
- **R1:** tr_utp.rs:296-297 becomes `unsafe { let _l = tr_session::unique_lock(session); (*session).allowsUTP() }`.
  - Use `unique_lock` (raw, a registry lookup), **not** `session_lock(&self)`. The latter is itself the R5 shape.
  - The guard ends with the block, before `start_single_shot`.
  - Re-entry: `tr_utp_init` already holds initImpl's lock (recursive).
  - No new edge: the same lock allowsUTP takes. Amends DEV tr_utp.013.
- **R4:** session.rs:4869 becomes
  `let n_wanted = unsafe { let _l = tr_session::unique_lock(this); (*this).count_queue_free_slots(dir) };`.
  The lock at 4792 then re-enters without waiting.
- **R5:** session.rs:4880, 4890, 4897, 4944 and 4965 change `(*this).session_lock()` to `tr_session::unique_lock(this)`.
  - Each is already inside an `unsafe` block, so 0 unsafe.
  - The guards' extents are unchanged (BUG-103: none spans `tr_torrentStartNow`).
  - Amends DEV session.627.
- **R2 and R3:** the same form fits in their existing blocks (0 unsafe). It adds one recursive lock per UDP packet.
  Optional.
- **R6-R10 and B1-B5:** taking the lock at every S reader would make S hold the lock for nearly all of its work.
  - That is far from upstream.
  - For R9 it would mean holding the lock across the verifier wait. That is legal (4572, 4620 and 6298 already do it, and
    the verifier thread takes no session lock), but it extends the lock's hold time by a piece check.
  - So F2 is not offered for them.
- **Recommendation:** F1, plus F2 for R1 (as ruled), R4 and R5. Under F1, F2 changes no daemon interleaving. It keeps
  the "lock before the reference" rule of RW-19d (J/K) for library users who write under the lock from their own
  threads.

### Narrower borrow (considered, rejected)
- R1-R3 could read `settings_.utp_enabled` by raw field place under `unique_lock`, with no `&tr_session`. That is the
  same effect as F2, but it changes allowsUTP's 1:1 body. Rejected.
- R6-R8 could take `&tr_session__Settings` instead of `&tr_session`. That narrows the borrow to `settings_`, which W1-W4
  do not write. It closes the aliasing for those rows only. It costs 0 unsafe but makes signature deviations in net.rs
  and peer_io.rs, and it leaves R9, R10 and B1-B5. Not needed under F1.

## 3. Upstream form per reader

No reader below takes the session lock in upstream. The one exception is the one that runs under its caller's lock.

| reader | upstream | lock there? |
|---|---|---|
| R1 | tr-utp.cc:143-148 `restart_timer` -> `session->allowsUTP()` (session.cc:1683, a const getter with no lock; the Rust lock inside it is DEV session.605) | no |
| R2 | tr-utp.cc:84 | no |
| R3 | tr-udp.cc:139 | no |
| R4/R5 | session.cc:710-721 on_queue_timer -> 665 count_queue_free_slots; on_save_timer walk | no (DEV session.627 adds it) |
| R6 | session.cc:393-397 onIncomingPeerConnection -> net.cc:412 | no |
| R7 | peer-io.cc:239-252 reconnect -> net.cc:242. (peer-io.cc:165 new_outgoing runs under peer-mgr.cc:2819's lock) | no |
| R8 | session.cc:1210 AltSpeedMediator -> 160 update_bandwidth | no |
| R9 | torrent.cc:1099-1113 set_location_in_session_thread -> session.cc:2154 | no |
| B1/B2 | session.cc:213 DhtMediator::torrents_allowing_dht and the lookups beside it | no |
| B3 | session.cc:280 LpdMediator::torrents and the lookups | no |
| B4 | torrent.cc:1099ff (by `this`; the Rust id lookup is RW-19b) | no |
| B5 | cache.cc (session `torrents()` lookups) | no |
| writer | daemon.cc:242 `tr_torrentNew` on the daemon thread; torrent.cc:1067-1094 (duplicate check unlocked at 1081); init locks at torrent.cc:900-904 on the caller's thread | the writer locks; the readers do not, so upstream has the race (UPSTREAM row below) |

## 4. Miri models

- **The existing M5** (rw19d_model.rs:171-196, `#[ignore]`) is the base form of R1-R10. S holds a protected `&Sess`
  while W writes `groups` under the lock. It fails under SB and TB (C19d-miri-ignored.log on A106-C19d: SB "strongly
  protected", TB "write access ... forbidden", line 191).
- **M5 does not model either fix.**
  - Its S waits for W's write inside the borrow (`read_done`).
  - Under F1 that wait can never end (W's write runs on S).
  - Under F2 it deadlocks (S holds the lock that W needs).
- **New file:** crates/libtransmission/src/tests/bug106_model.rs (committed with this note; written, not run).
  - The test commit appends `pub mod bug106_model;` to src/tests/mod.rs; that line is not added here.
  - It has one schedule with two writer forms, so base and fix differ only in the form.

| case | form | SB | TB |
|---|---|---|---|
| `b106_m5_base_direct_write` (`#[ignore]`) | S borrows `&Sess` (protected) and waits until W has written `groups` under the lock | UB (protected SharedReadOnly popped) | UB (foreign write to a protected Frozen) |
| `b106_f1_marshalled_write` | same schedule; W sends the write to S and waits; S runs it after the borrow ends | clean | clean |
| `b106_f2_lock_first` | S takes the lock (outside `Sess`) before the borrow; W blocks on it and writes after S drops it | clean | clean |
| `b106_race_base_direct_write` (`#[ignore]`) | S reads `count` by raw place, no lock and no reference, after a Relaxed flag; W writes it under the lock | data race reported (no happens-before) | same |
| `b106_race_f1_marshalled_write` | the same read, with W's write marshalled to S | clean | clean |

- **Run** (heavy slot, container):
  - `MIRI_ONLY=bug106 scripts/miri.sh tests::bug106_model`, then again with `MIRI_TREE=1`;
  - each with `--ignored` for the two base cases.
- **Expected:**
  - the base cases fail for the reasons in the table;
  - the three fix cases are clean under both models;
  - natively, all five pass. The base cases are not UB-checked natively.

## 5. Container tests (real threads, no ASan/TSan needed): crates/libtransmission/src/tests/bug106_regress.rs

The test commit adds a test-only hook in session.rs, as BUG-103 did (`#[cfg(test)] bug106_hook(site, table)`, the
`BUG103_HOOK` pattern at session.rs:5708-5716):
- in `addTorrent` (session.rs:8381): it records whether the calling thread is the session thread;
- inside the walks of B1 (3822 loop) and B3 (3956 loop), and before the B4 lookup (torrent.rs:5393): it records
  `(by_id_ ptr, len)` and parks on the stall site.

- **T1 `bug106_add_runs_on_session_thread`.** `tr_torrentNew` from the test thread, as the daemon calls it.
  - Asserts the addTorrent hook saw `am_in_session_thread() == true`.
  - Base: `false`, so it fails. Fix: passes. Deterministic, no timing.
  - It covers every B row and every R row at once, because each of them needs the writer off S.
- **T2a/T2b/T2c** (B1 DHT walk, B3 LPD walk, B4 set_location lookup):
  1. Run the reader on S (`run_in_session_thread`) and park it in the hook **at the last element**. The slice reads are
     then done, so a base run reads no freed buffer after the release.
  2. A second thread, "the daemon", calls `tr_torrentNew` 10 times (the vectors reallocate) and then sets `added`.
  3. The test thread waits up to 2 s for `added`, then releases the hook. The hook records whether the table
     `(ptr, len)` changed during the park.
  4. Assert: not changed, and `added` was not set before the release.
  - Base: the adds take the lock (S holds none) and finish during the park, so both asserts fail.
  - Fix: the adds are queued behind the parked S, so the asserts pass. The adds finish after the release, and the add
    thread is joined only then.
  - The fix costs the 2 s negative window per case.
- **B2 and B5** have no separate test. They share B1's and B4's mechanism, and T1 covers them.
- **T3 (the reverse row 5348).** T1's hook also records the thread at the duplicate check: `true` after F1.
- **Where to run:** the Linux container. The base run of T2 parks at the last element and should not crash, but rule 7
  applies to any base run that may read freed memory.
- **Order:** module tests t-torrent and t-session, the bug103_regress tests, and rw19d_regress.
  - Under F1 the bug103 adds queue behind the parked timer. The test sets `added` only after its adds (which now wait),
    so each case still ends through its `BUG103_STALL` timeout path, as it does under BUG-103's lock today.
  - The fixer checks that these tests pass unchanged; they are Track B and must not be edited.

## 6. Commit plan, records, risks

1. **Test commit:**
   - bug106_model.rs (this file);
   - bug106_regress.rs with T1, T2a-c and T3;
   - the cfg(test) hook in session.rs and torrent.rs;
   - two lines in src/tests/mod.rs.
   - Base run: T1 and T2 fail (log `C106-base-fail.log`); Miri base cases fail under SB and TB.
2. **F1 commit:** torrent.rs `tr_torrentNew` (+1 unsafe). DEV torrent.596 (free on A106, A106-C100, -C102 and -C19d:
   the highest is 595). UPSTREAM_BUGS row: UB-torrent-next.
   - The row states that upstream's `tr_torrentNew` on a non-session thread (daemon.cc:242; the GTK client) mutates
     `torrents()`, the queue and the bandwidth groups under the lock, while the session thread reads `torrents()`
     without it (session.cc:213, 280; torrent.cc:1099ff).
   - It also states that the duplicate check at torrent.cc:1081 is unlocked.
   - The COORD assigns the number.
   - The commit amends addTorrent's `# Safety` text (session.rs:8379): "on the session thread", now true.
3. **F2 commit, R1:** tr_utp.rs:296-297 (0 unsafe). DEV tr_utp.013 amended.
4. **F2 commit, R4/R5:** session.rs:4869, 4880, 4890, 4897, 4944 and 4965 (0 unsafe). DEV session.627 amended.
5. **Records:**
   - PLAN-units-bugs BUG-106 gets the pair table of sec. 1, with 4990, 5001, 5030 and 5051 reclassified as D-side
     reads.
   - The RW-19d "Rests" and DEV session.625 sentence (review MUST 1) say "closed by BUG-106 F1 (commit)".
   - The UNSAFE booking: +1 production; tests +N (count on the formatted files).
   - The head run: T1/T2/T3 pass, the module tests pass, and Miri SB and TB fix cases are clean.

**Risks:**
- **Hang.**
  - **A caller that holds the session lock and then calls `tr_torrentNew` from another thread:** handled by the
    `held_by_current_thread` test (inline path).
  - **A caller on another thread that waits for something S does after S has queued behind it:** none found in the
    daemon. The tests that add off-thread while S is parked rely on timeouts (bug103_regress; T2).
  - **A closure dropped on close:** `recv` returns `Err`, and the caller gets null; no hang.
- **Close time.** Unchanged. The watch dir is gone before `tr_sessionClose`. An add queued just before close is dropped
  and returns null; the daemon logs "Couldn't add torrent file" and keeps the file for the next start.
- **Latency on S.**
  - One init (resume read, .torrent migration) now runs on S instead of D.
  - Today S already stalls for that time at its first lock taken during D's init.
- **Behaviour.** The callbacks fired in init move to S (DEV row).
  - Tests that create torrents from the test thread and expect a callback on that thread must be checked: t-torrent's
    completeness and verify tests.
  - None was found by name.

## 7. Findings outside BUG-106 (rule 12; not numbered here)
- **daemon.rs:786 -> session.rs:7306-7316.** SIGHUP's `tr_sessionReloadBlocklists` writes `blocklists_` on D with no
  lock, and runs the blocklist observers on D, while S reads the blocklists.
  - A byte-level race, plus RefCell use off-thread.
  - Upstream has the same form, session.cc:1835.
  - Proposed home: marshal it to S, as tr_sessionSet does.
- **daemon.rs:82** (called from 98 and 859): `tr_sessionSaveSettings` on D reads `settings_` and `bandwidth_groups_`
  with no lock while S writes `settings_` under the lock (RPC). A byte-level race.
- **torrent_ctor.rs:600** (from daemon.rs:334, 920): `tr_ctorNew` on D holds a protected `&tr_session` while it waits at
  session.rs:2503. This is the R1 shape in the reverse direction.
  - Proposed: run the whole `onFileAdded` session part on S. That one change in daemon.rs would also cover F1's daemon
    case.
- **session.rs:4880, 4890, 4897, 4944 and 4965, and 4792 (BUG-103, A106-C103).** BUG-103's new lock forms are themselves
  the forced-overlap shape: `session_lock(&self)` waits with a protected `&tr_session`. F2 above fixes them; this is for
  the BUG-103 reviewer.
- **session.rs:8379** (addTorrent `# Safety`): it says "the caller is on the session thread". That is false on the
  daemon path until F1.
