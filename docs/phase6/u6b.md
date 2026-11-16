# Phase 6 U6b: completion state cross-thread soundness (R1 U6-1)

Modules: `completion.rs` (main), one-line follow-ups in `torrent.rs` (`ResumeHelper::blocks`) and `resume.rs` (one call). Branch `p6-u6b`. Bug-fix unit; all `// <original line>` markers and order unchanged (only Rust lines between them changed).

## The race and what upstream relies on

Upstream (`torrent.cc:1664 VerifyMediator::on_piece_checked`, "usually called from tr_verify_worker's thread") calls `tor_->set_has_piece()` -> `tr_completion::add_piece/remove_piece` on the verify thread with no lock (`verify.cc` never touches completion; its `verify_mutex_` guards only the todo queue and is not held across `verify_torrent` / `on_piece_checked`), while the session thread reads and mutates the same `blocks_` (bitfield bytes plus `true_count_`) and `size_now_` and the lazy caches. Upstream relies on nothing: it is a plain data race (`size_now_ += ...` and `blocks_.set()` are read-modify-write). The Rust port mirrored it (torrent.rs on_piece_checked SAFETY note) and U6 made only the two caches `Mutex`es.

## Fix (completion.rs)

All completion state is now cross-thread sound by itself, with no change needed at the torrent.rs call sites:

- `blocks_`, `size_now_` and a generation counter `epoch_` live in `tr_completion__State` behind one `Mutex` (`state_`); `state()` takes the lock (poisoning taken over).
- Every mutator (`add_block`, `remove_block`, `set_blocks`, `set_has_all`, `invalidate_size_when_done`) takes the lock once for the whole mutation, so the bitfield, its counters and `size_now_` change atomically and the caches are reset under the same lock (lock order is always `state_` then a cache; nothing is locked inside a cache lock).
- Lazy caches: `has_valid()` / `size_when_done()` read `epoch_`, compute, and store through `cache_store_if_unchanged`, which stores only if no mutation happened meanwhile. Upstream (and U6) could cache a stale value after a racing mutation until the next one; this closes it.
- `piece_is_wanted_` (`Box<dyn FnMut>`) is behind its own `Mutex` and is never called with `state_` held, so `compute_size_when_done`, `size_when_done`, `percent_done`, `left_until_done`, `status` and all mutators now take `&self` (callers with `&mut` still compile).
- `count_has_bytes_in_span` keeps its mapped body as `count_has_bytes_in_span__st(&self, &State, span)` (called with a held guard from `set_blocks`, no relocking); an unmapped public wrapper locks and calls it.
- `blocks()` returns a snapshot `tr_bitfield` (clone) instead of `&tr_bitfield` (a reference cannot outlive the lock). Callers: `torrent.rs` `ResumeHelper::blocks` (signature only) and `resume.rs:1097` (`&helper.blocks()`), plus two tests using `.blocks().has_all()` (unchanged, compile as is). Cost: one bitfield copy per resume save.
- `unsafe impl Send/Sync for tr_completion` (SAFETY above each): every mutable field is behind a `Mutex`; `block_info_` and the callback's torrent pointer point at the owning torrent, which outlives the completion (upstream contract). The `Sync` impl is needed only because of the raw pointer and the non-`Send` callback; the compiler cannot check the callback's captures.

