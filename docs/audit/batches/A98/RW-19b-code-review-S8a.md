# RW-19b S8a + BUG-93 code review (A98, reviewer 98-17 opus; read-only, no build, no run)

Reviewed: `git diff 039ab517 1ca78b14` (commits d57a28fa goldens on base, 4aa1a743 BUG-93 test, 1ca78b14 S8a code + G26r +
note), against `RW-19b-S8-design.md`, `RW-19b-S8-design-review.md` (F1-F11), `RW-19b-S8-note.md`,
`worker-98-11-handover.md`, the logs `ci-logs/A98-S8a-*`, upstream `libtransmission/{cache,inout,peer-mgr}.cc`, the S9
branch (`git show A98-S9:crates/libtransmission/src/webseed.rs`), D-19045/D-19050 and OWNER D-10403. Lines are of
1ca78b14, `crates/libtransmission/src/` unless named. Every claim below was traced in the code, not taken from the note.

## Verdict: ACCEPT WITH CHANGES
The executor form is right: the Cache returns a failed write as a value and no longer runs tr_ioWrite's error step under
its own borrow; `cache_run` runs it with no Cache or registry borrow live; `tr_ioWrite` is a raw entry whose error step
forms the torrent `&mut` only for `tr_ioWrite_failed` and stops through the raw pointer; `stop_mut` is gone. Order of effects
equals the base (and upstream where upstream has the path), the goldens and mutations are real, the BUG-93 UAF is real on
the base and gone after. Two things must change. First, the OWNER's BUG-93 condition "the queued stop runs before any further
I/O for that torrent" does not hold for the rest of the current bandwidth pulse, and the note says it does (F1). Second,
`cache_run`'s SAFETY text is false for its two own-form callers until S8b/S8c (F2).

Findings: 7. High 0. Medium 2 (F1, F2, must fix). Low 5 (F3-F7).

