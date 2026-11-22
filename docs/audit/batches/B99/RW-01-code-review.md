# RW-01 code review (worker 99-8, COORD 99, 2026-11-21)

Subject: `git diff d88ae31f 1f8a1d27 -- crates` on B99-RW01 (63 code files). Read-only review: no cargo, no docker. Line numbers are at 1f8a1d27 unless marked @d88ae31f.

**Verdict: ACCEPT WITH CHANGES** (0 MUST-FIX, 2 SHOULD-FIX, 8 NOTE). No behaviour change, dangling pointer or unsafe problem was found. The two SHOULD-FIX items are test-strength and record items only.

## What was checked, and the result

- **tr_strbuf.rs invariant (buf == content ++ [0]).** Every mutator keeps exactly one trailing NUL:
  - `new` does `grow_to(1)` then `push(0)`.
  - `clear` does `clear` then `push(0)`.
  - `resize` does `grow_to(n+1)`, `pop`, `resize(n,0)`, `push(0)` (:389-395).
  - `append` does `grow_to(len+args)`, `pop`, `extend`, `push(0)` (:416-421).
  - `append_all` and `assign` go through `append`/`clear`. `popdir` goes through `resize`/`assign`. `Clone` goes through `from_parts`. `Default` is `new()`, so `mem::take` leaves `[0]`.
  - Nothing public reaches `buf.len()` except through these methods. `data()` gives a raw pointer, which can change bytes but not the length. So `size() = len-1` (:233) cannot underflow.
- **grow_to (:559).** `total` counts the NUL. The heap-switch condition is the same as the old one. `reserve(total - len)` equals `args.len()`, so the old reserve amount is kept. No allocation is added per call.
- **at / operator_index (:178, :204).** The bound is `pos <= size()`, and `&mut buf[size()]` is the stored NUL slot. A non-NUL byte written there is dropped by the next `append`/`resize` (`pop`) and by `clear`, the same as upstream's `ensure_sz` rewrite. Until then only `c_str()` sees it, and it returns `""` there (DEV tr_strbuf.023, test `rw01_overwritten_terminator_cstr_empty`). `size()`, `sv()` and `Display` are not affected.
- **popdir (:505-530).** The in-place test uses `self.buf.as_ptr()` (same address as the old `data__2`), and the `to_vec()` copy is not new. G5 covers it, with 8 inputs plus the root cases.
- **Move.** `new_move`, `operator_move_assign` and the three production sites (torrent_metainfo.rs:923, :997, :1000) all use `mem::take`. The moved-from value is `new()`: size 0, `[0]`, a small reserved capacity. That matches the old observable state (empty, NUL in spare capacity after `ensure_sz`).
- **c_str() lifetimes.** I checked every `+` line that contains `c_str().as_ptr()` (grep over the diff). Each pointer is either an argument inside one call expression or comes from a named strbuf that outlives the call. Two cases need a closer look:
  - The temporaries in `tr_pathbuf::from_parts(..).c_str().as_ptr()` (daemon.rs:360, watchdir_inotify.rs:193, remove_test, session_test, test_fixtures) live until the end of the full expression, the same as the old `operator_auto()` temporaries.
  - The only stored pointer is `ret.hash_string = tor.info_hash_string().c_str().as_ptr()` (torrent.rs:6037). `info_hash_string()` returns `&tr_sha1_string` (torrent.rs:1193), so the pointer borrows from the torrent, as before.
  - No `let p = <temporary>.c_str().as_ptr();` exists.
- **C pointer provenance.** `c_str()` comes from `&self.buf`, which includes the NUL, so a C callee may now legally read the terminator. The old `*const u8` came from `buffer_.as_ptr()` with the NUL in spare capacity. No call site hands `sv().as_ptr()` or a `Deref` slice pointer to C (grep: the only `sv().as_ptr()` hits are the comment at tr_strbuf.rs:263 and an unrelated quark_test line).
- **Separators and parts.** Removed lines contain 64 `b'/'`. Added lines contain 63 `b"/"`. The one left over is `tr_strv_contains(oldpath, b'/')` (torrent.rs:7692), which is a search byte, not a part, and is unchanged. `b'_'` maps to `b"_"` once and `b'.'` maps to `b"."` once. I compared tuple parts with array parts on each line and found none dropped or reordered. `&CStr` parts became `.to_bytes()`, which is the same bytes as the old `append__3`, without the NUL.
- **NUL handling.** `c_str()` stops at the first interior NUL, which is what a C reader of the old raw pointer saw (G7). `HasCStr::c_str` is unchanged (G9). `.to_bytes()` and `.to_bytes_with_nul()` are used correctly: only the tests and the golden adapter `cz` use `_with_nul`.
- **Hot paths.** Per-byte sinks (`UrlSink::push_byte`, `BackInserter::put`, the hex `insert`, `append_sanitized_component`) moved from `append(&b)` to `append([b])`. That is one `grow_to` plus pop/extend/push, against grow_to/push/ensure_sz(grow_to) before. No heap allocation is added. `append(bformat!(..))` now moves the `Vec` instead of borrowing it, which is not an extra copy.
- **`//|` lines.** For each of the 63 files, I compared the sequence of lines that start with `//|` at d88ae31f and at 1f8a1d27. All 63 are identical. In tr_strbuf.rs the `//|` lines of removed members are kept, each with a `// [rewritten: RW-01]` note.
- **Tests (GT).** I counted test fns per file (`TEST!`/`TEST_F!`/`TEST_P!`/`#[test]`). Every file has the same count, except strbuf_test.rs, which goes from 15 to 26 (+10 goldens G1-G9 and G6b, +1 new-code test). All names are kept. Outside strbuf_test.rs, the changed test lines only change call shapes.
- **Unsafe.** strbuf_test.rs goes from 3 to 0: the `cstr_to_sv` line in `move` and the two `*x.c_str()` derefs. `tr_strbuf.rs` has 0 before and after. Production is 1150 -> 1150 and tests are 761 -> 758, as claimed (RW-01-part2-unsafe.log). No unsafe was moved into a helper or macro (D-685).
- **W3 commit 1f8a1d27.** It touches 7 files with 33 insertions and 33 deletions, and each change is one line replaced by one line. That matches RW-01-rebase-list.md rows 1-33. No neighbouring line is reformatted.
- **Records.** The DEV, WITHDRAWN and CORRECTION rows, UPSTREAM_BUGS notes, LEDGER `last-1to1:d88ae31f` and D-10520 are consistent with the code. devcheck reports 0 findings (RW-01-part2-devcheck.log).

