# BUG-103 Part B + BUG-106 + BUG-107: review of the joint design (worker 109-RJ, opus; read only, no builds)

Reviewed: docs/audit/batches/A106/BUG-103-106-joint-design.md (A106-D103 a07d81ff; code base f4d49008). Also read:
BUG-106-design.md (c36b39a8), BUG-103-code-review.md (a15349cd), D-19061/D-19062. Every line number below is at f4d49008
(a07d81ff adds only the design doc). I re-derived every claim I cite; nothing is taken from the note unchecked.

## Verdict: ACCEPT WITH CHANGES

Form B at the library entry `tr_torrentNew` (torrent.rs:5324) is the right choice and its core argument holds
(sections 2-4 below). Three MUSTs: G3's lock-first form keeps the UB shape the note uses to reject form A (M1); the
signature changes of G2/G3 run into Track B (M2); and the "complete table" leaves out the construction and teardown
windows, so "no off-S writer is left" is not true as written (M3).

## 1. MUST

- **M1. G3 (torrent_ctor.rs:596-605): lock-first does not close it. Marshal the ctor creation, or read raw field places.**
  - Under the proposed form, D still forms a protected `&tr_session` for the whole of `tr_ctor::new`. It does so through
    `let session = unsafe { &*session }` and again through `shouldPauseAddedTorrents(&self)` (session.rs:2497).
  - Holding the session lock serializes D only with the writers that also take the lock (RPC session-set,
    rpcimpl.rs:2378; `setSettings__2`, session.rs:5193). It does not serialize D with S's unlocked writes to other
    inline session bytes. Two examples:
    - session.rs:510: `advertised_peer_port_`, written from the port-forwarding timer with no lock.
    - session.rs:7313-7314: `blocklists_`, which G1 moves onto S and which is still written with no lock there.
  - That is the SB "protected tag popped" / TB "write to Frozen" shape. The note itself (sec. 1.5, R10) and D106 sec. 0
    use this shape to reject form A.
  - The reason the note gives for rejecting the marshal ("the ctor is used and freed on D") does not hold. The ctor can
    be built on S and its `Box<tr_ctor>` returned to D through the channel, as G2 returns its result. D then uses and
    frees it as today.
  - Accepted forms:
    - (a) Marshal `tr_ctor::new` to S, with the same inline bypass as `tr_torrentNew`.
    - (b) Under `unique_lock`, read the four settings by raw field place (`(*session).settings_.download_dir.clone()`,
      `should_start_added_torrents`, `peer_limit_per_torrent`, `should_delete_source_torrents`), with no `&tr_session`.
      This is a deviation from the 1:1 body and needs a DEV row.
  - (a) matches G2. Under either form, T-G3 asserts `am_in_session_thread()` (a) or "no `&tr_session` formed" (b), not
    `held_by_current_thread()`.
- **M2. Track B (rule 10): plan the signature changes of G2 and G3 explicitly.**
  - The commit plan (sec. 7, steps 4-5) changes `tr_ctorNew(&tr_session)` and `tr_sessionSaveSettings(&tr_session,..)`
    to raw pointers, with "callers ... tests".
  - Existing test files call them. `tr_ctorNew` is called at 38 call lines in 19 files under src/tests/ (bug103 1,
    bug54 1, bug86 2, c30_tor 2, rename_test 3, resume_test 5, rw10_webseed_golden 1, rw15a 2, rw15b 1, rw15c 1, rw18 7,
    rw19c 2, rw19c_wave2 1, rw20c 1, rw27 1, session_test 1, test_fixtures 3, torrent_metainfo_test 2, uns07r 1), plus the
    in-file tests at torrent_ctor.rs:938/965. `tr_sessionSaveSettings` is called at session_test.rs:874 and 987.
  - All of these are held by Track B. The D-19062 grant covers only session_test.rs:985 and :383.
  - The plan must do one of two things:
    - get an OWNER grant (D-647 pattern) that lists each call line, with each changed line recorded with its reason; or
    - keep the existing safe signatures and do the marshal at the daemon (the daemon.253 `raw_speed_on_session_thread`
      pattern), or add new raw entries that only the daemon uses.
  - For G2 and G3 the daemon-side marshal is the cheaper route: tr_ctorNew and tr_sessionSaveSettings have no other
    off-S production caller. This does not change the library-entry choice for `tr_torrentNew`, whose signature stays
    as it is.