## Checks (task items 1-7)
| # | item | traced | result |
|---|---|---|---|
| 1 | executor soundness | `cache_run` session.rs:8160-8186: the `&mut Cache` (`cache`) and `&(*this).torrents_` are live only for `op`; `op` runs `write_span` -> `tr_ioWrite_io(&tor)` (shared, own or `torrent_ref` cache.rs:61) and returns on failure with nothing else done. In the `Write` arm only owned values (`f`) are live; `&mut *tor` is the argument of `tr_ioWrite_failed` and ends with it; `tr_torrentStop(tor)` gets the registry's raw pointer; the Cache is re-borrowed afresh for `resume_after_failure`. The nested path (`tr_torrentStop` -> `stop_by_id` -> `stop_now(raw)` torrent.rs:4471: its local `&mut` ends before `verify_remove`; `close_torrent_files(session, id)` :4518 -> `cache_run`) holds no reference. `tr_ioWrite` inout.rs:557-583: `&*tor` for the IO, `&mut *tor` for `tr_ioWrite_failed`, stop on the raw pointer; `# Safety` true; 0 production callers (grep: only the definition). Test callers bug88/bug38c/cache_test pass a pointer derived from their own `&mut` (child tag), so their later use is fine | holds, except the own-form callers (F2) |
| 1 | SAFETY texts | cache.rs:61 true (shared ref now); inout.rs:556/558 true; peer_msgs.rs:4209 true (pointer read only); webseed.rs:653 true (shared lookup); session.rs close_torrent_files/close_torrent_file blocks true; cache_read block true (the queued closure has no unsafe op, re-resolves by id); cache_run: false for two callers | F2; nit F3 |
| 2 | order vs upstream / base | Every failure returns through `?` before `remove_span`/stats (cache.rs:96-99, 108, 181, 230) to the executor, which runs set_local_error, tr_torrentStop (nested close-flush: second failure, LOCAL, no second stop, "Failed to flush", discard), then cache.009 (log, discard, `trim(caller)`, same loop). item 28: tr_ioWrite stops right after the failing write (inout.rs:570-572), as inout.cc:256-266. The writer's own span: errno returned after the stop (as base). G27a/G27b/GCL/G28 expected values are byte-identical on base and S8a, and the logs show it (goldens-base rc 0, goldens-stage rc 0) | holds |
| 3 | BUG-93 evidence | `A98-S8a-bug93-asan-base.log` (rc 1): `heap-use-after-free` READ in `io_ref` <- `add_next_block` peer_msgs.rs:4795 <- `fill_output_buffer_impl` <- `pulse`; freed by `remove_all_peers` :2333 <- `stop` :2758 <- `on_torrent_stopped` :4820 <- `stop_now` torrent.rs:4511 <- `stop_by_id`. Non-ASan base: misaligned deref abort, rc 101, in the container. Stage ASan rc 0, 10 passed | real |
| 3 | port-only argument | upstream `Cache::read_block` cache.cc:175-184 copies a hit or calls `tr_ioRead`; it never writes, so upstream cannot run tr_ioWrite's error step from a read. The port's pre-read flush is cache.006 | correct |
| 3 | "queued stop before further I/O" | not true for the rest of the current task (F1) | **F1** |
| 3 | deviation row | texts given in the note (cache.006 extended, cache.010 new), not yet in the record files | F6 |
| 4 | peer_mgr.rs seam | :7034-7045 `#[cfg(test)]` only, `pub(crate)`, 0 unsafe, used only by the BUG-93 test; S9 does not touch peer_mgr.rs (diff empty), so no merge interaction | acceptable |
| 5 | webseed.rs | three hunks only: enum :198-199 `CacheWrite`, `run_steps` arm :295-297, `on_block` :557-569 (unset; push CacheWrite; push Publish). Order unset -> write -> publish = webseed.cc. `GotBlock` holds values only (peer_common.rs:404), so building it before the write is fine. Against A98-S9: S9's hunks are 27-41, 248-262, 308-353, 366-415, 600+, 623+, 678+, 691+, 813+; S9's `on_block` is the base text; S8a's hunks fall between them (clean merge expected). In S9's form `on_block` runs inside `with_peer`; the CacheWrite step runs from `run_steps` after `with_peer` returned, as S9 Q2 asked | holds; F4 (S9 text) |
| 6 | rw18_regress.rs | :1506 signature; :1735-1773 new `rw19b_own_flush_error_snap` = the old snapshot lines moved verbatim; mode 0 -> `cache_read`, mode 1 -> `cache_flush_file`; mode 0 takes the snapshot in a second task. No `assert`/expected value changed. Every changed existing-test line (rw18, cache_test :132/:134/:271/:300-302/:493, cache_session_thread_test :53, move_test :205, c37 :169-177, bug88 :32, bug38c :18) is listed in the note with its reason | holds |
| 7 | goldens / mutations | each mutation log rc 101 with the named golden failing on the predicted field (M27a base: logs [open] len 3; M27b: rc 20; MCL: len 2, no error; MV: (true,0,1); M27a': local false; M27b': "Pausing" after the cache.009 lines; M28': no Pausing; MCL': no error; M26r: stop in the first snapshot; M26r': no stop in the second, also kills BUG-93 and rw18 mode 0; MS2: discard before the error). Shared runs: each failing golden matches one mutant's symptom only, and the unaffected goldens pass in the same run. Inputs deterministic (ENOTDIR from a file in place of the dir, also as root; logs filtered by dir and id) | real, deterministic |
| 7 | unsafe | production 1150 -> 1149: inout +1 (unsafe fn + block, recalculate_hash block gone), peer_msgs -1, torrent -1 (stop_mut), session 0 (-2 +2), cache 0, webseed 0: re-counted, credible. Tests +17 against +7 booked | F5 |

## Findings

### Medium (must fix)
- **F1 (session.rs:8203-8220 `cache_read`; note RW-19b-S8-note.md:73-77; OWNER D-10403 BUG-93 condition (c)).** The note
  says the queued step "is the next task of the session thread, so it runs before any further pulse or read of that
  torrent". It runs before the next pump, but not before further I/O of that torrent in the **current** task:
  (a) the same peer: `fill_output_buffer_impl` loops while `add_next_block` returns bytes (peer_msgs.rs:4636-4646, as
  upstream); after the failed read a fext peer sends a reject (:4787, bytes > 0), so the next queued request of that
  torrent is served at once: `cache_read` again -> another flush attempt (disk write) or `tr_ioRead` (disk read);
  (b) the other peers of that torrent later in the shuffled `pumpAllPeers` loop (peer_mgr.rs:6470-6474) do the same;
  (c) the rest of `bandwidth_pulse` (:6489-): `top_bandwidth_.allocate` can read peer sockets -> `client_got_block` ->
  `cache_write_block` -> trim -> a disk write of that torrent's span; then `do_idle_work` -> completeness ->
  `close_torrent_files` -> a close-flush of that torrent. (b)/(c) that fail run the error step inline (sound, stop earlier),
  but reads that succeed or fail do disk I/O before the stop. The BUG-93 test and G26r push one request only, so they do
  not see it. Change (option A, preferred, 0 unsafe): a pending set in the Cache, `pending_stop: BTreeSet<tr_torrent_id_t>`:
  `cache_read` inserts `f.tor_id` when it queues the step; `Cache::read` answers `Err(CacheFail::Io(libc::EIO))` at once
  (no flush, no `tr_ioRead`) for a pending id; `write_span` for a pending id returns
  `Err(CacheFail::Write(WriteFailure { tor_id, error: <stored copy>, resume: None }))` without IO, so any write path runs
  the error step inline before touching the disk; `cache_run` removes the id **before** it runs the error step (so the
  stop's own close-flush does its real IO, as now, and G26r/BUG-93/rw18 expected values stay). Add to the BUG-93 test (or
  G26r) a second crossing request of the same torrent served in the same task, and assert the logs show one "open" and
  the second request answered without IO; mutation: the guard off -> two "open" lines. Option B (no code): ask the OWNER
  to re-rule the condition to "before the next pump/next session-thread task", and correct the note to name (a)-(c).
  Either way, fix the note sentence.
- **F2 (session.rs:8161 SAFETY of `cache_run`; :8115-8117 `flush_torrent_files`; :8195-8197 `cache_flush_file`; note
  text of DEVIATIONS cache.010).** "none [borrow] is live at the error step ... no Cache, registry or torrent borrow live"
  is false for two callers: `cache_flush_file(this, tor: &tr_torrent, ..)` (from `close_torrent_file`) and
  `flush_torrent_files(this, tor: &tr_torrent)` pass a `tor` that is a protected shared reference across `cache_run`; on a
  failed write `cache_run` forms `&mut *tor` from the table and the stop writes the torrent under it (S2-a'/S2-b/S2-c of
  the design, the same UB as the base, not a regression). Change: append to the SAFETY text at :8161 "except the S2
  residual: through `cache_flush_file` and `flush_torrent_files` the caller's `tor: &tr_torrent` is live across the error
  step (as on the base); S8b (by-id `cache_flush_file`) and S8c (by-id `flush_torrent_files`) close it, S8a-S8c land in
  one batch"; same qualifier in the cache.010 row text and in the doc lines of `cache_flush_file` (:8194) and
  `flush_torrent_files` (:8116: "a failed write's error step is UB under this reference until S8c").

### Low (should fix)
- **F3 (session.rs:8177, :8161).** The resume branch returns `f.error.code()` when the Cache is gone; with `resume` set
  the error belongs to another torrent and cache.009 says the writer does not get it: `else { return 0 };`. In the SAFETY
  text "each Cache and registry borrow is a statement-scoped place borrow" is inexact (the first `cache` borrow spans the
  `let` and the `op` call): say "the first Cache and registry borrows end when `op` returns; the resume borrow is taken
  afresh".
- **F4 (S9 integration; A98-S9 webseed.rs:266).** S9's `with_peer` SAFETY text ends "except `on_block`'s cache write,
  which relies on P8 (RW-19b S9 note; open until S8 lands its step form or proof)". After both land, the write is
  `Step::CacheWrite` run from `run_steps` after `with_peer` returned: whoever integrates second drops that clause and marks
  P8 closed in the S9 note (cite this review). No other merge interaction found.
- **F5 (tests/cache_session_thread_test.rs; note "Unsafe").** Tests +17 against +7 booked. Most are forced (session-thread
  closures over raw pointers; signature changes bug88/bug38c/cache_test +3; rw18 +2), but three are cheap to cut: return
  `(dir, id)` from `s8_setup` (:118) so G27a (:182-) needs no `(*tor).id()` block (-1); one block for GCL's get/set/restore
  calls (:231-, -2). Target +14, and book the overrun against the +7 in the note.
- **F6 (paperwork; D-10403 BUG-93 condition (d)).** The deviation texts are only in the note ("not written to the record
  files"). The paperwork commit must write: the cache.006 extension (name BUG-93, the regression test
  `bug93_upload_read_flush_error_no_uaf`, and the F1 outcome), the new cache.010 row (with the F2 qualifier), the BUG-93
  LEDGER row with "upstream `Cache::read_block` cache.cc:175-184 never writes" (the note says 176-185) and "no UPSTREAM_BUGS
  row". Condition (d) is met only when those rows exist.
- **F7 (note RW-19b-S8-note.md, mode 0 of rw18).** The rw18 mode-0 case now asserts only the second-task snapshot; the
  first-task state (EIO, no error yet) is pinned by G26r only. Say so in the D-697 list (no assertion lost: the
  pre-change first-task values are the second-task values, which G26r and BUG-93 also pin).

## Must fix before integration
F1 (the BUG-93 "no further I/O before the stop" condition: guard or OWNER re-ruling, and the note sentence), F2 (`cache_run`
SAFETY and cache.010 text name the own-form residual until S8b/S8c).