## MUST-FIX

None.

## SHOULD-FIX

**SF-1. `movedFromStaysNulTerminated` cannot fail any more on its NUL assertion (strbuf_test.rs:384, :391).**

The old line `unsafe { *src.c_str() }` read the real first storage byte. The new line `src.c_str().to_bytes_with_nul()[0]` reads through `c_str()`, which returns `""` via `unwrap_or_default()` when there is no NUL (tr_strbuf.rs:273). For a buffer with `size() == 0`, both paths yield `0`, so this assertion always passes.

The test still has teeth through `src.size()`: M7 (empty Vec) is killed by the `size()` underflow. But a moved-from `[x]` with no NUL would pass. G3 (`nul_at(&src, 0)`) and `phase6_moved_from_nul_slot_no_panic` do cover the real byte, so there is no coverage gap overall. The line itself, though, changed meaning, not just call shape (GT rule).

Fix: read the stored byte, which is the faithful adaptation of `*c_str()`:
- `EXPECT_EQ!(0u8, src.at__2(src.size()))`, or
- `src.c_str().to_bytes_with_nul() == b"\0"` together with `src.at__2(0) == 0`.

Also update the RW-01-test-changes.md rows for :384/:391.

**SF-2. Two changed test lines outside `tests/` are not in RW-01-test-changes.md.**
- shim/iter.rs:141, in `#[test] copy_into_tr_strbuf_grows_past_inline_capacity`: `tr_strbuf<u8, 8>` became `tr_strbuf<8>`.
- announcer_http.rs:1465, in `mod uns03_golden`, `url_of`: `url.append__2(b"stale text")` became `url.append(b"stale text")`.

Both are call-shape-only changes. Worker rule 11 asks that every changed line of an existing test be listed with its reason. Add both rows.

## NOTE

- **N-1. Stale line references.** torrent.rs:6036 and :7996 still say "tr_strbuf.rs:627", and that line is not the NUL anchor any more. This is recorded as CORRECTION torrent.352/.501 and left in place under the W3 one-line rule. Fix the comments in a follow-up after the rebase.
- **N-2. The `Deref<Target=[u8]>` impl (tr_strbuf.rs:590) is not listed in DEV tr_strbuf.024.** The design (§1, N-9) and PLAN list it, and the doc comment warns against handing `as_ptr()` to C. Optionally add "Deref<[u8]> added" to the .024 text, so the API-shape row is complete.
- **N-3. Comment wording at tr_strbuf.rs:263.** It offers `sv().as_ptr()` as a stand-in for upstream `data() const`. Next to the `Deref` warning (:587-589), consider adding "(not for C: excludes the NUL)".
- **N-4. Non-building intermediate commits.** 3c132723 and be5f8509 do not build alone, which is stated in their messages and is the staging design (§5). Bisect over this range has to skip them. The squash or merge decision is the COORD's.
- **N-5. DEV tr_strbuf.023 changes behaviour only when the terminator has been overwritten,** which upstream treats as UB-tr_strbuf-002. No production code writes at `size()`: the only `at()`/`operator_index()` callers are in strbuf_test.rs. So there is no runtime difference on any production path.
- **N-6. `phase6_nul_slot_at_size` reads `*buf.at(3)` but never writes through it,** although its comment says "writable" (strbuf_test.rs:350-362). This is not changed by RW-01. `rw01_overwritten_terminator_cstr_empty` now covers the write.
- **N-7. `#[repr(C)]` was removed.** I searched for `*mut|*const` pointers to `tr_pathbuf`, `tr_urlbuf`, `tr_strbuf`, `tr_sha1_string` or `tr_sha256_string` and found none, so no FFI depends on the layout. This is consistent with the .024 statement.
- **N-8. `Clone` (`from_parts(&[self])`) and `clone_from` (now the default) do not keep capacity.** Upstream copy-assign does not either, in a way anyone can observe. No production code calls `clone` on a strbuf in a hot loop.
