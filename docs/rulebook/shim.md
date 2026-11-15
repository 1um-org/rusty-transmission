# shim.md

Rule IDs detailed here: §11. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

Hand-written support code in `crates/libtransmission/src/shim/` (`pub mod shim;` in `lib.rs`; re-exported to `utils` through the `libtransmission` crate). It is not translated code: it has no line format, no ledger rows, and is written and tested by the Dependencies/FFI session (not translators). Translators only call it. It must provide at least the following names (additions go through the orchestrator, §13):

| Group | Names |
|---|---|
| Numbers | `trait CInt` (implemented for `u8..u64`, `i8..i64`, `usize`, `isize`): `cast::<U>()`, `wrapping_add/sub/mul/neg`, `count_ones`, `leading_zeros`, `trailing_zeros`, `MAX`, `MIN`, `BITS`, `IS_SIGNED`, assoc. type `Unsigned`; `from_chars_int` |
| Strings/bytes | `sv!("lit")`, `B(&[u8])` (Display), `cstr_to_sv(*const c_char) -> &'static [u8]`, `c_str(&[u8]) -> CStrTemp` (`as_ptr()`), `sv_find`, `sv_starts_with`, `sv_ends_with`, `sv_find_first_of`, `sv_find_first_not_of`, `sv_find_last_of`, `sv_find_last_not_of` (`usize` results, `npos = usize::MAX`), `trait HasCStr` (contract: `fn c_str(&self) -> *const c_char`, NUL-terminated, valid while `self` is unchanged), `bescape`, `bdecode`, `slice_from_raw_parts`, `slice_from_raw_parts_mut`, `locale` |
| Formatting | `bformat!`, `bwrite!`, `bprint!`, `beprint!` (C stdio `stdout`/`stderr`, D-045), `FormatToNResult { out, size }`, `fmt_runtime`, `format_to_n`, `fmt_float`, `fmt_alt_octal`, `fmt_locale_int`, `fmt_locale_float`, `fmt_strftime`, `fmt_strftime_gmt`, `fmt_chrono` |
| Globals | `Global<T>` (`new(fn() -> T)`, `unsafe get(&self) -> &mut T`), `TypeMap` (generic static data members, keyed by `TypeId`) |
| Smart pointers | `SharedPtr<T>`, `WeakPtr<T>`, `make_shared`, `make_shared_esft`, `AssertSend<T>`, `nullptr_t` |
| Concurrency | `Mutex`, `RecursiveMutex`/`RecursiveGuard`, `SharedMutex`, `Condvar`, `lock_all`, `Promise<T>`/`Future<T>`, `async_launch`/`AsyncFuture<T>` (`get()` joins; `is_ready()` is the non-blocking `wait_for(0ms) == ready` poll, added by D-102(i) on the COORD's approval of R4g-3 C1, returns true once the task has ended; `Drop` joins an unjoined task; RULEBOOK 1.3 item 16, D-058), `sleep_for` |
| Time | `seconds`, `milliseconds`, `microseconds`, `nanoseconds`, `minutes`, `hours`, `duration_cast`, `system_clock`, `steady_clock`, `time_point`, `time_now` |
| System | `errno()`, `set_errno(i32)`, `random::{mt19937, random_device, uniform_int_distribution}` |
| `sys` (D-039) | `shim::sys`: types, consts and function-like macros of system headers that the `libc` crate lacks (`fs_disk_quota`, `Q_XGETQUOTA`, `QCMD`, `btodb`, `QIF_DQBLKSIZE_BITS`, `_PATH_MOUNTED`, `S_ISDIR`, `S_ISREG`, …), imported `use crate::shim::sys::*;` |
| Containers | `small::UnorderedMap`, `small::UnorderedSet` |
| Output iterators (RULEBOOK 1.3 item 2; `shim/iter.rs`, `unsafe`) | `trait OutputIt<T>` (`put`), `*mut T` impl, `BackInserter`, `back_inserter`, `copy_n`, `copy`, `transform`; glue in variant.rs (item 14): `tr_variant__Map::entry_at`, `entry_at_mut` |
| Libraries | `rapidjson::{Reader, Handler, Writer, PrettyWriter, ParseErrorCode, ParseFlags, MemoryStream, AutoUTFInputStream, GetParseError_En, OutputStream}`, `from_chars_f64`, `utf8_replace_invalid`, `wide::{UintWide, powm}`, optional `sigslot` |
| Tests | `gtest::{TEST!, TEST_F!, TEST_P!, INSTANTIATE_TEST_SUITE_P!, EXPECT_*!, ASSERT_*!, GTEST_SKIP!, ADD_FAILURE!, SCOPED_TRACE!, Fixture, WithParam, run_test, run_test_f, HasFatalFailure, current_test_info, TempDir, LIBTRANSMISSION_TEST_ASSETS_DIR, UTILS_TEST_ASSETS_DIR}` |

## 1.4 additions (D-064)

Shim requirements raised by the 1.4 items (the shim worker adds them):
- Item 3: `shim::SharedPtr::from_box(Box<T>)`, the from-box form (R4.8).
- Item 25: `shim::CondvarAny`; `Mutex::lock_raw`, `unlock_raw`, `try_lock_raw`; `shim::Promise` with the `packaged_task` form.
- Item 29: (a) `INSTANTIATE_TEST_SUITE_P` instances of a `DISABLED_` `TEST_P` carry `#[ignore]`, and `shim::gtest` honours it; (b) `shim::gtest` provides a thread-safe failure sink so `EXPECT_*` on a helper thread is reported by the test thread after join.
