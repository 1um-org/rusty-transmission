# RW-01 mutations (worker 99-6, COORD 99, 2026-11-21)

Subject: the new `crates/libtransmission/src/tr_strbuf.rs` at commit 3c132723 (branch B99-RW01). Mutations M1-M20 of the design §4.4 (M13 run as two variants: reverse order, skip first).

How: the crate does not build at 3c132723 (call sites still on the old API until part 2), so the strbuf tests run through an isolation harness that compiles the real `tr_strbuf.rs` and the real `tests/strbuf_test.rs` (by `#[path]`) with minimal stand-ins (gtest macros as fatal asserts, `sv!`, `shim::B` as lossy Display, `shim::{CStrTemp, c_str, HasCStr}` copied, `file::tr_sys_path_dirname` copied from file_posix.rs). Harness and runner: `RW-01-harness/` (Cargo.toml, lib.rs, mutate.py; raw results `mutations.json`). Each mutant: edit `tr_strbuf.rs`, `cargo clean -p rw01-harness` + `cargo test` in the Linux container (scripts/dev.sh, plain debug build, no ASan), restore with `git checkout -- crates/libtransmission/src/tr_strbuf.rs`. No crash was simulated on the host; panicking mutants ran only in the container.

Unmutated baseline: `test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (26 tests: 15 existing + 10 goldens + `rw01_overwritten_terminator_cstr_empty`).

**Result: 21/21 killed (M1-M20, M13 in two variants), 0 survived.** M11 is killed on glibc (in-place realloc of the 8-byte block, design N-4).

| # | Mutation | Status | Failing tests (killers) | Output line |
|---|---|---|---|---|
| M1 | append: extend without popping the NUL first | KILLED | StrBuf_phase6_moved_from_nul_slot_no_panic, StrBuf_phase6_nul_slot_at_size, StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_clone_eq_display, StrBuf_rw01_cstr_tracks_every_append, StrBuf_rw01_ctor_and_append_all_order, StrBuf_rw01_heap_switch_when_size_plus_nul_exceeds_n, StrBuf_rw01_interior_nul_cstr_is_prefix, StrBuf_rw01_move_leaves_empty_terminated_source, StrBuf_rw01_overwritten_terminator_cstr_empty, StrBuf_rw01_popdir_table, StrBuf_rw01_strbuf_part_and_append_strbuf, StrbufTest_append, StrbufTest_assign, StrbufTest_cStr, StrbufTest_clear, StrbufTest_constructorAssign, StrbufTest_heap, StrbufTest_indexOperator, StrbufTest_iterators, StrbufTest_move, StrbufTest_movedFromStaysNulTerminated, StrbufTest_startsWith | `test result: FAILED. 3 passed; 23 failed` |
| M2 | append: no push(0) after extend | KILLED | StrBuf_phase6_moved_from_nul_slot_no_panic, StrBuf_phase6_nul_slot_at_size, StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_clone_eq_display, StrBuf_rw01_cstr_tracks_every_append, StrBuf_rw01_ctor_and_append_all_order, StrBuf_rw01_hascstr_matches_sv, StrBuf_rw01_heap_switch_when_size_plus_nul_exceeds_n, StrBuf_rw01_interior_nul_cstr_is_prefix, StrBuf_rw01_move_leaves_empty_terminated_source, StrBuf_rw01_overwritten_terminator_cstr_empty, StrBuf_rw01_popdir_table, StrBuf_rw01_strbuf_part_and_append_strbuf, StrbufTest_append, StrbufTest_assign, StrbufTest_cStr, StrbufTest_clear, StrbufTest_constructorAssign, StrbufTest_endsWith, StrbufTest_heap, StrbufTest_indexOperator, StrbufTest_iterators, StrbufTest_move, StrbufTest_movedFromStaysNulTerminated, StrbufTest_startsWith | `test result: FAILED. 1 passed; 25 failed` |
| M3 | clear: buf.clear() without push(0) | KILLED | StrBuf_rw01_clear_resize_assign_keep_nul, StrbufTest_clear | `test result: FAILED. 24 passed; 2 failed` |
| M4 | resize: off by one (resize(n + 1, 0) before the NUL) | KILLED | StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_popdir_table | `test result: FAILED. 24 passed; 2 failed` |
| M5 | popdir: in-place branch resize(parent.len() + 1) | KILLED | StrBuf_rw01_popdir_table | `test result: FAILED. 25 passed; 1 failed` |
| M6 | popdir: returns !changed | KILLED | StrBuf_rw01_popdir_table | `test result: FAILED. 25 passed; 1 failed` |
| M7 | Default as the derived form (empty Vec, no NUL) | KILLED | StrBuf_phase6_moved_from_nul_slot_no_panic, StrBuf_rw01_move_leaves_empty_terminated_source, StrbufTest_movedFromStaysNulTerminated | `test result: FAILED. 23 passed; 3 failed` |
| M8 | move (new_move, operator_move_assign) as mem::replace(src, src.clone()): moved-from not empty | KILLED | StrBuf_phase6_moved_from_nul_slot_no_panic, StrbufTest_movedFromStaysNulTerminated | `test result: FAILED. 24 passed; 2 failed` |
| M9 | c_str over &buf[..size()] (NUL excluded) | KILLED | StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_clone_eq_display, StrBuf_rw01_cstr_tracks_every_append, StrBuf_rw01_ctor_and_append_all_order, StrBuf_rw01_heap_switch_when_size_plus_nul_exceeds_n, StrBuf_rw01_move_leaves_empty_terminated_source, StrBuf_rw01_overwritten_terminator_cstr_empty, StrBuf_rw01_popdir_table, StrBuf_rw01_strbuf_part_and_append_strbuf, StrbufTest_move | `test result: FAILED. 16 passed; 10 failed` |
| M10 | c_str with from_bytes_with_nul(..).unwrap_or_default() | KILLED | StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_interior_nul_cstr_is_prefix | `test result: FAILED. 24 passed; 2 failed` |
| M11 | append: grow_to not counting the NUL (grow_to(size + len)) | KILLED | StrBuf_rw01_heap_switch_when_size_plus_nul_exceeds_n | `test result: FAILED. 25 passed; 1 failed` |
| M12 | grow_to takes the heap branch on every growth | KILLED | StrBuf_rw01_heap_switch_when_size_plus_nul_exceeds_n | `test result: FAILED. 25 passed; 1 failed` |
| M13a | append_all iterates the parts in reverse | KILLED | StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_clone_eq_display, StrBuf_rw01_ctor_and_append_all_order, StrBuf_rw01_interior_nul_cstr_is_prefix, StrBuf_rw01_move_leaves_empty_terminated_source, StrBuf_rw01_strbuf_part_and_append_strbuf, StrbufTest_cStr, StrbufTest_constructorAssign | `test result: FAILED. 18 passed; 8 failed` |
| M13b | append_all skips the first part | KILLED | StrBuf_phase6_moved_from_nul_slot_no_panic, StrBuf_phase6_nul_slot_at_size, StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_clone_eq_display, StrBuf_rw01_ctor_and_append_all_order, StrBuf_rw01_interior_nul_cstr_is_prefix, StrBuf_rw01_move_leaves_empty_terminated_source, StrBuf_rw01_overwritten_terminator_cstr_empty, StrBuf_rw01_popdir_table, StrBuf_rw01_strbuf_part_and_append_strbuf, StrbufTest_assign, StrbufTest_cStr, StrbufTest_clear, StrbufTest_constructorAssign, StrbufTest_endsWith, StrbufTest_indexOperator, StrbufTest_iterators, StrbufTest_move, StrbufTest_movedFromStaysNulTerminated, StrbufTest_startsWith | `test result: FAILED. 6 passed; 20 failed` |
| M14 | assign does not clear first | KILLED | StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_popdir_table | `test result: FAILED. 24 passed; 2 failed` |
| M15 | kept accessors at/at__2/operator_index/operator_index__2 bound pos < size() | KILLED | StrBuf_phase6_moved_from_nul_slot_no_panic, StrBuf_phase6_nul_slot_at_size, StrBuf_rw01_clear_resize_assign_keep_nul, StrBuf_rw01_move_leaves_empty_terminated_source, StrBuf_rw01_overwritten_terminator_cstr_empty | `test result: FAILED. 21 passed; 5 failed` |
| M16 | Clone as Self { buf: self.sv().to_vec() } (no NUL) | KILLED | StrBuf_rw01_clone_eq_display | `test result: FAILED. 25 passed; 1 failed` |
| M17 | Display over buf (prints the NUL) | KILLED | StrBuf_rw01_clone_eq_display | `test result: FAILED. 25 passed; 1 failed` |
| M18 | Deref over &buf (NUL included) | KILLED | StrBuf_rw01_clone_eq_display, StrBuf_rw01_hascstr_matches_sv, StrBuf_rw01_strbuf_part_and_append_strbuf | `test result: FAILED. 23 passed; 3 failed` |
| M19 | AsRef over &buf (NUL included) | KILLED | StrBuf_rw01_hascstr_matches_sv, StrBuf_rw01_strbuf_part_and_append_strbuf | `test result: FAILED. 24 passed; 2 failed` |
| M20 | c_str as from_bytes_until_nul(..).unwrap() | KILLED | StrBuf_rw01_overwritten_terminator_cstr_empty | `test result: FAILED. 25 passed; 1 failed` |

Notes
- M5: the design also names the file_test popdir cases; file_test does not run in the harness. G5 `rw01_popdir_table` kills it alone; part 2 may re-run M5 with file_test once the crate builds.
- M7 and M8: `mem::take` (the call-site move) goes through `Default`; M7 is killed by G3 and both moved-from tests; M8 mutates the kept `new_move`/`operator_move_assign` and is killed by the two moved-from tests (G3 uses `mem::take`, which M8 does not touch).
- Finding (harness, no product impact): a first run without `cargo clean -p` reused stale test binaries for some mutants (cargo's mtime fingerprint missed edits made within the same second across the Docker Desktop bind mount): results were shifted by one mutant, and M6 did not apply (anchor matched twice). Discarded; the table above is the second run with a clean rebuild per mutant. Mutation runs that edit and rebuild quickly in the container should force the rebuild.

## Unsafe count (scripts/count-unsafe.sh, rc 0 at each point)

| Point | tr_strbuf.rs | tests/strbuf_test.rs | TOTAL unsafe / SAFETY |
|---|---|---|---|
| base d88ae31f | 0 | 3 | 1911 / 1968 (derived: goldens commit minus its adapter's 1) |
| 439cfad7 (goldens on old code, adapter `cz` +1) | 0 | 4 | 1912 / 1969 |
| 3c132723 (rewrite) | 0 | 0 | 1908 / 1965 |

Delta vs base: tr_strbuf.rs 0 -> 0, strbuf_test.rs 3 -> 0, total -3 (design: production 0, tests -3). No unsafe moved into a helper or macro (D-685); the module has none.
