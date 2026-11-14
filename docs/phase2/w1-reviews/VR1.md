# VR1 verification: RF1 fixes for R01, R02, R03, R04, R05, R09, R11 and COORD items (Phase 2 Wave 1)

Scope: commit 54f9819 (RF1) against the review reports and `docs/phase2/w1-reviews/RF1-applied.md`. No source file edited. Checks run: `git show 54f9819` diff read for all 12 files in scope; `line-check --upstream upstream` run on all 12 (all OK); `//|` lines in the RF1 diff: none changed; removed assertions: none weakened (same kind, same expected value); `unsafe` sites in the 12 files checked for a SAFETY line directly above; `tests/mod.rs` wiring; grep for stale names; `ci-logs/ci-run-p2w1-RF1.log` ends `CI PASSED`.

## Per-finding status

### R01 (file.rs, config_dir_lock.rs)
- file.rs:732 `tr_sys_dir_get_files__2` → fixed (plain name; no `__2` callers remain).
- file.rs:755 `for(;;)` gap reason → fixed (tag removed; `loop` per D-047d).
- file.rs:772 SAFETY above `if` → fixed (`let name_sv = unsafe {…}`, SAFETY directly above).
- config_dir_lock.rs:119 `operator_basic_string_view` → fixed (COORD 1).
- config_dir_lock.rs:122 `(void)` gap tag → fixed (`let _ =`, D-047d).
- lock_file.rs / rulebook notes → no change (not re-checked; outside the 12 files).

### R02 (file_posix.rs, part 01)
- :276/:283 inline S_ISREG/S_ISDIR → fixed (`shim::sys::S_ISREG/S_ISDIR`, D-039).
- :403 `find_last_not_of` untagged → fixed (`shim::sv_find_last_not_of`).
- :420 `find_last_of` untagged → fixed (`shim::sv_find_last_of`).
- :649-651 suspected upstream bug unlogged → fixed (UB-file_posix-001 logged, anchor present, text matches the finding).
- :547 `let mut error = error;` reason "wrong" → justification ACCEPTED. With `mut error` in the signature the local borrow outlives its scope (the parameter lifetime outlives the function), so the shadowing rebinding is needed; the DEV reason ("lifetime workaround") is the right one.
- :69 HAVE_SENDFILE64 reason → fixed (reason names the taken `__linux__` branch).
- :81 same class → no change needed (accepted).
- rulebook notes (USE_COPY_FILE_RANGE, D-039, R4.26 phrase) → covered by docs/config-macros.md (COORD 5) and RULEBOOK 1.2 / D-039; not re-checked in RULEBOOK.md text.

### R03 (file_posix.rs, part 02)
- :88-89 missing shim import → fixed (`use crate::shim::*;` line 3; CI green).
- :966 and other bare `errno()`/`set_errno()` → fixed (grep: none left outside `//|`).
- :1634/:1646/:1586 unresolved `sv_find`/`B`/`cstr_to_sv` → fixed (CI green).
- :1638 `operator_basic_string_view` → fixed (COORD 1).
- :1469-1471 default arm unlogged bug → fixed (UB-file_posix-003 logged, anchor present).
- :1103 second candidate → fixed (UB-file_posix-004 logged, anchor present).
- :1384-1385 initializer-list insert untagged → fixed (`[gap: stl vector::insert of an initializer list]`).
- :1814 vs :236 `(path,)` vs `(&path,)` → fixed (both `(&path,)`; lines 238, 358, 1820).
- :1337-1338 `using namespace` untagged → fixed (`[no-equivalent: using-directive]`).
- :1456/:1464/:1472 break tag phrase → fixed (D-043 standard phrase).
- :960 redundant cast → fixed.

### R04 (file_capacity.rs, platform.rs)
- file_capacity.rs:486 `QCMD` → fixed (`crate::shim::sys::QCMD`, exists at shim/sys.rs:58).
- file_capacity.rs:176-178, 274-277 `_PATH_MOUNTED` → fixed (`shim::sys::_PATH_MOUNTED`).
- file_capacity.rs:53-56 `btodb` literal 10 → fixed (`shim::sys::QIF_DQBLKSIZE_BITS`).
- file_capacity.rs:191-207, 290-306 `while` with assignment → fixed (block-condition form, D-042).
- file_capacity.rs:485 long line → fixed (wrapped).
- platform.rs:144-149 and the other `if (auto x = …; c)` sites → fixed (`{ let … } }` wrapper restored at all 9 sites).
- platform.rs:218-223, 258-266 scope leak → fixed (as above).
- platform.009 tags → fixed (no tag left; DEV entry withdrawn in the ledger).
- platform.rs:242, :244, :264 integer `+` → fixed (`wrapping_add`); `[gap: stl replace]` added (rule has no row; gap form is allowed).
- platform.rs:344 long line → fixed (wrapped), but see remaining finding R-P1.
- BUILD_MAC_CLIENT gap tags → fixed (`[no-equivalent-block: inactive …]`; config-macros.md §4 row added).
- rulebook notes (missing sys group, BUILD_MAC_CLIENT row, std::search/advance) → covered (shim.md, config-macros.md, strings-containers.md rows for std::search/std::advance/find_*_of).