Not changed: `add_piece`/`remove_piece` take the lock per block (as upstream's per-block calls), so a concurrent reader may see a piece half added, exactly as in the single-threaded sequence; `bitfield.rs` is untouched (the lock owns it). The rest of `tr_torrent` that `on_piece_checked` touches unsynchronised (`checked_pieces_`, `verify_progress_`, `dirty`, `mark_changed`) is outside completion and unchanged (out of scope, same as upstream).

## Regression tests (`p6_completion_state_tests`, end of `completion.rs`)

- `concurrent_mutation_keeps_blocks_and_size_now_consistent` (runtime, 400 rounds): 4 writer threads add, remove and re-add their own interleaved blocks (neighbouring blocks share bitfield bytes) on one completion through a shared raw pointer, exactly how torrent.rs shares `*mut tr_torrent` between session and verify threads, while a reader polls `has_total`, `has_valid`, `blocks()`. At the end: all blocks set, `has_total() == total`, equals `count_has_bytes_in_span(0, total)`.
- `completion_is_sync` (compile time): `tr_completion: Sync`.

BEFORE the fix (same tests appended to the unmodified file; logs in scratchpad `u6b-before-a.log`, `u6b-before-b.log`):
- with `completion_is_sync`: `error[E0277]`, `Box<dyn FnMut(u32) -> bool>` cannot be shared between threads (x2), lib test does not compile;
- runtime test alone: SIGABRT in 3 of 3 (plus 4 of 4 in an earlier variant): the bitfield's own debug assertion `old_byte_pop + 1 == new_byte_pop` (bitfield.rs:886) fires, or `free(): invalid pointer` (heap corruption from the racing `Vec<u8>` and counters); a lost-update assertion ("lost bitfield updates") would catch it otherwise.
AFTER: 18 passed (completion filter), 0 failed, repeated 3 times (0.7 to 1.2 s). A Miri/TSan run of the new test is a good follow-up but was not run here (Miri is not part of this gate).

## Unsafe

`scripts/count-unsafe.sh`: completion.rs 3 unsafe / 3 SAFETY before, 11 / 11 after (2 new `unsafe impl` in production code, 6 unsafe lines in the test module with SAFETY); workspace 4149/4137 before (main tree) -> 4157/4145 after, 0 MISSING. The two new production `unsafe impl` lines are the price of making `tr_completion: Sync` explicit and checked by `completion_is_sync`.

## CI

`ci-logs/ci-p6-u6b.log` in the main tree: CI PASSED, 788 passed / 0 failed / 14 ignored.

## Rows for the integrator

DEVIATIONS.md, replace completion.003 (line numbers and text; the `&mut self` receivers are gone):

`DEV completion.003 | crates/libtransmission/src/completion.rs | 368 | p6-fix | libtransmission/completion.h:176 | piece_is_wanted_ is a Mutex<Box<dyn FnMut>> (R4.16 + Phase 6 U6b [p6-fix: completion-state]) so the callback is callable through &self; compute_size_when_done, size_when_done, percent_done, left_until_done and status take &self (upstream const), no longer &mut self.`

New rows:

`DEV completion.005 | crates/libtransmission/src/completion.rs | 371 | p6-fix | libtransmission/completion.h:179 | blocks_ and size_now_ (plus a generation counter epoch_ for the lazy caches) are fields of tr_completion__State behind one Mutex (state_) because the verify thread mutates them while the session thread reads them; all mutators take &self; the lazy caches store only if the epoch is unchanged since the computation began (Phase 6 U6b [p6-fix: completion-state]; upstream is an unsynchronised race).`

`DEV completion.006 | crates/libtransmission/src/completion.rs | 79 | p6-fix | libtransmission/completion.h:42 | blocks() returns a tr_bitfield snapshot instead of tr_bitfield const& (the state is behind a lock); callers tr_torrent::ResumeHelper::blocks (torrent.rs:7784) and resume.rs:1097 adapted (Phase 6 U6b).`

`DEV completion.007 | crates/libtransmission/src/completion.rs | 393 | p6-fix | libtransmission/completion.h:21 | unsafe impl Send/Sync for tr_completion (raw block_info_ pointer and a non-Send callback; all mutable state is behind Mutexes), Phase 6 U6b.`

`DEV completion.008 | crates/libtransmission/src/completion.rs | 835 | p6-fix | libtransmission/completion.cc:190 | the body of count_has_bytes_in_span is the private count_has_bytes_in_span__st(&self, &tr_completion__State, span) so set_blocks can call it while holding the state lock; the public count_has_bytes_in_span is an unmapped locking wrapper (Phase 6 U6b).`

(Update the completion.001/.002/.004 line numbers to the actual positions at integration time; also adjust torrent.350's text: the completion getters no longer need `&mut self`, the receiver can stay.)

LEDGER.csv notes: completion.rs, resume.rs and torrent.rs gain `p6-fix: completion-state` (the Rust lines tagged `// [p6-fix: completion-state]`).

UPSTREAM_BUGS.md (append; same race as upstream, not previously listed):

```
## UB-completion-001
- upstream: libtransmission/torrent.cc:1664 (VerifyMediator::on_piece_checked), libtransmission/completion.cc:124 (add_block), :168 (remove_block)
- rust: crates/libtransmission/src/completion.rs   (anchor: `// [upstream-bug: UB-completion-001]`; fixed in P6 U6b, tag `p6-fix: completion-state`)
- kind: race
- what: the verify worker thread calls tor_->set_has_piece() -> tr_completion::add_piece/remove_piece (blocks_ bitfield bytes and counters, size_now_, the lazy caches) with no lock, while the session thread reads and mutates the same completion.
- why-bug: unsynchronised read-modify-write on shared data (lost updates, torn blocks_/size_now_ pair, stale cached size_when_done_/has_valid_); a data race, undefined behaviour in C++.
- translated-as: faithful behaviour in the original port; fixed in P6 U6b by one lock owning blocks_/size_now_/caches (regression test p6_completion_state_tests::concurrent_mutation_keeps_blocks_and_size_now_consistent)
- status: open
```
(The `// [upstream-bug: UB-completion-001]` anchor comment is not added in code, to keep the Rust lines tagged `p6-fix` only; the integrator may add it to the `tr_completion__State` struct comment if the upstream-bug checker requires it.)

Handover "cross-thread Cells" item and R1 U6-1: closed for `completion.rs` as a whole. Still open and out of scope: the other unsynchronised `tr_torrent` fields written by `on_piece_checked` (`checked_pieces_`, `verify_progress_`, dirty/changed flags) and a Miri/TSan run of a recheck while the session polls stats.