- **M3. The off-S entry table is not complete. "No off-S writer is left once the BUG-101 ctor-window commit lands"
  (sec. 6) is false.**
  - The proposed "BUG-101 commit" only moves `bandwidthGroupRead` (session.rs:4611) into the init closure. D-19062
    defines BUG-101 as something else: the whole-object read and `Box::from_raw` at the end of the constructor, after the
    timers were armed. That move does not touch it.
  - These D-side writes or retags overlap S and are missing from the table:
    - The constructor after `register_session_loop` (session.rs:8286). `tr_rpc_server::new` (8305) queues the server
      start on S, and only then does D write `now_timer_`, `queue_timer_` and `save_timer_` (8309-8313) and arm them
      (8320-8324). The code's own SAFETY text calls this an "open race, BUG-98/F-1". Then come the constructor tail
      (BUG-101) and the EvTimer field writes from D (BUG-98).
    - Teardown: `tr_sessionClose`'s `Box::from_raw` (6694) while the curl thread may still read (BUG-100). Closures run
      on S during the drop (BUG-102).
  - Required changes:
    - List these rows with their units.
    - Restate the claim as "no off-S writer between init's return and close, once BUG-98/BUG-101/BUG-100 land".
    - Give the `bandwidthGroupRead` move its own home by a COORD ruling, not BUG-101.
    - Correct the move's reason. "Before any timer callback can observe the groups" is wrong: the timers are armed and
      the RPC start is queued before the init closure is posted, so a timer callback or an RPC can run on S before the
      groups are read. After the move this is serialized and is no longer a byte race, but it is not "before".

## 2. SHOULD

- **S1. daemon.rs:851 `tr_sessionConfigDirIsContended` is misclassified.**
  - The table row says "immutable, unchanged". The function calls `(*session).configDirIsContended()` (session.rs:5622
    -> 1772), which is a `&self` method, so it forms a protected `&tr_session` on D.
  - At 851, S is already running (timers armed, RPC started). This is the same reverse shape as M1.
  - Read the lock-status field by place instead. `tr_sessionGetConfigDir` (5607) already does this correctly: its
    `(*session).config_dir_c_.as_ptr()` borrows only the field.
- **S2. Deadlock: give G1 and G2 the same "caller holds the lock -> inline" bypass as `tr_torrentNew`.**
  - Otherwise a library caller that holds the session lock and calls `tr_sessionReloadBlocklists` or
    `tr_sessionSaveSettings` waits on S while any earlier queued S item that takes the lock (queue timer 4792/4880, RPC
    2378) waits on that caller.
  - The daemon never holds the lock, so it is not affected. The alternative is a `# Safety` clause "not called while
    holding the session lock".
  - `tr_sessionSet` and `tr_sessionLoadTorrents` have the same gap today: it is not new, but G1 and G2 should not copy it.
- **S3. Close and panic: "no hang" holds for a refused post, not for a session-thread panic.**
  - What I verified holds:
    - On a registry miss the closure is dropped on the caller (session_thread.rs:821-824, 870-871), so `recv` returns
      `Err` and the add returns null.
    - A closure that was pushed but never run is drained after the join (session_thread.rs:~488-491).
    - The watch dir is dropped (daemon.rs:891) before the guard closes the session (895 -> 95-100).
  - The gap: the build uses panic=unwind (no `panic = "abort"` in any Cargo.toml; only `TR_ASSERT` aborts,
    tr_assert.rs:94). After a panic on S, the queued closure lives on in the shared state until
    `tr_session_thread_impl::drop`, and only D's `tr_sessionClose` reaches that drop. D is then blocked forever in
    `rx.recv()`, and SIGTERM stops working too, because D's dispatch is what reads the signal self-pipe.
  - `tr_sessionSet` has the same exposure today. Write it into DEV torrent.596.
  - **Do not** "fix" it with `recv_timeout`. A timed-out caller would free the ctor while the closure still holds
    `ctor_p`/`dup_p`: a use after free.
- **S4. The `SAFETY` line of the +1 block must cover the ctor's non-`Send` contents.**
  - `tr_ctor::verify_done_callback_` is `Option<Box<dyn FnMut(*mut tr_torrent)>>` (torrent.rs:277), which is not
    `Send`.
  - Moving it to S is sound for two reasons: D is blocked for the whole closure, and the callback is stolen into the
    torrent and invoked on S today anyway. The SAFETY line must say this, not only "the caller blocks".
- **S5. Unsafe booking: "+3" covers the library only.**
  - The raw-pointer entries for G2 and G3, if kept, should be `unsafe fn`: that is the BUG-55a convention, and
    `clippy::not_unsafe_ptr_arg_deref` (correctness group) fires on a safe `pub fn` that dereferences a raw argument.
  - Then daemon.rs:82, 334 and 920 each need an `unsafe` block: up to +3 in the daemon crate.
  - Count both crates with `scripts/count-unsafe.sh` after rustfmt. With M2's daemon-side marshal the count changes
    again, so book it from the final form.
