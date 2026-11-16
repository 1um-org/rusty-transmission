# crates/libtransmission/src/tests/shim_demo.rs
lines: 110 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/shim_demo.rs:17 — global `static SUITE_SETUPS: AtomicUsize` counter is a process-wide global used to count SetUpTestSuite calls; it exists only to exercise the shim contract.

## DRY / YAGNI / KISS
- TEST-ONLY: crates/libtransmission/src/tests/shim_demo.rs:19-36 — `DemoFixture` (and its `pub` visibility) is used only by the tests in this file.
- TEST-ONLY: crates/libtransmission/src/tests/shim_demo.rs:50-67 — `ParamFixture` is used only by the TEST_P tests and INSTANTIATE_TEST_SUITE_P in this file.
- crates/libtransmission/src/tests/shim_demo.rs:85-92 — `ShimDemo_soft_failure_detected_and_run_continues` is a hand-written `#[test] fn` with a mixed-case name, while every other test uses the TEST!/TEST_F! macros; it is intentional (should_panic), but the naming and form differ from the rest of the file.

## COMPLEXITY
- none

## REWRITE?
no — a small contract demo file; keep as is.
