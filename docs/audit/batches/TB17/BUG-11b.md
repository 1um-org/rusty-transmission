# BUG-11b completion and file maps hold no back pointer

Record: D-2308. Fixer note: docs/audit/batches/TB17/BUG-11b-fixer-note.md (commit f8dcf6d).

## Change
- completion.rs: `tr_completion` holds a `tr_block_info` copy (`block_info_`), no AtomicPtr and no unsafe deref; no stored predicate. The wanted predicate (`tr_completion__PieceIsWantedFunc`, `&dyn Fn`) is a per-call parameter of `size_when_done`, `left_until_done`, `percent_done`, `status`. unsafe lines 5 -> 3.
- file_piece_map.rs: `tr_file_priorities` and `tr_files_wanted` store no map pointer; `new(&fpm)`; `set`, `set__2`, `piece_priority`, `piece_wanted` take `fpm` per call. unsafe lines 5 -> 2.
- torrent.rs: `tr_torrent::new` builds the maps and completion from `tm` before the move; no `Box::into_raw`, no placeholder. unsafe lines 324 -> 322.
- Tests adapted (API only, same assertions): completion_test.rs, file_piece_map_test.rs.

## DEV rows
- WITHDRAWN: torrent.011, completion.004.
- EDITED: completion.003 (predicate passed per call; new line numbers).
- ADDED: file_piece_map.004.
- UPSTREAM_BUGS: none.

## Tests
- tb17Bug11bCompletionHoldsNoBackPointer, tb17Bug11bFilesWantedAndPrioritiesTakeMapPerCall (crates/libtransmission/src/tests/tb17_regress.rs).
- GR before: ci-logs/gr-TB17-BUG-11b-before.log (14 E0061 compile errors; type-level fix).
- GR after: ci-logs/gr-TB17-BUG-11b-after.log (2 passed, 0 failed).