- **S6. After G2 and G3, remove `SessionRef::as_ref` (daemon.rs:57).** It has no production use left, and removing it
  stops future D-side `&tr_session`.
- **S7. Wrong numbers and words in the note.**
  - Session thread spawn: session.rs:8208, not 8246. Timer arms: 8320-8324, not 8358-8362. Registry registration: 8286.
  - Queue drain: session_thread.rs ~488-491, not 484.
  - `swarm_ptr()` has 31 non-`//|` hits outside src/tests/ and `swarm_of|swarms_` has 25 (the note says 21 and 16).
    Recount with in-file `cfg(test)` modules excluded, or drop the counts: under B they need nothing.
  - "A rehash is a use after free": any unsynchronized insert concurrent with a lookup is already a data race.
- **S8. Test plan details.**
  - B1's snapshot is one `collect` expression (session.rs:5861). The park hook must sit inside the iteration (a
    `cfg(test)` step in the iterator chain or in `tr_torrents::iter`); name the file and line in the task.
  - T-G2's "park" variant is redundant once the save runs on S. The thread-identity assertion is enough.
  - The watch-dir end-to-end test already exists (crates/daemon/tests/rw31e_daemon.rs:529, the `.added` rename), as does
    the SIGHUP test (rw25_daemon.rs:327). Name them explicitly in the head run.
- **S9. The thread list omits `tr-signals`** (daemon_posix.rs:62). It touches no session byte, but the text "signals add
  no thread" is wrong.

## 3. Verification of the OWNER's questions

1. **Form A vs form B, and where B goes.**
   - The counts are of the right order. I agree with B at the library entry, for the note's reasons:
     - all three callers pass through it: daemon.rs:359, rpcimpl.rs:1421 and session.rs:6814/6820;
     - `addTorrent`'s `# Safety` (session.rs:8378) then becomes true;
     - `tr_sessionSet` and `tr_sessionLoadTorrents` already marshal inside the library.
   - The only production caller of `add_swarm` is tr_peerMgrAddTorrent (peer_mgr.rs:4824), and its only caller is
     `addTorrent` (session.rs:8392). So B removes the `swarms_` writer from D, and no other off-thread `add_swarm` caller
     exists.
2. **How "the caller holds the lock" is detected, and whether that is race-free.**
   - `RecursiveMutex` stores `Owner{thread: Option<ThreadId>, depth}` under an inner `std::sync::Mutex` (conc.rs:230-240,
     acquire 296-314, release 316-323).
   - `held_by_current_thread` (conc.rs:290) compares `thread == Some(current().id())` under that inner mutex.
   - It is race-free for the question asked: only the calling thread can set the owner to itself or clear it, and
     `ThreadId`s are never reused.
   - The mutex is the same one `unique_lock` takes: the registry clone registered at session.rs:8286 is read by
     `session_mutex` (session_thread.rs:875), and `unique_lock` uses it first (session.rs:1720).
   - On a registry miss, both `am_in_session_thread` and `session_mutex` return None, so the call runs inline, as today.
3. **Deadlock.**
   - D holds no lock at 359: `onFileAdded` (daemon.rs:326-378) takes none.
   - S never waits on D. `on_rpc_callback` (daemon.rs:663) only signals the StopHandle. The verify thread posts and does
     not wait (verify.rs:474, 538). The curl thread's `clamp` (session.rs:4090) holds the lock only for a read.
   - The add body re-takes the recursive lock on S.
   - `tr_sessionClose`, the watch-dir handlers and SIGHUP reload all run on D, so they are sequential with an add that D
     is waiting on.
   - No new cycle for the daemon. The remaining gaps are S2 (lock-holding library callers of G1/G2) and S3 (an S panic).
4. **Close path.** Verified (S3): a refused post or an undrained queue gives `recv` -> `Err` -> null, which is the
   existing "Couldn't add" path (daemon.rs:359-361). There is no hang except after an S panic.
5. **The two new findings.** Both are confirmed.
   - peer_mgr.rs:3912 / 3947 (`swarms_` written on D, read unlocked on S): closed by B; there is no other writer.
   - session.rs:1817 `downloadDir()`: its only off-S caller is torrent_ctor.rs:598 through daemon.rs:334/920.
     rpcimpl.rs:1562/1887/1897 run on S. It is closed only by a correct G3 (M1).
6. **Unsafe +3.** See S5: +3 in the library, plus up to +3 in the daemon, depending on M2.
7. **The evidence plan.** It is achievable, with S8. The base fails are deterministic: the D-side add proceeds under the
   lock while S is parked unlocked. The ASan base runs go in the container (rule 7). The Miri M5 model and the daemon
   tests are present.

