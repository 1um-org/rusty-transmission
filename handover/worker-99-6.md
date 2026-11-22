# Handover: worker 99-6 (RW-01 part 1, implementer), COORD 99, 2026-11-21

Worktree `target/wt/B99-RW01`, branch `B99-RW01` (base d88ae31f). Build dir `target/` kept (target/linux = libtransmission build of the goldens commit; target/rw01-harness = isolation harness). `upstream/` rsynced in.

## Done (commits)
- 48c29eac design note updated with the COORD rulings (MF-1, MF-2, SF-1..SF-4; design §8) and D-10520.
- 439cfad7 goldens G1-G9 + G6b in tests/strbuf_test.rs (section "RW-01 golden", adapter module `rw01`), on the OLD code: 26/26 strbuf tests pass (log docs/audit/batches/B99/RW-01-goldens-old.log).
- 3c132723 tr_strbuf.rs rewrite (every `//|` line unchanged and in place: checked by diff); strbuf_test.rs adapter swap + design §4.3 lines + new `rw01_overwritten_terminator_cstr_empty`. **The crate does not build at this commit** (call sites still old API).
- d46f69e5 mutations M1-M20: 21/21 killed via the isolation harness (docs/audit/batches/B99/RW-01-mutations.md, RW-01-harness/); unsafe tr_strbuf.rs 0 -> 0, strbuf_test.rs 3 -> 0, total 1911 -> 1908.

## New API (tr_strbuf<const N>)
`new`, `from_parts(&[&[u8]])`, `append<R: AsRef<[u8]>>(R)` (single byte: `append([c])`), `append_all(&[&[u8]])`, `assign(&[&[u8]])`, `c_str() -> &CStr` (`.as_ptr()` for C), `sv`, `size`, `empty`, `data`, `clear`, `resize`, `popdir`, `Deref<[u8]>`, `AsRef`, `Default`(=new), `Clone`, `PartialEq`, `Display`, `HasCStr`. Kept test-only (MF-2): `begin/end/begin__2/end__2`, `at(&mut)->&mut u8`, `at__2`, `operator_index*`, `starts_with{,__2,__3}`, `ends_with{,__2,__3}`, `new_move`, `operator_move_assign`. Removed: `new__2`, `append__2/3/4`, `operator_assign`, `operator_add_assign`, `operator_string_view`, `operator_auto`, `operator_eq`, `data__2`, `push_back`, traits `tr_strbuf__Arg(s)`, aliases `tr_strbuf__value_type/const_reference`.

## Next (part 2)
1. Call sites per design §2 (59 files / 411 lines incl. MF-1 rows); C3 non-W3, C4 W3 (33 lines, 7 files); write `docs/audit/batches/B99/RW-01-rebase.txt` (§5 format, include resume.rs:513). Watch N-5 (`&name[..]` at torrent.rs:7715) and inherent `starts_with(&u8)` shadowing `[u8]::starts_with` on strbufs (use `.sv().starts_with(..)`).
2. Records (not done in part 1): DEVIATIONS new rows tr_strbuf.023 (p6-fix, c_str), .024 (compile, API shape/struct); WITHDRAWN .011, .020, strbuf_test.003; CORRECTION .001-.010, .012-.015, .017, .021, .022 (kept methods over NUL-in-Vec; move = mem::take), strbuf_test.001/.002; the rows' line numbers moved (tr_strbuf.rs is now 641 lines) - re-check with devcheck. UPSTREAM_BUGS notes UB-tr_strbuf-001/-002; LEDGER `last-1to1:d88ae31f`; PLAN status line (N-9: From/Extend/fmt::Write/append_all! not built).
3. Unit record: changed lines of existing tests in strbuf_test.rs (vs 439cfad7, `git diff 439cfad7 3c132723 -- crates/libtransmission/src/tests/strbuf_test.rs`): line 2 `use std::ffi::c_char;` removed (unused after :263); 38, 43, 153, 157 append; 58 assign; 72, 95, 128, 180, 193, 212, 229, 253, 272, 313, 354, 370, 383, 390 ctor; 81, 133, 138 ctor inside kept operator_move_assign; 151 type; 261-263 anchor/SAFETY/unsafe -> `path.c_str().to_bytes()`; 351, 367-368 comments; 387-388, 395-396 SAFETY/unsafe -> `to_bytes_with_nul()[0]`; golden adapter lines (Sb, mk3, app, app_all, byte, asg2, cz, take, mv, mk_sb, app_sb, len).
4. Once the crate builds: `scripts/dev.sh cargo test -p libtransmission --lib strbuf` (expect 27 incl. shim::iter test), file_test popdir cases for M5, clippy, then the COORD's gates.

## Gotchas
- Mutation/edit loops in the container: cargo's mtime fingerprint can miss an edit made within the same second across the bind mount (stale binary); `cargo clean -p <pkg>` before each run (see RW-01-mutations.md).
- Harness run: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/rw01-harness/target cargo test --offline --manifest-path target/rw01-harness/Cargo.toml`.
- `git stash` is shared by all worktrees: do not use it for mutations; use `git checkout -- <file>`.
