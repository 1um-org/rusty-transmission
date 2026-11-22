# RW-19b S8 note (A98, worker 98-11)

Design: `RW-19b-S8-design.md` as amended by `RW-19b-S8-design-review.md` (F1-F11). OWNER D-10403: form K, S8a/S8b/S8c,
production cap +11 (S8a +2, S8b +4, S8c +5). Base 039ab517. Container: `rusty-transmission/dev:latest`, worktree at
`/w`, `CARGO_TARGET_DIR=/w/target/linux` (ASan: `/w/target/linux-asan`, nightly, `-Zsanitizer=address`). Logs under
`ci-logs/A98-S8a-*`, `-S8b-*`, `-S8c-*`. Status: **S8a (worker 98-11), S8b and S8c (worker 98-18) done.**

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
- Queued stop before further I/O (corrected by the S8a review fixes, F1): the queued step is the next session-thread
  task, so it runs before the next pump; it does not by itself run before further I/O of that torrent in the current
  task (the same peer's next request, the other peers later in `pumpAllPeers`, the rest of `bandwidth_pulse` and
  `do_idle_work`). Since the review fixes, the Cache's pending-stop guard holds back every further read and write of
  that torrent until a step for it runs (see "S8a review fixes"), which gives upstream's inline-stop effect. The test's
  first task shows, after the pulse, the peer still in the swarm (1), no local error, logs [open] (two crossing
  requests, one I/O); the next task shows 0 peers, LOCAL, logs [Pausing, open, Failed to flush, Discarding]. Same in
  G26r and rw18 mode 0 (second snapshot).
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

## S8b (worker 98-18)

### Commits
- f1ab82f9 golden G27f (base form `(*tor).on_file_completed(0)`), passes on base (`A98-S8b-golden-base.log`).
- 107de63e S8b code + call lines + G27f stage form; logs (tests, fmt, unsafe, M27f on base).

### Changes (production)
- torrent.rs: `on_block_received_queued(session, id, block)`, `on_piece_completed(session, id, piece)`,
  `on_file_completed(session, id, file)`: `pub(crate)` safe fns, one block each (lookup `(*session).torrents_.get(id)`,
  return on null (F8), every access statement-scoped through the table pointer; `//|` lines unmoved). The sequential
  flush in on_piece_completed stays `flush_torrent_files(session, &*tor)` until S8c (as design). The test wrapper
  `on_block_received(session, id, block)` (`pub(crate)`, `cfg_attr(not(test), allow(dead_code))`): queued call, then
  the drain of the table entry if non-null (one block for the lookup).
- session.rs: `close_torrent_file(this, tor_id, file)`, `cache_flush_file(this, tor_id, file)` (upstream id form).
- cache.rs: `flush_file_in(reg, tor_id, file)` (span via `torrent_ref`, unregistered -> Ok, nothing to flush); private
  `flush_file_span`; the i32 adapter `flush_file(.., tor: &tr_torrent, ..)` keeps its signature (oracle trait, F11) and
  computes the span from its `tor` as before (writes through the registry entry; same torrent, same bytes).
- peer_mgr.rs:3159 `tr_torrent::on_block_received_queued((*tor).session, (*tor).id(), loc.block)` (existing block).

### Golden and mutation kills
| golden | base | M27f base | stage | M27f stage |
|---|---|---|---|---|
| G27f cacheS8FileCompletedErrorStopsBeforeMtime | pass | killed: resume mtime 1795309130, want 1 | pass | killed: resume mtime 1795309982 |
Logs: `A98-S8b-golden-base.log`, `-mut-base-M27f.log`, `-mut-stage-M27f.log` (each with the command and the mutation
diff in its header; mutation reverted by `git checkout` of the committed file). M27f = the `file_mtimes_` store moved
above `close_torrent_file`. G27f: block 0 cached, `file_mtimes_[0] = 1`, dirty, dir broken; the close-flush fails, the
inline stop saves the resume file (mtime 1), then the mtime is taken (!= 1), local error set.

