# BUG-91 code review (A98, worker 98-5)

Scope: `git diff 91609e5c 01e97325` (commits 0a51c9ea, 01e97325) on A98-B91. Reviewed by reading only (no cargo, no docker).
Upstream compared: `upstream/libtransmission/torrent.cc` (freeTorrent :584-604, recheck_completeness :1808-1812,
tr_torrentSetDownloadDir :1209-1217), `session.cc` (addTorrent :2315-2321).

## Verdict: ACCEPT WITH CHANGES

Must-fix: F1, F2. Should-fix: F3-F6.

## What was checked and holds

- Table writers. `tr_torrents` is mutated only by `add` (torrents.rs:415, a `Vec::push` that may reallocate, so an unlocked
  concurrent `get` is a real data race) and `remove` (torrents.rs:431). Their only callers are `tr_session::addTorrent`
  (session.rs:8523, only caller `tr_torrent::init`, torrent.rs:5201) and `start_stop_helpers::freeTorrent`
  (torrent.rs:4247, callers tr_torrentRemoveInSessionThread :4751 and a test :8448). Both already ran under the session
  lock on the base: `init` holds `_lock` from `init_dirs_` (torrent.rs:4926/5199, upstream init's `unique_lock()`), and
  `freeTorrent` holds `lock` from torrent.rs:4211 to its end (upstream torrent.cc:586). So the writers were locked before
  this unit; the real fix is the reader side in `registration()` / `registered_torrent_gone()`, which is correct.
- Deadlock / lock order. Each new guard is statement-scoped around one `get` (or one add/remove) and calls nothing else
  while held; no client callback, emit, `run_in_session_thread` wait or other mutex runs under it. The other mutexes in
  the crate (rpc_func_, ip_cache, error_c_, log, completion state_, handshake pool) are leaf locks; none is held at a
  `registration()` call, so no inversion. On the session thread every `registration()` call (torrent.rs:945, 1926, 2951,
  3974, 4431, 4885, 6555, 6844, 7617) directly precedes a call that takes the same session lock upstream
  (recheck_completeness torrent.cc:1812, set_files_wanted, start), so the session thread takes no lock where upstream
  would not already take it: a client that holds tr_sessionLock while waiting on the session thread (tr_sessionClose,
  tr_sessionSet, tr_sessionLoadTorrents waits at session.rs:6889/5756/7098) deadlocks already upstream; no new class.
  Shutdown: closeImplPart1 frees torrents through freeTorrent on the session thread with the lock already held
  (re-entrant); no new wait.
- Regression tests: fail on the base for the right reason (the unlocked read returns at once and the 400 ms
  `recv_timeout(..).is_err()` assertion fails); after the fix the read cannot finish while the test holds the lock, so
  the first assertion cannot flake. Bounded waits (400 ms, 20 s) except the join (F6).
- `pub(crate)` on `registration` / `registered_torrent_gone`: needed for `crate::tests::bug91_regress`, true, no wider reach.
- SAFETY texts: true (guard owns an `Arc` clone; the session outlives its torrents). See F5 for one form issue.
- `//|` lines: no `//|` line removed or moved (`git diff 91609e5c 01e97325 | grep -c '^-//|'` = 0); new lines sit under
  the matching upstream lines.
- Order of effects: unchanged (only locking added around existing reads/writes; same calls, same order).

## Findings

### F1 (High, must-fix) `emit_pending_signals` keeps the same unlocked table reads on the same off-thread paths
torrent.rs:2875 (`let registered = !session.is_null() && unsafe { (*session).torrents_.get(id) } == tor;`) and
torrent.rs:2896 (`tor = unsafe { (*session).torrents_.get(id) };`). Both off-thread paths this unit names run
`tr_torrent::emit_pending_signals(this)` right after the BUG-86 gone check: `set_download_dir` seed branch
(torrent.rs:7623, reached from the public tr_torrentSetDownloadDir on any thread, upstream torrent.cc:1209 takes no lock)
and `on_metainfo_completed` (torrent.rs:4891). So the race the unit closes in `registration()` is still open two lines
later on the same path, against the same writers.
Change asked: in `emit_pending_signals`, take the session lock statement-scoped around both reads, inside the existing
unsafe blocks (0 extra unsafe), never across an emit:
- :2875 -> `let registered = !session.is_null() && unsafe { let _lock = tr_session::unique_lock(session); (*session).torrents_.get(id) } == tor;`
- :2896 -> `tor = unsafe { let _lock = tr_session::unique_lock(session); (*session).torrents_.get(id) };`
with a `// [deviation: torrent.590] BUG-91: ...` line (this function is the torrent.590 row) and a third test in
bug91_regress.rs in the same pattern: hold the session lock, call `tr_torrent::emit_pending_signals(addr as *mut tr_torrent)`
on another thread for a registered torrent with an empty queue (the :2875 read runs before the first pop), assert it does
not return within 400 ms, drop the guard, assert it returns. Update the note's "Paths off the session thread" and the plan
"Where" accordingly. (If the COORD rules it out of scope, it needs its own unit before BUG-91 is closed as "race closed".)

### F2 (Medium, must-fix) wrong deviation row on the reader comments; no ledger row
torrent.rs:2913 and :2926 tag `[deviation: torrent.590]` (the signal-queue row, DEVIATIONS.md:2141).
`registration()` / `registered_torrent_gone()` are the BUG-86 code of row `torrent.594` (DEVIATIONS.md:2146; :2923 already
carries that tag). No CORRECTION row records BUG-91.
Change asked: retag both comment lines to `[deviation: torrent.594]`, and add (worker or COORD, whoever owns DEVIATIONS.md
in A98) `CORRECTION torrent.594 | BUG-91 (A98): registration() and registered_torrent_gone() read the session table under
the session lock (statement-scoped guard, re-entrant); they are reached off the session thread through
tr_torrentSetDownloadDir and the metainfo completion. Same calls, same order.` If F1 lands, add the matching
`CORRECTION torrent.590 | BUG-91 (A98): emit_pending_signals' two table reads ...` row.

### F3 (Low, should-fix) the two writer locks are redundant re-entrant no-ops; revert them to keep 1:1 structure
- torrent.rs:4243-4248 (freeTorrent): `lock` from :4211 (upstream torrent.cc:586) is held across the remove, so the new
  guard adds nothing, and its `[deviation: torrent.590]` tag books a deviation with no effect.
  Change asked: restore the base line `unsafe { (*session).torrents_.remove(&*tor, tr_time()) };` and extend its SAFETY
  line to `// SAFETY: session is live, as upstream; the write runs under \`lock\` taken above (as upstream), the lock the off-thread table reads in \`registration\` take (BUG-91)`.
- session.rs:8521-8522 (addTorrent), question (6): the lock is correct (recursive; dropped at the end of the block before
  `torrent_queue_.add` and `tr_peerMgrAddTorrent`; the only caller `init` already holds it, so it never blocks and cannot
  invert), but it should not stay: upstream session.cc:2315 has none, the line carries no deviation tag, and the
  protection belongs in the contract. Change asked: remove the two lines and amend the `# Safety` doc at session.rs:8516
  to `... the caller is on the session thread and holds the session lock (tr_torrent::init does, as upstream); the table
  write relies on it (BUG-91: off-thread readers take that lock)`. If the COORD prefers to keep a defensive lock, keep it
  but tag it `[deviation: session.607]` and add a CORRECTION row; do not keep it untagged.

### F4 (Low) note and plan text misplace the remove write
docs/audit/batches/A98/BUG-91-note.md ("Paths off the session thread", "Fix form") and PLAN-units-bugs.md:593 ("Where")
say the remove write is in `tr_torrentRemoveInSessionThread` and that the fix makes it take the lock. It is in
`start_stop_helpers::freeTorrent` (torrent.rs:4208), which already held the session lock (torrent.rs:4211, upstream
torrent.cc:586); likewise `addTorrent` was already under `init`'s lock. Change asked: correct both texts ("both writers
already run under the session lock: freeTorrent's own lock, init's lock around addTorrent"), and per F3 drop the
"RESIDUAL" race claim for `addTorrent` (there was no race with a concurrent add on the base, only the unlocked readers).

### F5 (Low) `registered_torrent_gone` forms a whole `&tr_session` off the session thread
torrent.rs:2929 `(*session).session_lock()` auto-refs `&tr_session` for the method call while the session thread may hold
a `&mut tr_session`. The raw form exists for exactly this (D-081, UNS-02): `tr_session::unique_lock(session)`
(session.rs:2020, `addr_of!` on the mutex field only).
Change asked: `let _lock = tr_session::unique_lock(session);` at :2929 (same unsafe block, 0 extra unsafe). In
`registration()` (torrent.rs:2917-2918) the `self.session_ref()` reference is pre-existing (the base read used it); leave it,
record it for the rustify stage.

### F6 (Low) test join is unbounded
bug91_regress.rs:35 and :57 `let _ = h.join();` run even when the 20 s `recv_timeout` failed; if a later change makes the
read deadlock, the EXPECT is non-fatal and the join then hangs the test binary (CI hang instead of a failure).
Change asked (both tests): `let r = rx.recv_timeout(Duration::from_secs(20)); EXPECT_EQ!(Ok(true), r); if r.is_ok() { let _ = h.join(); }`
(`Ok(false)` in the second test). Note for the evidence only: on the base the failure needs the spawned thread to run
within 400 ms; on a heavily loaded host the base could pass spuriously. Post-fix the test cannot flake.