### R05 (tr_getopt.rs, lru_cache.rs, observable.rs, interned_string.rs)
- tr_getopt.rs:436/439 printf vs bprint ordering (wrong-behaviour) → fixed (D-045: `bprint!`/`beprint!` write via `libc::fwrite` to C stdout/stderr, same stream as `printf`; verified in shim/strings.rs).
- tr_getopt.rs:468/553/580-584 unnecessary `unsafe` on `*setme_optarg` → fixed (writes are safe; argv reads keep SAFETY).
- tr_getopt.rs:567 SAFETY not directly above → fixed.
- tr_getopt.rs:110 `<cstdio>` tag phrase → fixed (D-047e phrase, `use libc;` follows).
- lru_cache.rs:183 `erase__2(&self)` writing through a pointer (wrong-behaviour/UB) → fixed (receiverless `fn erase__2(entry)`, D-047b; DEV lru_cache.002 line updated to 183). Note: `Self::erase__2` callers verified at :100, :124, :143, :256.
- lru_cache.rs:200/223/246 visibility → fixed (private).
- lru_cache.rs:238 `null_mut()` on `*const` → fixed (`std::ptr::null()`).
- observable.rs:209 implicit default ctor → fixed (`new()` + `impl Default`).
- observable.rs:74 unlogged upstream bug → fixed (UB-observable-001 logged, anchor present).
- observable.rs:132 private alias → fixed (`pub type`).
- interned_string.rs:114 `quark()` return type → fixed (`tr_quark`).
- interned_string.rs:18 `interned_string.001` → fixed (tag removed; WITHDRAWN per D-044).
- Deviation judgements of R05 (lru_cache.001/.003/.004/.005, observable.006 etc.) → not changed by RF1; not re-judged here.

### R09 (test files)
- block_info_test.rs:1 not wired → MOOT accepted: `pub mod block_info_test;` at tests/mod.rs:19.
- getopt_test.rs:84, :87 soft EXPECT_LT then raw read past `expected_n` (wrong-behaviour) → justification ACCEPTED under D-047g (explicit ruling for test-body raw reads: translated as upstream, SAFETY states the condition, UB-getopt_test-001 logged). Caveat, not a blocker: the read is out of bounds in Rust when the expectation has already failed; D-033 (upstream overflows panic) would avoid it. Recorded as an accepted risk.
- getopt_test.rs:71, :79 `unsafe` without SAFETY → fixed.
- getopt_test.rs:67 `*const i8` → fixed (`c_char`; no `i8` left in the file).
- getopt_test.rs:51 `len() - 2` → fixed (`wrapping_sub`).
- strbuf_test.rs:67 `*const u8` for `char const*` → fixed (`c"…".as_ptr()` as `*const c_char`; constructor casts logged as strbuf_test.001/.002).
- strbuf_test.rs:221, :238 `end - begin` → fixed (`wrapping_sub`).
- strbuf_test.rs:264 operand replaced by conversion → justification ACCEPTED: gtest compares `string_view` with `char const*`, so the `cstr_to_sv` conversion is the R4.15 mapping of the implicit conversion; DEV strbuf_test.003 kept with the corrected reason.
- strbuf_test.rs:75, :85 tag between SAFETY and unsafe → fixed.
- strbuf_test.rs:263 tag between SAFETY and unsafe → NOT fixed (see R-S1). RF1's "fixed" claim for this site is rejected.
- values_test.rs:35, :38 tags → fixed (tags removed, DEV values_test.001/.002 WITHDRAWN). Formatting regression, see R-V1.
- DEVIATIONS.md:229 strbuf_test.003 reason → fixed (reason rewritten, now describes the conversion).

