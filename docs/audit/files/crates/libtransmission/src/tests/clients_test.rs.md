# crates/libtransmission/src/tests/clients_test.rs
lines: 275 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/clients_test.rs:235-236 — the comment says C++ "prints the raw id" for the no-match case, but upstream `clients.cc:668-697` prints the first 8 bytes (printable bytes as-is, others as `%XX`); the expected `QWEvn_P]` matches that behavior, so the comment is what is wrong.
- crates/libtransmission/src/tests/clients_test.rs:170-199 — `clientForIdFuzzRegressions` has no assertions, so it only catches panics or UB and would pass on wrong output.
- crates/libtransmission/src/tests/clients_test.rs:205-218 — `clientForIdFuzz` likewise asserts nothing about the 10000 generated names beyond not crashing.
- crates/libtransmission/src/tests/clients_test.rs:265 — the `if id == b"S58B-----abcdefghijk"` special case encodes the one-byte loss from upstream's `buf[-1] = '\0'` (decodeShad0wClient) into the expectation; the test must change in step with any fix to that quirk.

## UNSAFE
- crates/libtransmission/src/tests/clients_test.rs:161 — removable-trivially (replace `shim::cstr_to_sv(buf.as_ptr() as *const c_char)` with `std::ffi::CStr::from_bytes_until_nul(&buf).unwrap().to_bytes()`) — `buf` is a zeroed `[u8; 128]` that `tr_clientForId` NUL-terminates, so the safe std call is sufficient.

## RUSTIFY
- crates/libtransmission/src/tests/clients_test.rs:207-217 — `let mut i: usize = 0; while i < 10000 { ... i = i.wrapping_add(1); }` should be `for _ in 0..10000`.
- crates/libtransmission/src/tests/clients_test.rs:149 — `for test in Tests.iter()` can be `for test in Tests` (the array is a const by value).
- crates/libtransmission/src/tests/clients_test.rs:155-158,192-195,211-214,226-229,261-268 — the raw `*mut c_char` plus length out-parameter to `tr_clientForId` is a C-style buffer contract; it is required for the phase6 test at 240-275 (the comment at 240-241 says a slice would panic), so keep it there but wrap it in a helper for the other sites.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/clients_test.rs:155-158,192-195,211-214,226-232 — the `[0u8; 128]` / `tr_clientForId` / NUL-to-slice sequence is repeated four times, and the `name` closure at 226-232 already implements it; extract one helper and reuse it.
- crates/libtransmission/src/tests/clients_test.rs:41 — `#[repr(C)]` on the test-local `LocalTest` struct serves no FFI purpose; drop it.

## COMPLEXITY
- none

## REWRITE?
no — table-driven gtest port; the needed changes are the two assertion-free fuzz tests, the comment at 235, and the buffer helper.
