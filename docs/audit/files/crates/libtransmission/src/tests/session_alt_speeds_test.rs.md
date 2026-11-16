# crates/libtransmission/src/tests/session_alt_speeds_test.rs
lines: 319 | unsafe: 2

## BUG?
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:213,217,228 — `alt_speeds` is built from `&mut mediator` at :213 and `mediator.changelog_` is read while `alt_speeds` is still used; a lifetime/aliasing conflict unless `tr_session_alt_speeds` stores a raw pointer (verify).
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:248,266,304 — `mediator.current_time_` is written while `alt_speeds` (created at :248) is still used by `check_scheduler()`; same aliasing question as above.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:167 — `libc::mktime` returns -1 on failure and the result is not checked; upstream line 165 `return mktime(&tmdate);` is the same, so no divergence.

## UNSAFE
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:146 — removable-with-refactor (explicit `libc::tm { .. }` struct literal listing every field, including platform-specific ones, instead of `std::mem::zeroed()`) — the zeroed struct is plain-old-data with no invariant beyond the fields set at :148-164.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:167 — FFI-required — calls libc `mktime` with a pointer to a live local `tm`.

## RUSTIFY
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:148-164 — nine field-by-field `tmdate.tm_* = ..` assignments; a single struct literal (the same refactor as the unsafe item at :146) removes the mutable-binding pattern.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:288,308 — `n_changes.wrapping_add(1)` on a `usize` length; plain `n_changes + 1` expresses the same thing without implying overflow handling.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:288 — `++n_changes` at upstream line 287 is rewritten as `n_changes = n_changes.wrapping_add(1)`; `n_changes += 1` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:125-132 — trait `is_active_changed`/`time` forwarders duplicate the inherent methods at :43-59; implement the trait methods once and drop the inherent pair.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:68-76,115-124 — `Change::new` and `Default` both set the same field defaults; `MockMediator::new` and its `Default` can be a `derive(Default)` (`i64` and `Vec` are both Default).
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:98,109,172 — `#[repr(C)]` on Rust-only test types is not needed; no FFI layout is involved.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:263-270,273-286,291-298,301-314 — `canSchedule` repeats the advance-time / set `current_time_` / `check_scheduler()` / assert sequence four times; a helper would cover all four.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:264,274,292,302 — `duration_cast::<seconds>(minutes(N)).count()` repeated four times; a named constant or helper removes it.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:100,111 — `pub` / `pub(crate)` visibility on test-only helper types is unnecessary.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:34 — TEST-ONLY: `SessionAltSpeedsTest__ChangeReason` type alias, used only by this test file.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:100-107 — TEST-ONLY: `SessionAltSpeedsTest__MockMediator__Change` struct, used only by this test file.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:111-132 — TEST-ONLY: `SessionAltSpeedsTest__MockMediator` and its trait impl, used only by this test file.
- crates/libtransmission/src/tests/session_alt_speeds_test.rs:142-170 — TEST-ONLY: `midnightSundayMorning` helper, used only by `canSchedule`.

## COMPLEXITY
- none

## REWRITE?
no — mechanical test port; the only real question is the mediator borrow pattern at :213-248, which needs verification rather than a rewrite.
