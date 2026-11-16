# crates/libtransmission/src/watchdir.rs
lines: 349 | unsafe: 1

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/watchdir.rs:263 — removable-with-refactor (copy `first_kick_at` into a local before the `self.timeoutDuration()` call, then use `self.pending_.entry(...).or_insert_with(...)` as a plain `&mut` borrow) — the raw pointer from the map entry (254-257) exists only to avoid overlapping the live map borrow with `&self` and `&mut self` method calls at 279 and 293.

## RUSTIFY
- crates/libtransmission/src/watchdir.rs:36-49 — C++ `enum class Action : uint8_t` is modelled as `struct Watchdir__Action(pub u8)` with associated consts (40, 44); a `#[repr(u8)] enum` with two variants is the idiomatic form, and the `match` at 167 already works against it.
- crates/libtransmission/src/watchdir.rs:104-106 — C++ `static inline` member becomes process-wide `static Watchdir__generic_rescan_interval_: AtomicI64` (106), i.e. global mutable state; a value supplied by the caller (the daemon passes the default at daemon.rs:1920) would avoid it.
- crates/libtransmission/src/watchdir.rs:72-86 — static functions are expressed as inherent methods on `dyn Watchdir` (72, 81) and reached only as `<dyn Watchdir>::...`; a free function or associated fn on a concrete type is more idiomatic.
- crates/libtransmission/src/watchdir.rs:162-186 — `actionToString` is a `match` used as a statement with `return` in each arm, a `_ => {}` fallback, and a trailing `return b"???"`; one `match` expression yielding the string replaces it.
- crates/libtransmission/src/watchdir.rs:194-200,325 — error out-param pattern (`tr_error::new()`, `Some(&mut error)`, `operator_bool()`) instead of a `Result` return.
- crates/libtransmission/src/watchdir.rs:164,190,235,49,52 — C++-style naming: camelCase free functions (`actionToString`, `isRegularFile`, `processFile`) and double-underscore type names (`Watchdir__Action`, `Watchdir__Callback`).

## DRY / YAGNI / KISS
- crates/libtransmission/src/watchdir.rs:254 — `added` from the entry match is bound and never read (unused variable).
- crates/libtransmission/src/watchdir.rs:39-45 — two separate `impl Watchdir__Action` blocks for the two consts; one block suffices.
- crates/libtransmission/src/watchdir.rs:220 — `info.is_some() && info.as_ref().unwrap().isFile()` reduces to `info.as_ref().is_some_and(|i| i.isFile())`.
- crates/libtransmission/src/watchdir.rs:208-215,333-340 — the `error` / `error_code` format-argument triple is written out twice; one helper would serve both warnings.
- crates/libtransmission/src/watchdir.rs:81-86 — TEST-ONLY: `set_generic_rescan_interval` has no production caller; only `crates/libtransmission/src/tests/watchdir_test.rs:123` calls it.

## COMPLEXITY
- crates/libtransmission/src/watchdir.rs:235 — `processFile`: ~9 branch points (238 with `||`, 251, 254 match arms, 271, 279, 300), nesting depth 3 (251 > 279).

## REWRITE?
no — a small, line-mapped port of a correct C++ file; the enum, error-return and entry-API changes are local.
