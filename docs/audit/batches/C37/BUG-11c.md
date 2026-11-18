# BUG-11c: torrent signals emitted after the borrow (A03-B1)

Commit 68a73c2b (branch C37-BUG11c). Decision D-4310.

## What changed
- torrent.rs: `pending_signals_` queue and `emit_pending_signals(tor)`; `_queued` variants of set_sequential_download, set_sequential_download_from_piece, set_files_wanted, set_file_priorities, recheck_completeness, do_idle_work, on_block_received (-> on_piece_completed / on_piece_failed), on_tracker_response; old names kept as wrappers for non-drainable callers.
- rpcimpl.rs: torrentSet helpers use the `_queued` variants and one drain per call; 7 stale aliasing SAFETY texts replaced.
- peer_mgr.rs: on_block_received_queued and do_idle_work_queued call sites; swarm observer closure types only.
- Observers take `tr_torrent_id_t` (done_, doomed_, got_metainfo_, started_, stopped_, swarm_is_all_upload_only_).
- Full details: docs/audit/batches/C37/BUG-11c-fixer-note.md.

## Rows added
- DEV torrent.590 (DEVIATIONS.md): 29 anchors (torrent.rs 20, rpcimpl.rs 7, peer_mgr.rs 2). devcheck d-orphan-tag was 29 before this row.
- No UPSTREAM_BUGS row (the fixer note does not name an upstream bug). No LEDGER row (the note suggests none).

## Tests
- SessionTest.c37_files_wanted_signal_after_mutation (tests/c37_regress.rs): before FAIL, after ok.
- SessionTest.c37_signal_order_trace: before and after identical output (19 lines), trace diff empty.
- `cargo test -p libtransmission --lib`: 1010 passed, 10 failed (subprocess_test x4, variant_test x6; they need the workspace build and pass with `cargo test --workspace --lib -- variant_test subprocess_test`: 52 passed).

## Evidence logs
- ci-logs/gr-C37-BUG-11c-before.log, ci-logs/gr-C37-BUG-11c-after.log
- ci-logs/trace-C37-BUG-11c-before.log, ci-logs/trace-C37-BUG-11c-after.log, ci-logs/trace-C37-BUG-11c.diff
- ci-logs/tests-C37-BUG-11c-after.log
- ci-logs/unsafe-C37-BUG-11c-before.txt, ci-logs/unsafe-C37-BUG-11c-after.txt (TOTAL 3490 to 3490)
- ci-logs/gates-C37-BUG-11c.log

## Deferred
See the fixer note, "Deferred": got_metainfo_ under the live &mut (peer_msgs.rs:3275); legacy wrappers (resume.rs, torrent_ctor.rs, peer_msgs.rs, tests/move_test.rs); wishlist mediator signals keep the raw pointer (BUG-55b).