### R11 (utils_test.rs, copy_test.rs)
- utils_test.rs:146 wrong overload (wrong-behaviour) → fixed (string_view overload `tr_strv_ends_with(sv!(…), sv!("g"))`; same expected result).
- utils_test.rs:557 hand-built empty slice → fixed (`cstr_to_sv(&nullchar)` with SAFETY; same expected value).
- utils_test.rs:403 `c_char` not imported → fixed (`use std::ffi::{c_char, c_void};` line 2).
- copy_test.rs:46, :84, :123 members at module level → fixed (already in `impl CopyTest` blocks at lines 47, 89, 129; DEV copy_test.001 WITHDRAWN).
- copy_test.rs:46, :56 `c_char`/`c_void` import → fixed (line 2).

### COORD items
- 1 `operator_basic_string_view` → fixed in tr_strbuf.rs and callers. Remaining stale copy in tracked `crates/libtransmission/parts/file_posix.cc.02.rs.part:687` (R-P2).
- 2 shim C-stdio `bprint!`/`beprint!`, `sv_find_*_of` (with unit test), S_ISREG/S_ISDIR → fixed.
- 3 D-047b, D-047g, D-044 → fixed (as above).
- 4 UB logs UB-file_posix-001..004, UB-observable-001, UB-getopt_test-001 → fixed; each has an upstream location, a kind, and an anchor present in code.
- 5 docs/config-macros.md (USE_COPY_FILE_RANGE, USE_SENDFILE64, BUILD_MAC_CLIENT) → fixed.

## Spot checks on the RF1 diff
- No `//|` line changed (grep of the diff for `//|` additions/removals: empty). `line-check` OK on all 12.
- No assertion removed, downgraded or weakened: `EXPECT_NEAR(1000.0)` and `(1.0)` keep their values; `wrapping_sub` in a const assert is equivalent for len >= 2.
- New or moved `unsafe` sites all have a SAFETY note (checked by script; the one exception is R-P1).
- Non-rule changes: each either has a deviation entry (strbuf_test.001/.002/.003, lru_cache.002, file_posix.101, file_capacity.001) or is rule-mandated (D-039, D-042, D-043, D-044, D-045, D-047). The `tr_getopt` `let __arg = unsafe {…}` restructure and the `tr_strv_to_buf(` wrap are not semantic changes.
- DEVIATIONS.md is append-only: copy_test.001, getopt_test.001 and interned_string.001 still show their original DEV lines with WITHDRAWN lines appended below. Accepted under the append-only rule.

## Remaining findings
- crates/libtransmission/src/platform.rs:348-349 — §7 SAFETY directly above the `unsafe` — the SAFETY note sits above `return tr_strv_to_buf(`, one line above the `unsafe { shim::cstr_to_sv(appname) }`, after RF1 wrapped the line — cosmetic (R-P1)
- crates/libtransmission/src/tests/strbuf_test.rs:263 — §7/§8 — `// [deviation: strbuf_test.003]` sits between the SAFETY note (262) and the `unsafe` (264); RF1 claimed fixed — cosmetic (R-S1)
- crates/libtransmission/src/tests/values_test.rs:35,37 — formatting — the two `EXPECT_NEAR!` lines are indented 8 spaces inside a 4-space body after the tag removal — cosmetic (R-V1)
- crates/libtransmission/parts/file_posix.cc.02.rs.part:687 — COORD 1 — tracked part file still names `operator_basic_string_view` — cosmetic (not compiled) (R-P2)

## Per-file verdicts
- crates/libtransmission/src/file.rs: sign-off
- crates/libtransmission/src/config_dir_lock.rs: sign-off
- crates/libtransmission/src/file_posix.rs: sign-off (UB logs and the file.rs/file_posix.101 DEV reason accepted)
- crates/libtransmission/src/file_capacity.rs: sign-off
- crates/libtransmission/src/platform.rs: sign-off (R-P1 cosmetic)
- crates/libtransmission/src/tr_getopt.rs: sign-off
- crates/libtransmission/src/lru_cache.rs: sign-off
- crates/libtransmission/src/observable.rs: sign-off
- crates/libtransmission/src/tests/strbuf_test.rs: sign-off (R-S1 cosmetic; the 264 justification accepted)
- crates/libtransmission/src/tests/getopt_test.rs: sign-off (84/87 accepted under D-047g; caveat above)
- crates/libtransmission/src/tests/utils_test.rs: sign-off
- crates/libtransmission/src/tests/copy_test.rs: sign-off

## Rejected justifications
- RF1 "R09 strbuf_test.rs:263 fixed (tag above SAFETY)": rejected, the tag is still between SAFETY and unsafe (R-S1).
