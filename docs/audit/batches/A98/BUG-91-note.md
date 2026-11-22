# BUG-91 note (A98, worker 98-1)

Plan entry says session.rs; `registration()` and `registered_torrent_gone()` are in `crates/libtransmission/src/torrent.rs`.

## Paths off the session thread
`tr_torrentSetDownloadDir` (public API, torrent.rs ~5580) -> `set_download_dir(.., true)` -> seed branch -> `registration()` + `registered_torrent_gone()`; and `on_metainfo_completed` (reached from `tr_torrentSetMetainfoFromFile` and the magnet completion, which carry no session lock) -> same seed branch. Both then run `emit_pending_signals`, which also reads the table. All these reads were unlocked while the session thread may add/remove entries (`torrents_.add` in `addTorrent`, session.rs ~8521, under `init`'s lock; `torrents_.remove` in `start_stop_helpers::freeTorrent`, torrent.rs ~4247, under its own lock).

## Upstream verdict
Not the same bug. Upstream has no `registration()` / `registered_torrent_gone()` (they are the BUG-86 port deviation); upstream `recheck_completeness()` (torrent.cc:886, torrent.cc:1713) reads no table there. (Upstream has the related freed-torrent read after a completeness callback, which BUG-86 already covers.)

## Fix form
Read the table under the session lock (`session_lock()` / `tr_session::unique_lock`, recursive mutex, guard owns an `Arc`, borrows nothing) in `registration()`, `registered_torrent_gone()` and (review F1) `emit_pending_signals`. Both writers already run under the session lock (freeTorrent's own lock, init's lock around addTorrent), so no writer change. Chosen over moving the read to the session thread: `run_in_session_thread` is a non-blocking queue off-thread, so a synchronous read would need a channel wait that can hang at session shutdown; the lock keeps upstream's structure and order of effects. 0 extra unsafe (locks sit in existing unsafe blocks / the safe `session_lock`).
(The earlier RESIDUAL claim about `addTorrent` is withdrawn: its only caller `init` holds the lock, there was no race with a concurrent add, only the unlocked readers.) Other off-thread table readers (e.g. mediators via `torrents__2()`) are not in this unit.

## Test
`crates/libtransmission/src/tests/bug91_regress.rs` (registered at the end of tests/mod.rs; rustfmt then sorted the line into place). Two tests hold `session_lock()` on the test thread and run `registration()` / `registered_torrent_gone()` on another thread; a lock-taking read stays blocked 400 ms. Base: both FAIL (2 failed, the read returned at once). After: pass. Run in the Linux container: `cargo test -p libtransmission --lib -- bug91 registration torrent rw18 rw19 bug86` -> 139 passed, 0 failed. `cargo fmt --all --check` rc 0.
`registration` and `registered_torrent_gone` became `pub(crate)` for the test.

## Unsafe
Production 1190 -> 1190, tests 758 -> 758 (new test file has 0 unsafe); total 1948 unchanged.

## Changed existing test lines
None.

## Follow-up (A98, worker 98-4): addTorrent table write (superseded by review F3)
The `session_lock()` line added to `addTorrent` was a re-entrant no-op (the only caller `init` holds the lock) and is removed by review F3; the contract is now in the `# Safety` doc.

## Review fixes (A98, worker 98-7; docs/audit/batches/A98/BUG-91-code-review.md)
- F1: `emit_pending_signals` (torrent.rs): both table reads (registered check, re-lookup after each emit) take `tr_session::unique_lock(session)` statement-scoped inside the existing unsafe blocks, tag `[deviation: torrent.590]`. New test `bug91_emit_pending_signals_reads_table_under_session_lock` (same shape; empty queue, the registered read runs before the first pop). Pre-fix: FAILED (400 ms assertion, `Actual: false`); post-fix: passes.
- F2: comment tags at `registration()` / `registered_torrent_gone()` retagged torrent.590 -> torrent.594. DEVIATIONS.md not edited. Rows the paperwork worker must write: `CORRECTION torrent.594 | BUG-91 (A98): registration() and registered_torrent_gone() read the session table under the session lock (statement-scoped guard, re-entrant); they are reached off the session thread through tr_torrentSetDownloadDir and the metainfo completion. Same calls, same order.` and `CORRECTION torrent.590 | BUG-91 (A98): emit_pending_signals' two table reads (the registered check and the re-lookup after each emit) hold the session lock (statement-scoped guard, re-entrant, never across an emit); reached off the session thread through the same paths. Same calls, same order.`
- F3: the `freeTorrent` guard is reverted (base line restored, SAFETY line extended per the review); the `addTorrent` lock is removed and the `# Safety` doc states the caller holds the session lock (session.rs change limited to addTorrent).
- F4: this note and PLAN-units-bugs.md BUG-91 corrected (writers already locked, RESIDUAL withdrawn, `emit_pending_signals` added to Where).
- F5: `registered_torrent_gone` uses `tr_session::unique_lock(session)` (no `&tr_session` formed). `registration()` keeps the pre-existing `self.session_ref()` reference; recorded for the rustify stage.
- F6: both older tests join only after `recv_timeout` succeeded.
Changed existing test lines: only the two `EXPECT_EQ!(..recv_timeout..); let _ = h.join();` pairs in the BUG-91 tests (F6, no weakening: the same assertion, join guarded). Unsafe: unchanged (production 1190, tests 758, total 1948; `unique_lock` sits in existing unsafe blocks, the freeTorrent unsafe block is the base form).