### Tests, fmt, unsafe
- Filters (`rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache inout move c37 tb17 webseed bug38c
  cache_session_thread resume magnet bug91 rpc` + S8a's `bug88 bug93 peer_msgs rw10 files_wanted verify p6_uc`), all test
  targets: **565 passed, 0 failed** (`A98-S8b-tests.log`). `cargo fmt --all --check` rc 0 (`A98-S8b-fmt.log`).
- Miri: none; G27f needs a session, the fd pool and the session thread (no session-less golden).
- Unsafe (`A98-S8b-unsafe.txt`): production 1149 -> 1153 (**+4** = cap): torrent.rs +4 (three by-id frames, the wrapper
  lookup). Tests 778 -> 780 (+2): cache_session_thread_test.rs (G27f: setup block, mtime read).

### Changed lines of existing tests (D-697)
- cache_test.rs:35 (`close_file` helper) `close_torrent_file(session, tor, f)` -> `(session, tor.id(), f)`: signature.
- cache_session_thread_test.rs:45 (old test) same: signature.
- move_test.rs:209 `(*(*data).tor).on_block_received(block)` -> `tr_torrent::on_block_received((*data).session,
  (*(*data).tor).id(), block)`: by-id wrapper (same SAFETY block).
- c37_regress.rs:171 `torr_mut(t).on_block_received(block)` -> `tr_torrent::on_block_received(session, torr(t).id(),
  block)`: by-id wrapper, no `&mut` formed.
- rw18_regress.rs:1812 (track C, granted call form) `cache_flush_file(s, &*tor, 0)` -> `(s, (*tor).id(), 0)`.
No assertion or expected value changed.

### Paperwork texts
- torrent.557 (add): "RW-19b S8b: on_block_received_queued, on_piece_completed, on_file_completed take (session, id)
  (a completion may stop the torrent inline: no `&mut self` across it); the test wrapper on_block_received by id."
- session.459 (add): "close_torrent_file and cache_flush_file take the torrent id (upstream form, RW-19b S8b)."
- cache (cache.010, add): "flush_file_in takes the torrent id; the i32 adapter flush_file keeps its `&tr_torrent`."

## S8c (worker 98-18)

### Commits
- b4fb5111 goldens G27s (base form `(*tor).set_sequential_download(true)`, passes on base) and G27d (fails on base:
  abort in the container), `#[cfg(test)]` seam `tr_swarm::test_swap_tor` (peer_mgr.rs file end, S8a seam block, 0 unsafe).
- 45005da7 S8c code + call lines + G27s stage form; logs (tests, fmt, unsafe, M27s on base).
- 2cb8fd19 stage mutation logs (M27f, M27s, MD1), goldens-stage log, this note.

### Changes (production)
- torrent.rs: `set_sequential_download_queued` -> `pub(crate) unsafe fn(this: *mut tr_torrent, is_sequential)`
  (`# Safety`, one body block; flush `tr_session::flush_torrent_files((*this).session, (*this).id())`).
  `do_idle_work` -> `pub unsafe fn do_idle_work(this: *mut)` (registration + raw call in one block; BUG-86 gone check and
  drain as before). `emit_pending_signals` body moved to private `drain_pending_signals_(tor, reresolve)`;
  `emit_pending_signals(tor)` = reresolve (unchanged behaviour); new `pub(crate) emit_pending_signals_own(this)` never
  reads the session table (D2). Used by `init_files_wanted` (SAFETY text corrected) and the bootstrapping wrappers
  `set_sequential_download` (raw queued call in a block), `set_sequential_download_from_piece`, `set_file_priorities`;
  these and `set_file_priority` are `pub(crate)` (no caller outside libtransmission; grep of `crates/`) with the
  "bootstrapping only: no wishlist, no cached block; runtime callers use the raw `_queued` fn and
  `emit_pending_signals`" doc lines (review F1). on_piece_completed's sequential flush by id.
- session.rs: `flush_torrent_files(this, tor_id)` with `flush_torrent_in` (upstream id form); cache.rs
  `flush_torrent_own` removed (no caller left).
- peer_mgr.rs `wishlist_notify` (D1): the mediator is built inside `if let Some(w)`; no torrent byte is read without a
  wishlist.
- rpcimpl.rs ~1155 (granted, the only rpcimpl line): `unsafe { tr_torrent::set_sequential_download_queued(tor, v) }` +
  SAFETY line.

### init_files_wanted drain UB (every tr_torrentNew): evidence
- Miri cannot run it: the path needs a session (libevent callbacks; docs/phase4/miri-list.md), and session-less the
  drain does not read the table and there is no swarm. ASan cannot see an aliasing violation. Evidence is G27d, a
  behavioural golden on the real path: the swarm's torrent pointer is nulled (test seam) around two real
  `init_files_wanted` calls on a complete (no wishlist) torrent, so any read of the torrent through the swarm's pointer
  during the init drain is a null reference (debug check, non-unwinding abort).
- Before (base b4fb5111 code = S8b): `A98-S8c-golden-base-G27d.log`: `panicked at peer_mgr.rs:2239:14: null reference
  produced` (`tor_of` in `wishlist_notify`, reached from the FilesWantedChanged observer inside the init drain),
  SIGABRT, **in the Linux container only** (crash simulated there, never on the host).
- After (S8c): pass (`A98-S8c-goldens-stage.log`: no wishlist, file wanted again, queue drained). Mutation MD1 at the
  stage (mediator built before the wishlist test, the base form): the same abort (`A98-S8c-mut-stage-MD1.log`).
- D2 (the drain no longer re-resolves through the table and pops through the table pointer under the caller's
  protected `&mut`): no golden distinguishes it (the table entry is the same address; a pop through either pointer is
  observably equal). Evidence: code reading of `drain_pending_signals_(this, false)` (no `(*session)` access at all) and
  the unchanged G7e-b pin `rw19b_init_files_wanted_bootstraps_and_emits` (count 1). Named as not killed by a mutation.

### Goldens and mutation kills
| golden | base | mutation, base | stage | mutation, stage |
|---|---|---|---|---|
| G27s cacheS8SequentialErrorStopsBeforeFlag | pass | M27s (flag store above the flush): killed, resume `sequential_download` true | pass | M27s: killed |
| G27d s8InitDrainReadsNoTorrentWithoutWishlist | **fails** (abort, container) | (base is the bug) | pass | MD1: killed (abort, container) |
Logs: `A98-S8c-golden-base-G27s.log`, `-golden-base-G27d.log`, `-mut-base-M27s.log`, `-mut-stage-M27s.log`,
`-mut-stage-MD1.log`, `-goldens-stage.log` (all ten S8 goldens + G7e-b: 10 passed).

### Tests, fmt, unsafe
- Same filters as S8b, all test targets, `set -o pipefail`: **567 passed, 0 failed**, rc 0 (`A98-S8c-tests.log`).
  `cargo fmt --all --check` rc 0 (`A98-S8c-fmt.log`).
- Miri: none (no session-less golden; see the evidence section).
- Unsafe (`A98-S8c-unsafe.txt`): production 1153 -> 1158 (**+5** = cap): torrent.rs +4 (set_sequential_download_queued
  fn + block, wrapper block, do_idle_work fn), rpcimpl.rs +1. Tests 780 -> 786 (+6): cache_session_thread_test.rs +3
  (G27s 2, G27d 1), c37_regress.rs +2, rw15a_regress.rs +1.
- Stage S8 total (S8a + S8b + S8c): production 1150 -> 1158 (**+8 measured**, +11 booked); tests 761 -> 786 (+25).

### Changed lines of existing tests (D-697)
- c37_regress.rs:175 `torr_mut(t).do_idle_work()` -> `unsafe { tr_torrent::do_idle_work(t) }` + SAFETY: signature (raw).
- c37_regress.rs:193-201 (review F1, runtime caller: the blocks written at :171 may still be cached)
  `torr_mut(t).set_sequential_download(true)` -> `unsafe { tr_torrent::set_sequential_download_queued(t, true) }` +
  `tr_torrent::emit_pending_signals(t)`; `torr_mut(t).set_sequential_download_from_piece(1)` ->
  `..._from_piece_queued(1)` + `emit_pending_signals(t)` (the c37 :178-190 shape). Same emits, same order.
- rw15a_regress.rs:261-267 (review F1, a started torrent with a wishlist; **forced line**: rw15a is in no inflight list,
  named here per F1/Q3) `let t = &mut *addr; t.set_sequential_download(true); t.set_sequential_download_from_piece(last)`
  -> raw queued call + `emit_pending_signals(t)`, then `(*t).set_sequential_download_from_piece_queued(last)` +
  `emit_pending_signals(t)`. Assertions unchanged.
No assertion or expected value changed.

### Paperwork texts
- torrent.557 (add): "RW-19b S8c: set_sequential_download_queued and do_idle_work take `*mut tr_torrent` (unsafe fn);
  the bootstrapping wrappers set_sequential_download, set_sequential_download_from_piece, set_file_priorities,
  set_file_priority are crate-only and documented bootstrapping-only."
- torrent.590 (add): "RW-19b S8c (D2): bootstrapping drains (init_files_wanted, the wrappers) pop and emit through the
  caller's pointer (emit_pending_signals_own) and never read the session table."
- session.453 (reword): "flush_torrent_files takes the torrent id (upstream form, RW-19b S8c), through the executor."
- peer_mgr.667 (add): "wishlist_notify builds the mediator only when the swarm has a wishlist (RW-19b S8c, D1): no
  torrent read during the bootstrapping drains."
- rpcimpl (new row or add to the S7 row): "torrent-set sequentialDownload calls the raw set_sequential_download_queued
  (RW-19b S8c, granted line)."

## S8a review fixes (worker 98-21; review `RW-19b-code-review-S8a.md` F1-F7, COORD D-10406)

### Commit
- (this commit) guard + G26g + BUG-93 second request + SAFETY/doc texts + F5 test cuts + this section; logs
  `ci-logs/A98-S8a-fix-*`.

### F1: pending-stop guard (D-10406, 0 unsafe)
- cache.rs: `Cache::stop_pending: BTreeMap<tr_torrent_id_t, tr_error>`; `set_stop_pending(&WriteFailure)` (first failure
  kept), `clear_stop_pending(id)`, private `pending_failure(id)`. For a pending torrent: `Cache::read` answers
  `Io(EIO)` at once (no cache hit, no flush, no `tr_ioRead`); `Cache::write` returns the stored failure (nothing cached,
  no zero-limit write); `write_span` returns the stored failure before any I/O (so a trim of another writer, a flush or
  a close-flush of that torrent run the error step instead, with cache.009's resume when the writer is another torrent).
- session.rs `cache_read`: when the read's flush fails and the torrent has no local error yet (tr_ioWrite's own test:
  only then will the step stop it), it marks the torrent pending, then queues the step as before. `cache_run`: in the
  `Write` arm it lifts the guard of `f.tor_id` first (fresh statement-scoped Cache borrow), then runs the error step, so
  the stop's own close-flush does its real I/O (G26r, BUG-93, rw18 expected values unchanged). Any write path that
  meets the guard in the same task therefore stops the torrent inline (sound: the same inline stop every write path
  already had, e.g. client_got_block returns at once after it, as upstream's "this object will be destructed"); the
  queued step then finds LOCAL and does nothing.
- Every production disk read/write of torrent data goes through the Cache (grep: `tr_ioRead`/`tr_ioWrite_io` callers are
  cache.rs only; `tr_ioTestPiece` reads through `cache_read`), so the guard covers all I/O of the torrent.
- Test G26g `cacheS8PendingStopHoldsBackIo` (new, cache_session_thread_test.rs): one task: crossing read (EIO, one
  "open"), the same crossing read again and a cache hit (both EIO, no I/O), then a block write (rc ENOTDIR, the error
  step inline: Pausing, open, Failed to flush, Discarding; nothing cached); next task: the queued step does nothing.
  BUG-93 test: a second crossing request pushed before the pulse (served in the same pulse after the reject); its
  expected values are unchanged (one "open").
- Fail without / pass with: mutation MG (`set_stop_pending` does nothing = guard off), container
  `A98-S8a-fix-mut-stage-MG.log` rc 101: G26g `left: (5, 0) right: (5, 5)` (second read EIO, cache hit answered 0),
  BUG-93 `left: (1, 1, false, ["open", "open"]) right: (.., ["open"])`. Not abort-prone (the step stays queued), run in
  the container anyway; no crash simulated. With the guard: `A98-S8a-fix-goldens-stage.log` rc 0 (all S8 goldens,
  G26g, BUG-93, rw19b_*: 42 passed); ASan `A98-S8a-fix-bug93-asan-stage.log` rc 0, 0 AddressSanitizer reports
  (bug93, ten cacheS8, rw19b_own x3: 13 passed).

### F2: cache_run SAFETY and cache.010 text
- Checked: since S8b (`cache_flush_file`/`close_torrent_file` by id) and S8c (`flush_torrent_files` by id) every
  `cache_run` caller passes the torrent by id (tr_sessionSetCacheLimit_MB, flush_torrent_files, close_torrent_files,
  cache_flush_file, cache_write_block, the queued cache_read step); their production callers are raw-pointer frames
  (torrent.rs set_sequential_download_queued, on_piece_completed, on_file_completed, stop_now, recheck_completeness_queued,
  set_location_in_session_thread; peer_msgs client_got_block raw; webseed run_steps after with_peer). The S2 residual of
  S8a alone (the own-form `tor: &tr_torrent` live across the error step) is closed by S8b/S8c on this branch; the
  SAFETY text now says so and names it. S8a, S8b, S8c land together (one branch).

### F3
- `cache_run` resume branch with the Cache gone returns 0 (the failure belongs to another torrent; cache.009: the writer
  does not get it). SAFETY text: "the first Cache and registry borrows end when `op` returns, the guard-lift and resume
  borrows are taken afresh, each for its statement".

### F4 (S9 merge)
- webseed.rs is not edited beyond S8a's three hunks. At the merge with S9: S9's `with_peer` SAFETY clause "except
  `on_block`'s cache write, which relies on P8 (...)" is dropped (the write is `Step::CacheWrite`, run from `run_steps`
  after `with_peer` returned) and P8 is marked closed in the S9 note, citing `RW-19b-code-review-S8a.md` F4.

### F5: test unsafe
- `s8_setup` returns `(dir, id)`: G27a's `(*tor).id()` block gone (-1); GCL's get/set/restore blocks are one block (-2).
  G26g adds one block (+1). Tests 786 -> 784. Stage S8 total against the +7 booked for S8a tests: S8a +17, S8b +2, S8c
  +6, review fixes -2 = +23 against base 761 (S8a overrun +10 booked here: per-statement session-thread blocks, forced
  signature changes).

### F6: paperwork row texts (for the paperwork commit; record files not edited here)
- DEVIATIONS cache.006 (extend): "A read whose pre-read flush fails answers EIO and queues the write's error step to the
  session thread (R2, BUG-93); until it runs, the Cache answers every further read of that torrent EIO and returns the
  stored failure for every write, so no I/O of it runs before the stop (RW-19b S8a review F1, D-10406). Upstream's
  `Cache::read_block` never writes. Regression tests `bug93_upload_read_flush_error_no_uaf`, `cacheS8PendingStopHoldsBackIo`."
- DEVIATIONS cache.010 (new): "Cache methods return failures as values (`CacheFail`); the session executor
  `tr_session::cache_run` runs tr_ioWrite's error step (local error, tr_torrentStop) with no Cache, registry or torrent
  borrow live, then `resume_after_failure` (cache.009). Upstream runs the step inside tr_ioWrite under the Cache's call.
  Same calls, same order. The i32 adapters are errno-only (tests, oracle). Every caller passes the torrent by id; the S2
  residual of S8a's own-form callers (`cache_flush_file`, `flush_torrent_files` with a live `&tr_torrent`) is closed by
  S8b/S8c in the same batch. `flush_file_in` takes the torrent id; the i32 adapter `flush_file` keeps its `&tr_torrent`."
- LEDGER BUG-93: "port bug (UAF on the upload read path: a read's pre-read flush failure stopped the torrent inline under
  the peer's pulse), fixed in RW-19b S8a (queued error step + pending-stop guard). Upstream `Cache::read_block`
  cache.cc:175-184 never writes. No UPSTREAM_BUGS row." (The S8a section above says 176-185: read 175-184.)

### F7 (D-697, rw18 mode 0)
- rw18 `rw19b_own_flush_error_read` (mode 0) asserts the second-task snapshot only; the first-task state (EIO, no error
  step yet) is pinned by G26r (and BUG-93, G26g). No assertion lost: the pre-change values are the second-task values,
  which G26r and BUG-93 also pin.

### Changed lines of existing tests (D-697)
- cache_session_thread_test.rs `s8_setup` returns `(String, tr_torrent_id_t)` (F5); callers G27b, G28, GCL, G26r,
  BUG-93, G27f, G27s `let dir` -> `let (dir, _)`; G25v `let _ = s8_setup(..)` -> `.0`; G27a `let dir` + id block ->
  `let (dir, id)` (same id value). GCL: three unsafe blocks merged into one around the same calls in the same order.
- BUG-93 test: one added `test_push_peer_request` line (second crossing request, F1). No assertion or expected value
  changed in any test.

### Tests, fmt, unsafe
- Filters `rw15 rw18 rw19 rw22 peer_mgr session torrent cache inout move c37 tb17 webseed bug38c cache_session_thread
  resume bug91 rpc`, all test targets, `set -o pipefail`: **499 passed (483 + 16), 0 failed, 2 ignored**, rc 0
  (`A98-S8a-fix-tests.log`). `cargo fmt --all --check` rc 0 (`A98-S8a-fix-fmt.log`).
- Unsafe (`A98-S8a-fix-unsafe.txt`, rc 0): production 1158 -> 1158 (0); tests 786 -> 784 (-2).

## S8b/S8c review fixes (worker 98-23; review `RW-19b-code-review-S8bc.md` F1-F7, OWNER D-10407, COORD D-10408)

### Commit
- (this commit) rpcimpl table pointer + `# Safety` provenance clause + F2/F3 texts + G27r + G27d note + this section;
  logs `ci-logs/A98-S8bc-fix-*`.

### F1 (D-10407, 0 unsafe, no residual)
- rpcimpl.rs `find_live_torrent` (granted track C line): `let p = session_ref(session).torrents__2().get(id);
  (!p.is_null()).then_some(p)` replaces `tr_torrentFindFromId(..).map(|t| t as *mut _)` (a `&mut` reborrow's pointer).
  Every RPC method that uses it (its 10 call sites in rpcimpl.rs, notifyBatchQueueChange, the by-id walkers and
  torrent-set among them) now holds the session table's own pointer, so a stop run inline by a callee (`stop_now` reborrows the table
  pointer) and the `alive()` lookups of `apply` (each an `as_mut()` reborrow of the table pointer) leave `tor` valid.
  This also closes the pre-existing BUG-86b reborrow gap the review names (`apply`'s later `torrent_mut(tor)` uses).
- rpcimpl torrent-set SAFETY (sequential_download): now names the provenance ("the session table's own pointer
  (find_live_torrent, root provenance)").
- torrent.rs `# Safety` of `set_sequential_download_queued` and `do_idle_work`: added "`this` is the session-table (root)
  pointer, or a pointer derived from the caller's own `&mut` when no stop can run (bootstrapping)".
- New test G27r `cacheS8RpcSequentialErrorStopsInline` (cache_session_thread_test.rs): torrentSet over the RPC with
  `sequential_download: true` and `upload_limited: true` on a torrent whose cached block cannot be flushed: the flush
  fails and stops the torrent inline; expected: success, local error, resume file still not sequential (stop before the
  flag store), flag set, the later setter applied through `tor`, queue drained.
- Fail-before evidence: **none possible; G27r is a pin.** Mutation MF1 (find_live_torrent back to the reborrow):
  plain rc 0 and ASan rc 0, 0 AddressSanitizer reports (`A98-S8bc-fix-mut-base-MF1.log`). Reason: the defect is a
  Stacked/Tree Borrows provenance violation with no free (a stop does not free the torrent) and the same address, so
  no deterministic check and no ASan can tell the two pointers apart; Miri is the only checker that can, and it cannot
  run the session (libevent/OpenSSL C code, threads, sockets, files). Run on the Linux container; no crash simulated.

### F2, F3 (texts)
- torrent.rs `emit_pending_signals_own`: comment adds that the drain empties the whole queue, which holds only the
  caller's bootstrapping signals (every other push site drains at once), observed only by the swarm's wishlist closures,
  which read no torrent byte without a wishlist.
- torrent.rs `on_block_received_queued` SAFETY: continuation line names the two longer borrows (`check_piece`'s `&self`
  across a cache read whose flush failure is queued (R2), never inline; `on_piece_failed`'s `&mut` reaches no IO).

### F4: DECLINED (COORD D-10408)
- `on_block_received` (by id) and `do_idle_work` (raw) stay production code, not `#[cfg(test)]`: the test-only
  functions stay in production to keep upstream's function structure (D-19050). Their 2 unsafe keywords stay booked as
  production.

### F5
- Line numbers in the S8c "Changed lines" above corrected in place: c37 do_idle_work :174 -> :175, set_sequential steps
  :192-195 -> :193-201, rw15a :261-264 -> :261-267.
- G27d comment (cache_session_thread_test.rs): added two comment lines: a D1 regression aborts the test process
  (non-unwinding panic), so a host run would end in SIGABRT; mutation runs of it stay in the Linux container.

### F6, F7 (info, no change)
- F6: `flush_file_in` on an unregistered torrent returns `Ok` without the cache.007 "Dropping cached blocks of removed
  torrent" line; unreachable from production (`on_file_completed` returns on null first). Recorded, no change.
- F7: integration order with S9 does not matter. Whoever integrates second keeps S8a's `Step::CacheWrite` in `on_block`
  and rewrites S9's `with_peer` SAFETY clause "relies on P8 (open until S8 lands its step form or proof)" (A98-S9
  webseed.rs:266) to "the cache write is `Step::CacheWrite`, run after the borrow (RW-19b S8a)".

### Paperwork text
- rpcimpl (add to the S8c row): "find_live_torrent returns the session table's own pointer (RW-19b S8 review F1,
  D-10407, 0 unsafe), so an inline stop or a lookup by id leaves it valid."

### Changed lines of existing tests (D-697)
- cache_session_thread_test.rs G27d: two comment lines added (F5). No code, assertion or expected value changed.

### Tests, fmt, unsafe
- S8 goldens + new test (`cacheS8 s8Init bug93_ rw19b_`, --lib): 43 passed, rc 0 (`A98-S8bc-fix-goldens-stage.log`).
- RPC filters `rpc rs06 rs07b rw18 rw22 bug85 bug86 phase6 uns18 rpc_test`, all test targets: 209 passed, 0 failed,
  2 ignored, rc 0 (`A98-S8bc-fix-rpc.log`). Files of these tests not edited.
- Filters `rw15 rw19 peer_mgr session torrent cache inout c37 cache_session_thread resume bug91`, all test targets:
  333 passed (317 + 16), 0 failed, rc 0 (`A98-S8bc-fix-tests.log`).
- `cargo fmt --all --check` rc 0 (`A98-S8bc-fix-fmt.log`).
- Unsafe (`A98-S8bc-fix-unsafe.txt`, rc 0): production 1158 -> 1158 (0); tests 784 -> 786 (+2, G27r).
