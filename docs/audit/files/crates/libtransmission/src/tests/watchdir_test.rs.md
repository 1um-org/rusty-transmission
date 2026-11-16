# crates/libtransmission/src/tests/watchdir_test.rs
lines: 527 | unsafe: 9

## BUG?
- crates/libtransmission/src/tests/watchdir_test.rs:161,486 — `base_watchdir_of` (line 248-251) always returns `Some`, so the `if let Some` guard at 161 and the `ASSERT_TRUE` at 486 can never fail; upstream `dynamic_cast` returns nullptr for non-BaseWatchdir types, so that check is lost.
- crates/libtransmission/src/tests/watchdir_test.rs:133 — `ev_base_ = None` frees the event_base while `timer_maker_` (line 121, built from that base pointer) stays alive until fixture drop, leaving a dangling pointer that is harmless only if EvTimerMaker never touches the base on drop.
- crates/libtransmission/src/tests/watchdir_test.rs:119 — the NULL return of `event_base_new()` is wrapped in EvBaseOwner without a check, and the null base then reaches `event_base_loopexit` (line 220); upstream also does not check, so this is a carried-over unchecked error.

## UNSAFE
- crates/libtransmission/src/tests/watchdir_test.rs:119,220,223,244 — FFI-required — libevent calls (`event_base_new`, `event_base_loopexit`, `event_base_dispatch`, `event_base_free`) on a fixture-owned base; line 220 also casts `libc::timeval` to `tr_libevent_sys::timeval`, which can be dropped by declaring `tv` with the bindgen type.
- crates/libtransmission/src/tests/watchdir_test.rs:250 — removable-with-refactor (add a retry-duration setter to the Watchdir trait so the test never reaches BaseWatchdir through a pointer cast) — the cast assumes every impl is `#[repr(C)]` with a `Box<BaseWatchdir>` first field.
- crates/libtransmission/src/tests/watchdir_test.rs:320,354,389,472 — removable-with-refactor (capture `Rc<Cell<bool>>` / `Rc<RefCell<...>>` clones instead of raw pointers to fixture locals) — the raw pointers only get around the borrow checker for closures stored inside the watchdir; no FFI is involved.

## RUSTIFY
- crates/libtransmission/src/tests/watchdir_test.rs:85-95 — `WatchMode` is a `#[repr(transparent)] struct WatchMode(pub u8)` with associated consts; a `#[repr(u8)] enum WatchMode { Native, Generic }` is the idiomatic integer-as-enum and rejects invalid values.
- crates/libtransmission/src/tests/watchdir_test.rs:201-216 — `processEvents` splits a duration into seconds and microseconds by hand through casts and mutation; `std::time::Duration` accessors express the same split without the casts.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/watchdir_test.rs:103,104,231 — `ev_base_` is an `Arc<EvBaseOwner>` that is never cloned; a single owner (`Option<Box<EvBaseOwner>>`) is enough, and the Arc is a shared_ptr port artifact.
- crates/libtransmission/src/tests/watchdir_test.rs:150,158 — `let watchdir = ...` followed by `let mut watchdir = watchdir;` rebinds the same value; a single `let mut` suffices.
- crates/libtransmission/src/tests/watchdir_test.rs:323-326,357-360,392-397,475-486 — the create-watchdir / assert-some / processEvents sequence repeats in four tests; a helper would dedupe it.
- crates/libtransmission/src/tests/watchdir_test.rs:412-416,433-437 — the `if !names.is_empty() { EXPECT_EQ!(... names.first()) }` guard is duplicated.
- crates/libtransmission/src/tests/watchdir_test.rs:248 — TEST-ONLY: `base_watchdir_of` is a free helper used only by the tests at lines 161 and 484.
- crates/libtransmission/src/tests/watchdir_test.rs:235 — TEST-ONLY: `EvBaseOwner` is used only by this fixture.

## COMPLEXITY
- none

## REWRITE?
no — The test translation is faithful; the fixes are the cast-based base-watchdir access, the raw-pointer captures and the redundant wrappers, all local.
