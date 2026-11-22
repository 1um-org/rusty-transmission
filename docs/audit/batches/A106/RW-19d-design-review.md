# RW-19d design review (106-RD19d, opus, read only)

Reviewed: docs/audit/batches/A106/RW-19d-design.md (A106-D19d 2852be97), against the code at 15212a09, RW-19d-reach.md,
upstream/libtransmission/session.cc, D-19045/D-19050, D-695, D-19062 and the OWNER notes in a106-notes (D19d rulings:
Q1 +6 form with the lock in `tr_blocklistSetEnabled` if this review confirms no new edge; restart_timer one block
per operation; Q2 granted; F-1 = BUG-103). Every claim below was re-derived from the code; line numbers are at 15212a09.

## Verdict: ACCEPT WITH CHANGES

The per-item forms A-J are sound and minimal; none forms a whole-session `&mut` that `clamp` (web.rs:338 ->
session.rs:4031-4043, field-place `&(*session_).torrents_` read under the lock) can overlap. The must-fix items are in
the Miri model (it would report UB for a reason production lacks), the S4 closed-contract text, the A -> B coder
dependency, the K form after the OWNER ruling, and a DEV-number collision.

## Must fix
1. **Miri model: the lock must live outside `Sess`.** Sec. 4.1 puts `lock: std::sync::Mutex<()>` inline in `Sess`.
   In production the session mutex is a heap `Arc<RecursiveMutex>` (session.rs:1666-1676): `clamp` gets it from the
   `SessionLoops` registry and reads no session byte to lock. With the lock inline, thread C's `lock()` is an atomic
   write into the bytes of S's protected `&mut Sess`. So M4 (lock first, then `&mut Sess`, with C blocked on the lock)
   reports UB under SB, and very likely under TB too (a foreign write to a protected Reserved). M4 is expected clean
   and models J. M1's UB would also come partly from the lock bytes, not only from the `torrents` read. Fix: use
   `lock: Arc<Mutex<()>>`, cloned out before the threads start (or a static), and keep the `inside`/`read_done`
   flags outside `Sess`. C reads by a shared field place, `(&(*p).torrents).len()`, as `bandwidth_share` does.
2. **K follows the OWNER's +6 form.** The review confirms there is no new lock edge and no re-entrancy problem:
   - `tr_blocklistSetEnabled` (7148) has no production caller (tests only: blocklist_test:112/240,
     session_test:397, rw18_regress:763/1433/1466).
   - The two production sequences that run the same quiet call + `emit_changed` already hold the session lock: the
     RPC row (rpcimpl.rs:1850-1851, under `tr_rpc_request_exec`'s lock at 2377) and setSettings (5187-5188). So the
     only production observer (peer_mgr.rs:3678 -> `on_blocklists_changed` 3791, no marshal and no wait) already runs
     under the lock.
   - `RecursiveMutex` re-entry covers callers that hold the lock.

   Form: `let _lock = tr_session::unique_lock(session);` as the first statement inside the existing block. It spans
   the quiet call and the emit, as the RPC and setSettings paths do. It costs 0 unsafe; the line is port-only, with
   no `//|` line and a DEV row. `set_blocklist_enabled_quiet` keeps `&mut self`. Drop K's (R) form, the rpcimpl:1850
   edit, session.rs:1925-1938/5187 and the :383 test line from sec. 2K, 6 and the ledger. Ledger: C +3, H +3, total
   **+6**. Extend H1's hook to the K site: record the lock as held just before 7157.
3. **S4 closed-contract text (sec. 5) is not true as written.**
   - (a) It lists getBandwidthGroup among "the session thread's unlocked paths". It is reached on the daemon thread
     under the lock (`tr_torrent::init` -> torrent.rs:6994) or from RPC under the lock. Say instead "uses field places
     only (bandwidth_groups_, top_bandwidth_), under the lock".
   - (b) Add tr_blocklistSetEnabled to the "formed only under the session lock" list.
   - (c) Class 2 is missing. initImpl_head (4879) and bandwidthGroupRead (3560 on the init caller thread) form a
     whole-session `&mut` without the lock. Add a clause: "during init, before any torrent or fetch exists, so the
     curl thread is idle" (reach sec. 2, rows 116-117).
   - (d) The text holds only because S4 gives `tr_web` its own boxed mediator. At 15212a09, `clamp`'s `&self` is the
     session field `web_mediator_` (session.rs:3328, 8087-8088), and `self.session_` is read before the lock. Say
     "the curl thread reads no session byte outside the lock (S4's owned mediator)".
   - (e) BUG-101 is named wrongly. Per D-19062 it is "session.rs 8133-8143 whole-object read and `Box::from_raw` after
     the timers were started at 8111-8115", not "the curl thread starts in the constructor". BUG-100 (6503
     `Box::from_raw` before the `web_` join) is named correctly. A106-D100 (69e566ef) now exists, so the landed form
     can name the commits.