## 4. Off-session-thread entry table: my own derivation and the diff against the note

- **Method.**
  - I grepped `thread::spawn`, `thread::Builder`, `thread::scope`, `.spawn(`, `async_launch`, `packaged_task` and
    `pthread_create` over every crate's `.rs` files, excluding src/tests/, and checked each hit against the first
    `cfg(test)` line of its file.
  - I found no rayon, tokio or crossbeam dependency.
  - Every D-side call is in daemon.rs and daemon_posix.rs outside their test modules (daemon.rs 54-925, 1012).
- **Production threads:**
  - S: session_thread.rs:399
  - curl: web.rs:729
  - verify: verify.rs:624
  - UPnP: port_forwarding_upnp.rs:519
  - UDP-tracker DNS: announcer_udp.rs:917
  - makemeta: makemeta.rs:83 (not the daemon)
  - reaper: subprocess_posix.rs:46
  - **tr-signals: daemon_posix.rs:62** (missing in the note)
  - D: daemon main, daemon.rs:1012
  - All other hits are inside test modules: webseed 883/926, rpcimpl 2436, utils 2232, file_capacity 640, completion,
    slice, conc, sys, daemon.rs 1097/1134/1189.
- **The curl thread.** It calls only `now()` (wall clock, no session byte; session.rs:4137), `clamp` (locked) and `run`
  (a post) (web.rs:287, 331, 554). `fetch`'s mediator reads (web.rs:746-747) run on the caller (S). The values at
  723-724 are read at construction, on D.

| thread | entry | note's row | my finding |
|---|---|---|---|
| D | daemon.rs:846 init: the constructor after 8286 (8287-8313 field writes, 8320-8324 arms) and the tail (BUG-101) | only `bandwidthGroupRead` (4611), called "BUG-101" | **missing**: field writes and arms while S already runs the RPC start (8305) and timers; BUG-98 and BUG-101 open (M3) |
| D | daemon.rs:851 `tr_sessionConfigDirIsContended` | immutable, unchanged | **protected `&tr_session`** through `configDirIsContended(&self)` (S1) |
| D | daemon.rs:74/782 `tr_sessionGetConfigDir` | immutable | agree (field-place borrow only, 5607) |
| D | daemon.rs:66/785 `tr_sessionSet`; 86/924 `tr_sessionLoadTorrents`; 461 raw speed | marshal | agree (see "Findings outside" for LoadTorrents) |
| D | daemon.rs:70/786 reload | marshal (G1) | agree, plus S2 |
| D | daemon.rs:82 (98, 859) save | marshal (G2) | agree on the form; M2 on the signature; S2 |
| D | daemon.rs:334/920 `tr_ctorNew` | lock first (G3) | **insufficient** (M1); M2 |
| D | daemon.rs:337-377 ctor setters / free | ctor only | agree |
| D | daemon.rs:359 `tr_torrentNew` | form B | agree |
| D | daemon.rs:100/856 `tr_sessionClose` | marshal | agree for the close itself; **teardown rows missing**: 6694 `Box::from_raw` vs the curl thread (BUG-100); S closures during the drop (BUG-102) |
| tr-signals | daemon_posix.rs:62 | absent ("no thread") | add: touches no session byte |
| curl, verify, UPnP, DNS, reaper, C-API wrappers, S->D callback | as listed | agree |

**Completeness verdict:** the steady-state rows (after init returns, before close) are complete and correct, apart from
S1. The table is **not complete** for the construction window (8286-8324 and the constructor tail: BUG-98, BUG-101) or
for teardown (BUG-100, BUG-102). One thread is missing: tr-signals, which is harmless.

## 5. Upstream and records
- The upstream references check out: daemon.cc:242 is the direct `tr_torrentNew`, torrent.cc:1081 is the unlocked
  duplicate check, session.cc:1835-1838 is the unlocked blocklist reload, session.cc:529 is the unlocked save. The
  UPSTREAM rows UB-torrent-next and UB-session-next are justified.
- The correction to PLAN-units-bugs BUG-106 (torrent.rs:4990/5001/5030/5051 are D-side shared retags, not writes)
  agrees with D106 sec. 0.

## 6. Findings outside (rule 12; not fixed, not numbered)
- session.rs:6868-6884 `tr_sessionLoadTorrents` and session.rs:6676-6691 `tr_sessionClose` wait on a stack
  `shim::Promise` (`wait()`, conc.rs:490). If the post is refused (registry miss, session_thread.rs:870), the closure is
  dropped but the promise is never set or broken, so the caller blocks forever.
- The constructor's open window (session.rs:8306-8308 SAFETY text, "open race, BUG-98/F-1") is acknowledged in the code
  but not listed in the joint design's entry table (M3).
