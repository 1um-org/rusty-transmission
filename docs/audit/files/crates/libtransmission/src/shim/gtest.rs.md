# crates/libtransmission/src/shim/gtest.rs
lines: 1096 | unsafe: 2

## BUG?
- crates/libtransmission/src/shim/gtest.rs:623 — `finish` drains the global `HELPER_FAILURES` (filled from any thread, L123-126) into whichever test ends next, so with parallel tests a helper failure can be charged to an unrelated test while its own test passes.
- crates/libtransmission/src/shim/gtest.rs:162 — `ScopedTrace::drop` pops the last trace on the stack rather than the entry this guard pushed (L150), so out-of-LIFO drops remove another guard's trace.
- crates/libtransmission/src/shim/gtest.rs:683 — a panic in `SetUpTestSuite` poisons the per-type `Once`, so later tests of that fixture panic with the poison error instead of the original message.
- crates/libtransmission/src/shim/gtest.rs:605 — `CString::new(...).unwrap_or_default()` silently turns a name containing NUL into an empty string, losing the name in failure reports.

## UNSAFE
- crates/libtransmission/src/shim/gtest.rs:413 — removable-with-refactor (make `EXPECT_STREQ`/`__streq` take `Option<&CStr>` instead of raw C pointers via `CharPtr`) — the only raw-pointer dereference is `CStr::from_ptr` in the `charptr!` impls.
- crates/libtransmission/src/shim/gtest.rs:967 — removable-with-refactor (use `TestInfo::name()` returning `&CStr` from L34-39, then `to_bytes()` with no unsafe) — test-only block in `current_info_and_tempdir`.

## RUSTIFY
- crates/libtransmission/src/shim/gtest.rs:34,37 — `test_suite_name()` and `name()` return `*const c_char` from a safe method; return `&CStr` since `suite`/`name` are already owned `CString`s.
- crates/libtransmission/src/shim/gtest.rs:404 — `CharPtr` trait and `charptr!` macro exist only to accept raw C pointers (L419); idiomatic `Option<&CStr>` removes the trait and the unsafe at L413.
- crates/libtransmission/src/shim/gtest.rs:63 — global statics `HELPER_FAILURES`, `ACTIVE_TESTS` (L65) and the `OnceLock<Mutex<HashMap<TypeId, Arc<Once>>>>` registry (L664) are hand-rolled cross-thread state; `LazyLock`/a single locked struct would make the layout explicit.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/gtest.rs:452 — `biased64` (L452-459) and `biased32` (L460-467) are the same ULP-ordering algorithm at two widths, and `double_almost_eq`/`float_almost_eq` (L470-483) repeat the same body; one generic or macro form covers all four.
- crates/libtransmission/src/shim/gtest.rs:486 — `EXPECT_DOUBLE_EQ`/`ASSERT_DOUBLE_EQ` (L486-507), `EXPECT_FLOAT_EQ` (L509-518) and `EXPECT_NEAR`/`ASSERT_NEAR` (L520-541) each repeat the same `if !cond { __report(...) }` body; the ASSERT_ forms differ only in the fatal flag and `return;`.
- crates/libtransmission/src/shim/gtest.rs:730 — `TEST` (L730-740) and `TEST_F` (L743-753) macro bodies are near-identical apart from the runner call.
- crates/libtransmission/src/shim/gtest.rs:72 — TEST-ONLY: `current_test_info` (and its type `TestInfo`, L27) has no production caller; its only caller is crates/libtransmission/src/tests/test_fixtures.rs:395.
- crates/libtransmission/src/shim/gtest.rs:79 — TEST-ONLY: `TempDir` has no caller outside this file's own test at L971.
- crates/libtransmission/src/shim/gtest.rs:93 — `HasFailure` has no caller anywhere in crates (only the re-export at crates/libtransmission/src/lib.rs:36); reported as unused, not removed.
- crates/libtransmission/src/shim/gtest.rs:142 — TEST-ONLY: `ScopedTrace`, `Fixture` (L576) and `WithParam` (L583) are used only through test macros and test fixtures (e.g. crates/libtransmission/src/tests/move_test.rs:109).

## COMPLEXITY
- crates/libtransmission/src/shim/gtest.rs:674 — `run_fixture`: about 8 branches, nesting depth 4 (nested `match` on `catch` results, `setup_ok`, `HasFatalFailure`).
- crates/libtransmission/src/shim/gtest.rs:98 — `__report`: about 6 branches in a closure, nesting depth 4 (`match`, `if`, `for`, guard on `ACTIVE_TESTS`/thread name).
- crates/libtransmission/src/shim/gtest.rs:621 — `finish`: about 7 branches (`match panics.len()` with 4 arms, `if`, `for`, `if` on failures).

## REWRITE?
no — the file is a deliberate googletest replacement; the findings above are local fixes (CStr accessors, one generic ULP helper, a per-test drain for helper failures).
