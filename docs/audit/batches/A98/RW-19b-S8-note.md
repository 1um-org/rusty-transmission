# RW-19b S8 note (A98, worker 98-11)

Design: `RW-19b-S8-design.md` as amended by `RW-19b-S8-design-review.md` (F1-F11). OWNER D-10403: form K, S8a/S8b/S8c,
production cap +11 (S8a +2, S8b +4, S8c +5). Base 039ab517. Container: `rusty-transmission/dev:latest`, worktree at
`/w`, `CARGO_TARGET_DIR=/w/target/linux` (ASan: `/w/target/linux-asan`, nightly, `-Zsanitizer=address`). Logs under
`ci-logs/A98-S8a-*`. Status: **S8a done; S8b and S8c not started** (handover `worker-98-11-handover.md`).

## S8a

### Commits
- d57a28fa goldens G27a, G27b, G28, GCL, G25v (base form), pass on base, killed on base.
- 4aa1a743 BUG-93 regression test (B-RF) + cfg(test) swarm seam; fails on base.
- (next commit) S8a code + call lines + G26r + this note.

### Changes (production)
- cache.rs: `torrent_of` (`&mut`) -> `torrent_ref` (`&`); new `WriteFailure { tor_id, error, resume: Option<id> }` (F7)
  and `CacheFail { Io, Write }`; every method returns `Result<(), CacheFail>`; `write_span`/zero-limit `write` do the IO
  with `tr_ioWrite_io` and return a failed write with nothing else done; `flush_biggest` sets `resume = caller` for
  another torrent's span (cache.009) and returns it; new `resume_after_failure` (log, discard, `trim(caller)`); `read`
  returns the flush failure. i32 adapters errno-only (Write -> its code; `read_block_slice` -> EIO), doc says so (Q6).
- session.rs: new `cache_run` executor (one block; F5: no second unwrap, and the first is a let-else: no Cache = nothing
  cached, returns 0, so a queued R2 step after session close is a no-op), `cache_write_block` (None data -> EINVAL instead
  of the old `expect` panic, L2), `cache_flush_file` (own `tor` until S8b), `cache_read` (R2 in the F3 form: the queued
  closure is `cache_run(sp.get(), move |_, _| Err(CacheFail::Write(f)))`; no Cache -> EIO instead of unwrap).
  `tr_sessionSetCacheLimit_MB` -> `cache_run(set_limit_in)`; `flush_torrent_files` -> `cache_run(flush_torrent_own)`;
  `close_torrent_files(this, tor_id)` (upstream id form; discard via `if let Some`); `close_torrent_file` ->
  `cache_flush_file` + fd close.
- inout.rs: `pub unsafe fn tr_ioWrite(tor: *mut ..)` (`# Safety`, one block spanning the unmoved `//|` lines);
  `tr_ioWrite_failed(&mut, &err) -> bool` (no stop); recalculate_hash -> `tr_session::cache_read` (block gone).
- torrent.rs: `stop_mut` removed; 4 call lines of `close_torrent_files` pass the id; torrent.557 comment texts updated.
- peer_msgs.rs: `client_got_block` -> `cache_write_block(session ptr, ..)` (no whole-session `&mut`, 26d);
  `add_next_block` -> `cache_read` (block gone).
- webseed.rs (S9 Q2, review F2): `Step::CacheWrite { block, data }` (enum :193 hunk, `run_steps` :278 arm, `on_block`
  552-565): `on_block` unsets, pushes CacheWrite then Publish; the write runs after the webseed borrow ends, order
  unset -> write -> publish as webseed.cc:392-394. The lookup borrow is now shared. 0 unsafe. These three hunks are the
  ones review F2 names as outside S9's lines; S9 integrating second keeps `Step::CacheWrite`.
