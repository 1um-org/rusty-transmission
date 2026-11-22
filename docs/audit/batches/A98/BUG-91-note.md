# BUG-91 note (A98, worker 98-1)

Plan entry says session.rs; `registration()` and `registered_torrent_gone()` are in `crates/libtransmission/src/torrent.rs`.

## Paths off the session thread
`tr_torrentSetDownloadDir` (public API, torrent.rs ~5580) -> `set_download_dir(.., true)` -> seed branch -> `registration()` + `registered_torrent_gone()`; and `on_metainfo_completed` (reached from `tr_torrentSetMetainfoFromFile` and the magnet completion, which carry no session lock) -> same seed branch. Both read `session.torrents_` (`get(id)`) with no lock while the session thread may add/remove entries (`torrents_.add` session.rs ~8521, `torrents_.remove` torrent.rs ~4233).

## Upstream verdict
Not the same bug. Upstream has no `registration()` / `registered_torrent_gone()` (they are the BUG-86 port deviation); upstream `recheck_completeness()` (torrent.cc:886, torrent.cc:1713) reads no table there. (Upstream has the related freed-torrent read after a completeness callback, which BUG-86 already covers.)

## Fix form
Read the table under the session lock (`session_lock()`, recursive mutex, guard owns an `Arc`, borrows nothing) in `registration()` and `registered_torrent_gone()`; the table write in `tr_torrentRemoveInSessionThread` (`torrents_.remove`) takes the same lock. Chosen over moving the read to the session thread: `run_in_session_thread` is a non-blocking queue off-thread, so a synchronous read would need a channel wait that can hang at session shutdown; the lock keeps upstream's structure and order of effects. 0 extra unsafe (locks sit in existing unsafe blocks / the safe `session_lock`).
RESIDUAL (needs COORD ruling, file not mine): the other writer, `addTorrent` (session.rs ~8521 `(*this).torrents_.add(tor)`), does not hold the lock yet, so an off-thread read can still race a concurrent add. One line in its existing unsafe block: `let _lock = (*this).session_lock();` before `torrents_.add`. Other off-thread table readers (e.g. mediators via `torrents__2()`) are not in this unit.

## Test
`crates/libtransmission/src/tests/bug91_regress.rs` (registered at the end of tests/mod.rs; rustfmt then sorted the line into place). Two tests hold `session_lock()` on the test thread and run `registration()` / `registered_torrent_gone()` on another thread; a lock-taking read stays blocked 400 ms. Base: both FAIL (2 failed, the read returned at once). After: pass. Run in the Linux container: `cargo test -p libtransmission --lib -- bug91 registration torrent rw18 rw19 bug86` -> 139 passed, 0 failed. `cargo fmt --all --check` rc 0.
`registration` and `registered_torrent_gone` became `pub(crate)` for the test.

## Unsafe
Production 1190 -> 1190, tests 758 -> 758 (new test file has 0 unsafe); total 1948 unchanged.

## Changed existing test lines
None.

## Follow-up (A98, worker 98-4): addTorrent table write
`addTorrent` (session.rs, the RESIDUAL above) now takes `let _lock = (*this).session_lock();` inside its existing unsafe block, directly before `torrents_.add`; the guard drops at the end of that block, before `torrent_queue_.add` and `tr_peerMgrAddTorrent`, so no other callee runs under it. 0 extra unsafe (production, tests and total unchanged: 1948).
Lock order: the table is a plain field, not a mutex; `addTorrent` is reached only from `tr_torrent::init`, which already holds the same recursive session lock (`init_dirs_` returns it, held until `init` ends), so the new acquire is a re-entrant no-op there and takes no other mutex while holding it. No inversion possible (the lock is the outermost one on that path, and nothing is held at the call that a session-lock holder takes in the other order).
Test: no new test. The only caller, `init`, already holds the session lock, so a `tr_torrentNew` on another thread while the test holds the lock blocks in `init_dirs_` on the base too (it would pass before the fix); driving `addTorrent` directly would need a second, unregistered torrent added to a live session table (a duplicate or half-initialised entry that `peer_mgr` and teardown then trip over). The change is a defensive lock for the table writer where a future caller might not hold it; the existing bug91 tests are the evidence the lock scheme holds.
