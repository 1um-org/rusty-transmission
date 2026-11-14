# RF1 applied: review findings R01, R02, R03, R04, R05, R09, R11 and COORD items (Phase 2 Wave 1)

Format: `finding id / file:line (as reported)` → status. Lines are as reported; current positions may have moved.

## R01
- R01 file.rs:732 (`tr_sys_dir_get_files__2`) → fixed (renamed to plain `tr_sys_dir_get_files`)
- R01 file.rs:755 (`for(;;)` gap reason) → fixed (gap tag removed; `loop {` is the mapping, D-047d)
- R01 file.rs:772 (SAFETY above `if`) → fixed (`let name_sv = unsafe {…}` with SAFETY directly above)
- R01 config_dir_lock.rs:119 (`operator_basic_string_view`) → fixed (COORD item 1)
- R01 config_dir_lock.rs:122 (`(void)` gap tag) → fixed (tag removed; `let _ =` per D-047d)
- R01 lock_file.rs, rulebook notes → no change (sign-off)

## R02
- R02 file_posix.rs:276/283 (S_ISREG/S_ISDIR inline) → fixed (`shim::sys::S_ISREG/S_ISDIR` added, D-039)
- R02 file_posix.rs:403 (`find_last_not_of`, no tag) → fixed (`shim::sv_find_last_not_of`)
- R02 file_posix.rs:420 (`find_last_of`, no tag) → fixed (`shim::sv_find_last_of`)
- R02 file_posix.rs:649-651 (upstream 397-400) → fixed (UB-file_posix-001 logged, anchor added)
- R02 file_posix.rs:547 (`let mut error`, file_posix.101) → not applied (reason: the rebinding is needed for the lifetime; with `mut error` in the signature the build fails with E0597 at `error = Some(&mut local_error)`; deviation kept, reason in DEVIATIONS.md is accurate)
- R02 file_posix.rs:69 (`HAVE_SENDFILE64` block reason) → fixed (reason now names the taken `__linux__` branch)
- R02 file_posix.rs:81 (same reason class) → fixed (no change needed; the `__APPLE__` branch is out-of-scope platform)
- R02 rulebook notes → not applicable here (RULEBOOK 1.1 already covers; config-macros fixed, COORD 5)

## R03
- R03 file_posix.rs:88-89 (missing shim import) → fixed (`use crate::shim::*;` at line 3 present; build green)
- R03 file_posix.rs:966 et al. (bare `errno()`/`set_errno()`) → fixed (all outside `//|` lines now `shim::errno()` / `shim::set_errno()`)
- R03 file_posix.rs:1634/1646/1586 (`sv_find`, `B`, `cstr_to_sv` unresolved) → fixed (import line 3; build green)
- R03 file_posix.rs:1638 (`operator_basic_string_view`) → fixed (COORD item 1)
- R03 file_posix.rs:1469-1471 (upstream 933-935, default arm) → fixed (UB-file_posix-003 logged, anchor added)
- R03 file_posix.rs:1103 (upstream 692, second candidate) → fixed (UB-file_posix-004 logged, anchor added)
- R03 file_posix.rs:1384-1385 (initializer-list insert, untagged) → fixed (`[gap: stl vector::insert of an initializer list]`)
- R03 file_posix.rs:1814 vs 236 (`(path,)` vs `(&path,)`) → fixed (both `(&path,)`)
- R03 file_posix.rs:1337-1338 (`using namespace`, untagged) → fixed (`[no-equivalent: using-directive]`)
- R03 file_posix.rs:1456/1464/1472 (break tag phrase) → fixed (D-043 standard phrase, 3 sites)
- R03 file_posix.rs:960 (redundant `as` cast on mkstemp) → fixed
- R03 rulebook notes (shim import form, D-043 in 1.0) → no change here (RULEBOOK 1.1 applied by RE1)