- peer_mgr.rs: `#[cfg(test)]` seam at the file end (`tr_swarm::test_peer_ptrs`, `test_create_bit_torrent_peer`), used
  only by the BUG-93 test (the swarm's peers and handshake helper are private). 0 unsafe.

### Goldens and mutation kills (all in tests/cache_session_thread_test.rs)
| golden | base (d57a28fa) | mutation, base | mutation, S8a |
|---|---|---|---|
| G27a cacheS8OwnTrimErrorStopsOwner | pass | M27a (stop_mut removed in tr_ioWrite_failed): killed (logs [open], len 3) | M27a' (cache_run skips the error step): killed |
| G27b cacheS8OtherTorrentTrimErrorOrder | pass | M27b (cache.009 branch off): killed (rc 20) | M27b' (resume before error step): killed (order) |
| G28 cacheS8IoWriteErrorStopsInline | pass | M28 = M27a: killed (no Pausing) | M28' (tr_torrentStop removed in tr_ioWrite): killed |
| GCL cacheS8SetCacheLimitErrorStopsOwner | pass | MCL (trim removed in set_limit_in): killed (len 2) | MCL' (errno-only `set_limit`): killed |
| G25v cacheS8VerifyReadNeverFlushes | pass | MV (flush to last+1): killed (len 0, +1 write) | MV: killed |
| G26r cacheS8ReadFlushErrorQueuesStop (S8a only) | n/a | - | M26r (inline step): killed; M26r' (no queue): killed |
| rw19b_own_flush_error_stop (rw18 mode 2) | pass | - | MS2 (discard before cache_run): killed |
| bug93_upload_read_flush_error_no_uaf | fails (below) | - | M26r' killed it (no stop next task) |
Logs: `A98-S8a-goldens-base.log`, `-mut-base-M27a-M28.log`, `-mut-base-M27b-MCL-MV.log`, `-goldens-stage.log`,
`-mut-stage-M27a2.log`, `-mut-stage-M27b2-M28b-MCL2-M26r2.log`, `-mut-stage-M26r-MV.log`, `-mut-stage-MS2.log`.
Mutations sharing a run touch disjoint goldens (each golden is reached by one of them only). M26r was not run with
the BUG-93 test (it restores the base UAF, which aborts the process).
Command (each run): `docker run --rm --name swa-98-11-<step> ... rusty-transmission/dev:latest bash -c "cargo test -p
libtransmission --lib -- <filters>"` (script `dk.sh` in the worker scratchpad; the env as scripts/dev.sh).

### BUG-93 (port-only UAF on the upload read path)
- Upstream: `Cache::read_block` (cache.cc:176-185) copies a hit or calls `tr_ioRead`; it never writes, so a read can
  never run tr_ioWrite's error step and never stops the torrent. The port flushes overlapping cached blocks before a
  disk read (deviation cache.006, needed for correct unaligned/crossing reads), so a read can fail a write.
- Base path: `pumpAllPeers` -> `pulse(raw)` -> `fill_output_buffer` -> `add_next_block(&mut self)` -> read flush fails
  -> inline `tr_ioWrite_failed` -> stop -> `stopped_` -> swarm `on_torrent_stopped` -> `remove_all_peers` drops the
  swarm's only strong reference -> the peer is freed -> `add_next_block` reads `self.io_ref()` (peer_msgs.rs:4795).
- Fail before (base 039ab517 + test): container ASan `A98-S8a-bug93-asan-base.log`: `heap-use-after-free ... READ of
  size 8` in `io_ref` <- `add_next_block` peer_msgs.rs:4795 <- `fill_output_buffer_impl` <- `pulse`; freed by
  `remove_all_peers` <- `on_torrent_stopped`. Non-ASan container run `A98-S8a-bug93-base.log`: abort (misaligned
  pointer dereference in `io_ref`, freed memory). Crash simulated only inside the Linux container.
  ASan command: `export CARGO_TARGET_DIR=/w/target/linux-asan RUSTFLAGS="-Zsanitizer=address -Cforce-frame-pointers=yes
  -Cdebuginfo=1" CFLAGS/CXXFLAGS="-fsanitize=address -fno-omit-frame-pointer -g" ASAN_OPTIONS=detect_leaks=0:symbolize=1;
  cargo +$NIGHTLY test --target aarch64-unknown-linux-gnu -p libtransmission --lib bug93_`.
- Pass after (S8a): `A98-S8a-bug93-asan-stage.log` rc 0, 0 ASan errors (10 tests: bug93, the 6 cacheS8, rw19b x3).
- Queued stop before further I/O: the test's first task shows, after the pulse, the peer still in the swarm (1), no
  local error, logs [open]; the next session-thread task shows 0 peers, LOCAL, logs [Pausing, open, Failed to flush,
  Discarding]: the queued step is the next task of the session thread, so it runs before any further pulse or read of
  that torrent (a pulse is itself a later timer task); the read answered EIO and wrote nothing. Same in G26r and rw18
  mode 0 (second snapshot).
- Fix = R2 (Q4), F3 form. Behaviour change on a port-only path (deviation cache.006 extended).

### Tests
- Filters `rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache inout move c37 tb17 webseed bug38c
  cache_session_thread resume magnet bug91 bug88 bug93 peer_msgs rw10 files_wanted verify p6_uc`, all test targets of
  libtransmission: **464 passed, 0 failed** (`A98-S8a-tests.log`, rc 0).
- `cargo fmt --all --check`: rc 0 (`A98-S8a-fmt.log`; rw18 two rustfmt line wraps applied).
- Miri: none run. Every S8a golden needs a session, the fd pool and the session thread (design sec. 5 "Miri: none");
  there is no session-less golden in S8a.
- F10 grep: 0 production calls of the adapters outside cache.rs and tests (`A98-S8a-F10-grep.txt`).

### Unsafe (scripts/count-unsafe.sh, rc 0; `A98-S8a-unsafe.txt`)
Production 1150 -> 1149 (**-1 measured**; booked +2 per design, cache_read's block counted as moved): inout.rs +1,
peer_msgs.rs -1, torrent.rs -1, session.rs 0, cache.rs 0, webseed.rs 0. Tests 761 -> 778 (+17):
cache_session_thread_test +13 (7 goldens + BUG-93, small per-statement blocks), rw18 +2 (the snapshot `unsafe fn` and
the second-task closure), bug88 +1, bug38c +1, cache_test +1 (restore), c37 -1.

### Changed lines of existing tests (D-697)
- bug88_regress.rs:32 `tr_ioWrite(tor_ref, ..)` -> `unsafe { tr_ioWrite(tor_ref, ..) }` + SAFETY: signature (raw ptr).
- bug38c_regress.rs:18 same, signature.
- cache_test.rs:271, :300-302 (oracle) `tr_ioWrite(&mut *tor / tor_ref, ..)` -> `unsafe { tr_ioWrite(tor, ..) }`
  (tor_ref line dropped): signature. :493 (restore) `unsafe { tr_ioWrite(tor, ..) }` + SAFETY: signature.
- cache_test.rs:132 `cache.write_block_in(.., other, ..)` -> `tr_session::cache_write_block(session, other, ..)`: the
  test expects the error step, which the adapter no longer runs; :134 `tor.error()` -> `refs(session,
  torrents.get(tor_id)).0.error()`: re-derived after the stop (no stale `&mut` across it). Assertions unchanged.
- cache_session_thread_test.rs:53 (old test) `cache.write_block_in(torrents, 9999, ..)` -> `cache_write_block(session,
  9999, ..)`: same reason.
- move_test.rs:205 `cache.write_block_in(..)` -> `tr_session::cache_write_block((*data).session, ..)`: production entry.
- c37_regress.rs:169-177 `unsafe { (*session).cache...write_block_in(..) }` -> `tr_session::cache_write_block(session,
  ..)` (safe call, block and its SAFETY line gone).
- rw18_regress.rs (track C, forced, granted): :1506 `tr_ioWrite(&mut *tor, ..)` -> `tr_ioWrite(tor, ..)` (signature);
  mode 0 call `read_block_slice` -> `tr_session::cache_read(s, &*tor, ..)`, mode 1 `flush_file` ->
  `tr_session::cache_flush_file(s, &*tor, 0)` (the error step); the snapshot lines moved verbatim into
  `rw19b_own_flush_error_snap`, called inline for modes 1/2 and in a second session task for mode 0 (R2: the stop is
  queued). No assertion or expected value changed; all three rw19b_own_flush_error_* pass.

### Paperwork texts (not written to the record files)
- DEVIATIONS cache.010 (new): "Cache methods return failures as values (`CacheFail`); the session executor
  `tr_session::cache_run` runs tr_ioWrite's error step (local error, tr_torrentStop) with no Cache/registry/torrent
  borrow live, then `resume_after_failure` (cache.009). Upstream runs the step inside tr_ioWrite under the Cache's call.
  Same calls, same order. The i32 adapters are errno-only (tests, oracle)."
- cache.006 extended: "A read whose pre-read flush fails answers EIO and queues the write's error step to the session
  thread (R2, BUG-93); upstream's read never writes."
- inout.013 reworded: "tr_ioWrite takes `*mut tr_torrent` (`pub unsafe fn`); `tr_ioWrite_failed` sets the local error
  and returns true; the caller runs tr_torrentStop on the raw pointer after the `&mut` ends (RW-19b S8a, item 28)."
- session.453/.459 reworded: "close_torrent_files takes the torrent id (upstream form); flushes go through `cache_run`;
  new entries cache_write_block/cache_read/cache_flush_file (C10 form)."
- torrent.557: "stop_mut removed (RW-19b S8a); tr_ioWrite and cache_run call tr_torrentStop."
- peer_msgs (new row): "client_got_block and add_next_block call the session's cache entries; no `&mut tr_session`."
- webseed (new row): "on_block's cache write is `Step::CacheWrite`, run after the webseed borrow (order kept)."
- LEDGER/UPSTREAM: BUG-93 port bug, fixed in S8a (no UPSTREAM_BUGS row: upstream's read never writes).

## S8b, S8c
Not done by this worker (context limit). See `worker-98-11-handover.md`.
