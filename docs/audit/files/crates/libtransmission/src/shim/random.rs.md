# crates/libtransmission/src/shim/random.rs
lines: 209 | unsafe: 0

## BUG?
- crates/libtransmission/src/shim/random.rs:13-16 — `File::open("/dev/urandom").unwrap()` and `read_exact(...).unwrap()` panic on failure instead of surfacing an error; C++ `std::random_device` throws `std::runtime_error`.
- crates/libtransmission/src/shim/random.rs:13 — `/dev/urandom` is opened on every `operator_call`; libstdc++'s `random_device` holds its handle for the object's lifetime (divergence in resource use, not in output).

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/random.rs:10,40 — `operator_call` mimics C++ `operator()`; a `next_u32(&mut self)` method or a trait implementation is the idiomatic form.
- crates/libtransmission/src/shim/random.rs:4,22,66 — C++ type and function names (`std_random_device`, `std_mt19937`, `std_uniform_int_distribution_ull`) are kept in snake_case instead of Rust type naming.
- crates/libtransmission/src/shim/random.rs:31-37 — manual `let mut i` / `while i < 624` loop for the seeding recurrence; `for i in 1..624` reads more simply.
- crates/libtransmission/src/shim/random.rs:42-51 — manual `let mut k` / `while k < 624` twist loop; `for k in 0..624` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/random.rs:66-70 — `std_uniform_int_distribution_ull` is the full-range case of `uniform_int_below` (urange == MAX) with a two-draw closure; it could be expressed as that call instead of a separate code path.
- No TEST-ONLY items: `std_random_device`, `std_mt19937`, `std_uniform_int_distribution_ull` and `shuffle` are called from `crates/libtransmission/src/crypto_utils.rs`, `bandwidth.rs` and `peer_mgr.rs`, and `uniform_int_below` from `crypto_utils.rs`.

## COMPLEXITY
- none

## REWRITE?
no — the mt19937 and Lemire code matches the C++ intent; the issues are error handling and naming/loop style.