## R04
- R04 file_capacity.rs:486 (`QCMD`) → fixed (`crate::shim::sys::QCMD`, present before RF1)
- R04 file_capacity.rs:176-178, 274-277 (`_PATH_MOUNTED` hard-coded) → fixed (`shim::sys::_PATH_MOUNTED`, present before RF1)
- R04 file_capacity.rs:53-56 (`btodb` literal 10) → fixed (`shim::sys::QIF_DQBLKSIZE_BITS`, present before RF1)
- R04 file_capacity.rs:191-207, 290-306 (`while` with assignment, gap) → fixed (block-condition form, present before RF1)
- R04 file_capacity.rs:485 (long line) → fixed (wrapped)
- R04 platform.rs:144-149 and the 8 other `if (auto x = …; c)` sites (145, 196, 219, 262, 307, 359, 403, 413, 489) → fixed (R4.10 wrapper `{ … } }` restored, init variable scoped)
- R04 platform.rs:218-223, 258-266 (`filename`, `it` scope) → fixed (as above)
- R04 platform.rs platform.009 tags (all sites) → fixed (tags removed, rule-mandated; DEV platform.009 withdrawn)
- R04 platform.rs:242 (`begin += search.len()`) → fixed (`wrapping_add`); `[gap: stl advance]` removed (R4.15 `std::advance` in 1.1)
- R04 platform.rs:244 (`begin + i`) → fixed (`wrapping_add`)
- R04 platform.rs:264 (`it + Home.len()`, `replace` untagged) → fixed (`wrapping_add`; `[gap: stl replace]` added, not in 1.1)
- R04 platform.rs:344 (long line) → fixed (wrapped)
- R04 platform.rs BUILD_MAC_CLIENT gap tags (79, 423) → fixed (`[no-equivalent-block: inactive configuration (BUILD_MAC_CLIENT undefined)]`; documented in config-macros.md §4)
- R04 rulebook notes → covered by RULEBOOK 1.1 (RE1) and COORD 5

## R05
- R05 tr_getopt.rs:436/439 (printf vs bprint ordering) → fixed (D-045: `bprint!`/`beprint!` write through C stdio `fwrite`)
- R05 tr_getopt.rs:468, 553, 580-584 (unnecessary `unsafe` around `*setme_optarg`) → fixed (writes are safe code; reads of argv keep their own SAFETY notes)
- R05 tr_getopt.rs:567 (SAFETY not directly above) → fixed
- R05 tr_getopt.rs:110 (`<cstdio>` tag phrase) → fixed (`#include of C/C++ standard library`, D-047e; `use libc;` follows)
- R05 lru_cache.rs:183 (`erase__2(&self)` writes through pointer, UB) → fixed (associated fn without receiver, D-047b; DEV lru_cache.002 reason updated)
- R05 lru_cache.rs:200, 223, 246 (`find`, `find__2`, `get_free_slot` visibility) → fixed (private)
- R05 lru_cache.rs:238 (`null_mut()` on `*const`) → fixed (`std::ptr::null()`)
- R05 observable.rs:209 (implicit default ctor) → fixed (`SimpleObservable::new()` and `impl Default`)
- R05 observable.rs:74 (upstream observable.h:40) → fixed (UB-observable-001 logged, anchor added)
- R05 observable.rs:132 (private alias) → fixed (`pub type`)
- R05 interned_string.rs:114 (`quark()` return type) → fixed (`tr_quark`)
- R05 interned_string.rs:18 (`interned_string.001`) → fixed (tag removed; DEV withdrawn per D-044)

