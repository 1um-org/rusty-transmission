# crates/libtransmission/src/shim/time.rs
lines: 289 | unsafe: 2

## BUG?
- crates/libtransmission/src/shim/time.rs:131 — `to_time_t` uses `div_euclid`, which floors for negative nanosecond counts, while libstdc++ `system_clock::to_time_t` truncates toward zero, so pre-1970 time points differ by one second from C++.
- crates/libtransmission/src/shim/time.rs:92 — `duration_cast` narrows the i128 result with `as i64`, silently wrapping when the target count does not fit (e.g. a large hours count cast to nanoseconds).
- crates/libtransmission/src/shim/time.rs:65 — the `widen!` `From` impl multiplies `d.0 * ratio` in unchecked i64; hours to nanoseconds overflows past about 2.56e6 hours (debug panic, release wrap).
- crates/libtransmission/src/shim/time.rs:40-43 — `+`, `-`, `*` and `/` on the i64 counts are unchecked, and `Neg` at line 42 overflows for `i64::MIN`; release builds wrap silently.
- crates/libtransmission/src/shim/time.rs:111 — the `clock_gettime` return value is ignored, so on failure `ts` stays zero and `now()` silently returns the epoch.
- crates/libtransmission/src/shim/time.rs:112 — `ts.tv_sec as i64 * 1_000_000_000` is unchecked and overflows for `tv_sec` beyond about 9.2e9 (year 2262).
- crates/libtransmission/src/shim/time.rs:170-172,185,194,202,207,212 — `time_point` construction and arithmetic truncate the i128 duration to i64 (`as i64`) before the unchecked `+`, `-`, `+=` and `-=` on `ns`, so overflow wraps silently.

## UNSAFE
- crates/libtransmission/src/shim/time.rs:111 — FFI-required — `libc::clock_gettime` with an out-pointer for CLOCK_REALTIME/CLOCK_MONOTONIC.
- crates/libtransmission/src/shim/time.rs:219 — removable-with-refactor (`std::time::SystemTime::now().duration_since(UNIX_EPOCH)`) — `libc::time(NULL)`; the two differ only for pre-1970 values.

## RUSTIFY
- crates/libtransmission/src/shim/time.rs:20 — the clamp by `as` cast (`n.min(u64::MAX as i128) as u64`) is idiomatic as `u64::try_from(n).unwrap_or(u64::MAX)`.
- crates/libtransmission/src/shim/time.rs:96-124 — `Clock` trait and `clock_nanos` write through a `timespec` out-pointer and return raw nanosecond `i64`s; `std::time::SystemTime` and `std::time::Instant` are the idiomatic clocks (Instant's base differs from CLOCK_MONOTONIC, so check callers that use absolute steady values).
- crates/libtransmission/src/shim/time.rs:126-141 — associated functions on unit structs mirror C++ static members; free functions or `SystemTime` methods are idiomatic.
- crates/libtransmission/src/shim/time.rs:217-220 — `time(NULL)` as a C call; `SystemTime::now()` is the idiomatic form (see the unsafe item at 219).

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/time.rs:30,37-38 — `count()` and `count_i64()` return the same field, and `from_count` duplicates the tuple constructor; one accessor and one constructor would do.
- crates/libtransmission/src/shim/time.rs:181-214 — five operator impls each repeat `d.as_nanos_i128() as i64` with the same truncation; one private helper removes the repetition and centralises the overflow decision.
- crates/libtransmission/src/shim/time.rs:32-33 — `max()` and `min()` const constructors on every duration type have no caller that I could find in crates/.
- TEST-ONLY: crates/libtransmission/src/shim/time.rs:133-135 — `system_clock::from_time_t` has no production caller; only the test at 276 uses it.
- TEST-ONLY: crates/libtransmission/src/shim/time.rs:58 — the `hours` duration type has no production caller; its uses are the widen conversions (83) and the test at 231.

## COMPLEXITY
- none

## REWRITE?
no — the integer-period duration newtypes and cross-type conversions are needed by call sites such as session.rs and port_forwarding.rs; the fixes are local (checked arithmetic, `to_time_t` truncation, clock error handling).