4. **Coder dependency.** Coder B's `update_bandwidth(&self)` (session.rs:3666, D) compiles only after coder A's
   bandwidth.rs:261/318 become `&self`. Sec. 6 must state the order: A lands before B's "D+G+getAll" commit (or B
   carries the two bandwidth lines). The rest is disjoint: A has net, peer_io, tr_utp and bandwidth; B has session,
   torrent, rpcimpl, shim/conc and rw19d_regress; T has rw19d_model and mod.rs.
5. **DEV numbers.** session.618 and 619 are already taken by BUG-100 and BUG-101 on A106-D100 (a106-notes line 35).
   The COORD renumbers session.618-620 at coding.

## Should fix
- S1. M5 and R1 claim "TB clean". That is not established: a foreign write next to a protected `&Sess` can be UB
  under TB too, depending on whether the bytes were accessed through the borrow. Record what Miri reports, and keep
  the claim out of the DEV and contract text until it has run.
- S2. F-1 (BUG-103) lines and order:
  - The save-timer snapshot is at **4854**, not 4857.
  - Other unlocked readers on the session thread: 3795, 3817, 3836, 3861, 3941 (mediators), 4720, 4805/4810, 5723,
    6355, 6996, 7763.
  - The daemon thread reads too: torrent.rs:5347, `get__2` in `tr_torrentNew` without the lock (upstream
    torrent.cc:1081).
  - addTorrent's `# Safety` (session.rs:8170) says the caller is on the session thread. The watch-dir path
    (daemon.rs:359) breaks it.
  - BUG-103's lock commit edits 4799/4854, so it must be ordered against B's E+F+I commit.
- S3. torrent.rs:6990 (`session_ref().top_bandwidth_`, a whole-session `&` in H's function) stays a Q6 rest under the
  +6 cap. Say so in H's record.
- S4. The sec. 5 text says "in production every such caller holds the lock". Write "in this repository's production
  code": embedder callbacks, such as the alt-speed function at 5873, are not covered.

## Checks that hold
- **Class 4.** Upstream takes the lock only at session.cc 348, 466, 612, 756, 798 and 1870. A grep of the 38
  setters plus tr_sessionGetAllTorrents outside tests and rpcimpl finds only doctests and test-module calls
  (announcer_http.rs:1472/1486 are in `#[cfg(test)]`).
- **J.** The only production caller of `useIncompleteDir__2` is rpcimpl.rs:1942, under the lock, and the wrapper has
  no production caller. Taking the lock earlier adds no edge.
- **A, B, G, I.** The bodies only read (`limit_reached`, `allowsTCP` and `bind_address` take `&self`;
  `get_matching(&self)` is at torrents.rs:182).
- **E and F.** The fields are `session_stats_` (3346) and `open_files_` (3343), and `stats__2` exists (2274).
- **Lock order.** The web state lock is dropped before `multi.perform()`.
- **Test lines.** session_test.rs:985 sits in an `unsafe` block, with `session: *mut` (978).
- **H1 and N1.** They are well formed and fail or pass as claimed.

## Answers to Q1-Q6
- **Q1:** +6 (C +3 with one block per operation; H +3; K 0 by lock). No new edge (must fix 2).
- **Q2:** only :985 is needed. :383 is not needed under +6.
- **Q3:** take the lock first, at 0. Agreed.
- **Q4:** accept bandwidth.rs. The band is behind its mutex, and `unused_mut` is allowed crate-wide (lib.rs:8), so
  the `let mut` bindings in locked tests do not warn.
- **Q5:** F-1 is real. `tr_torrents` holds `Vec`s (torrents.rs:238-242), and a `push` or `insert` in `add` (421-425)
  can reallocate while the session thread iterates: a use-after-free. Upstream has the same shape (torrent.cc:904/932;
  session.cc:723/747). It is now BUG-103, lines in S2.
- **Q6:** record the leave list as rests. Do not call them "SB-only" until S1's run.