## R09
- R09 block_info_test.rs:1 (W1, not in tests/mod.rs) → moot (already wired: tests/mod.rs line 19 `pub mod block_info_test;`)
- R09 getopt_test.rs:84 (out-of-bounds read, soft EXPECT_LT) → fixed (kept as upstream per D-047g; SAFETY states the condition; UB-getopt_test-001 logged, anchor added)
- R09 getopt_test.rs:87 (same, expected_args) → fixed (as above)
- R09 getopt_test.rs:71 (`unsafe` without SAFETY) → fixed
- R09 getopt_test.rs:79 (`while {` unsafe without SAFETY) → fixed
- R09 getopt_test.rs:67 (`*const i8`) → fixed (already `c_char`; DEV getopt_test.001 already withdrawn)
- R09 getopt_test.rs:51 (`len() - 2`) → fixed (`wrapping_sub`)
- R09 strbuf_test.rs:67 (`*const u8` for `char const*`) → fixed (`*const c_char` via `c"…"`; constructor cast logged as strbuf_test.001/.002)
- R09 strbuf_test.rs:221, 238 (`end - begin`) → fixed (`wrapping_sub`)
- R09 strbuf_test.rs:264 (operand replaced by conversion) → not applied (the `cstr_to_sv` conversion is the R4.15 mapping of the implicit gtest conversion; kept as DEV strbuf_test.003 with the corrected reason)
- R09 strbuf_test.rs:75, 85, 263 (tag between SAFETY and unsafe) → fixed (tag above SAFETY)
- R09 values_test.rs:35, 38 (rule-mandated f64 casts logged) → fixed (tags removed; DEV values_test.001/.002 withdrawn)
- R09 DEVIATIONS.md:229 (strbuf_test.003 reason) → fixed (reason rewritten)

## R11
- R11 utils_test.rs:146 (`tr_strv_ends_with__2(…, b'g')`, wrong overload) → fixed (string_view overload with `sv!("g")`)
- R11 utils_test.rs:557 (`&[nullchar][..0]` not the R4.15 mapping) → fixed (`crate::shim::cstr_to_sv(&nullchar)` with SAFETY)
- R11 utils_test.rs:403 (`c_char` not imported) → fixed (`use std::ffi::{c_char, c_void};` present, build green)
- R11 copy_test.rs:46, 56, 84, 123 (member functions at module level) → fixed (already in `impl CopyTest` blocks; DEV copy_test.001 withdrawn before RF1)
- R11 copy_test.rs:46, 56 (`c_char`, `c_void` import) → fixed (import present)

## COORD items
- 1. `operator_basic_string_view` → `operator_string_view` in tr_strbuf.rs and all callers (config_dir_lock, file_posix, utils, tests/crypto_test, tests/test_fixtures) → fixed
- 2. shim: `bprint!`/`beprint!` through C stdio with `libc::fwrite` (D-045) → fixed; `sv_find_first_of`, `sv_find_first_not_of`, `sv_find_last_of`, `sv_find_last_not_of` (`SV_NPOS = usize::MAX`) with unit test `sv_find_of_and_not_of` → fixed; used at file_posix.rs (find_last_not_of, find_last_of, find_first_not_of) and gap tags removed
- 3. D-046 (LB's) → not in scope. D-047b (`erase__2`) → fixed. D-047g (getopt_test raw reads, SAFETY + UB log) → fixed. D-044 (`interned_string.001` withdrawn) → fixed
- 4. Upstream bugs R02/R03 named: file-posix.cc:397-400, :474, :933-935 (+ :692) → fixed (UB-file_posix-001..004); observable.h:40 (R05) → fixed (UB-observable-001); getopt-test (D-047g) → fixed (UB-getopt_test-001)
- 5. docs/config-macros.md: USE_COPY_FILE_RANGE defined by file-posix.cc (active), USE_SENDFILE64 inactive, BUILD_MAC_CLIENT undefined → fixed; `[gap:` tags covered by RULEBOOK 1.1 removed (BUILD_MAC_CLIENT, `std::search`, `std::advance`, `(void)`, `for(;;)`, `find_*_of`, `find_last_*`)

## Deviation ledger changes
- Added: none.
- Updated: lru_cache.002 (reason now D-047b), strbuf_test.001/.002 (reason: constructor casts to `*const u8`), strbuf_test.003 (reason: R4.15 conversion of the gtest operand), file_posix.101 kept (reason verified by E0597).
- Withdrawn: interned_string.001 (D-044), values_test.001, values_test.002 (rule-mandated f64 literals), platform.009 (R4.10 wrapper).

## Upstream bugs added (UPSTREAM_BUGS.md)
- UB-file_posix-001 (file-posix.cc:397-400), UB-file_posix-002 (:474), UB-file_posix-003 (:933-935), UB-file_posix-004 (:692)
- UB-observable-001 (observable.h:40)
- UB-getopt_test-001 (getopt-test.cc:52-53)
