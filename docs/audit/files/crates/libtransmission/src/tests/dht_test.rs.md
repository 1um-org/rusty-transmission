# crates/libtransmission/src/tests/dht_test.rs
lines: 1460 | unsafe: 11

## BUG?
- crates/libtransmission/src/tests/dht_test.rs:417 — `port as u16` silently truncates the i32 port passed by libdht; negative or out-of-range values wrap before `tr_port::from_host`.
- crates/libtransmission/src/tests/dht_test.rs:395,397,399 — `debug_assert!` followed by unconditional `addrport.unwrap()`; release builds panic where the C++ original (`assert` then `*addrport`) is UB.
- crates/libtransmission/src/tests/dht_test.rs:931 — `event_base_new()` return value is not null-checked; a null base propagates into the tests (matches C++ SetUp).
- crates/libtransmission/src/tests/dht_test.rs:1308 — `write_all` result is discarded with `let _ =`, so a failed write of dht.bootstrap goes unnoticed (matches unchecked `ofs <<` in C++).
- crates/libtransmission/src/tests/dht_test.rs:1066,1118,1167,1179,1332,1412 — `waitFor` / `waitFor__3` bool result is ignored; a timeout only surfaces as a later assertion mismatch (same as C++).
- crates/libtransmission/src/tests/dht_test.rs:1005,1058,1066 — `create(&mut mediator, ...)` returns a `dht` that may retain the `&mut` borrow while `mediator.mock_dht_` is read directly (1008-1011, 1066); aliasing hazard if `tr_dht::create` stores the pointer without tying the lifetime.

## UNSAFE
- crates/libtransmission/src/tests/dht_test.rs:248,260 — `to_compact__2(shim::back_inserter(&mut compact))` — removable-with-refactor (give `to_compact` a `&mut Vec<u8>` or a safe back-inserter; the Vec is local and only appended to).
- crates/libtransmission/src/tests/dht_test.rs:332,341,350,359 — raw out-pointer writes in `nodes()` — removable-with-refactor (have `tr_dht__API::nodes` return a counts struct instead of out-pointers).
- crates/libtransmission/src/tests/dht_test.rs:395 — `tr_socket_address::from_sockaddr(sa as *const libc::sockaddr)` on the raw sockaddr handed in by libdht — FFI-required (callback receives a raw sockaddr from the C library).
- crates/libtransmission/src/tests/dht_test.rs:415,437 — `copy_n` from raw `id` pointer handed in by libdht — FFI-required (20-byte node id/info-hash pointer from the C library).
- crates/libtransmission/src/tests/dht_test.rs:931,942 — `event_base_new()` / `event_base_free()` — FFI-required (libevent C calls).

## RUSTIFY
- crates/libtransmission/src/tests/dht_test.rs:326-365 — `nodes()` takes four out-params (`good`, `dubious`, `cached`, `incoming`) and writes through them; return values instead.
- crates/libtransmission/src/tests/dht_test.rs:316,379,391,409,427,447 — every mock method returns an int status that is always `0` (`return 0;` at 318,364,383,401,419,439,451); use `()` or `Result` where the trait permits.
- crates/libtransmission/src/tests/dht_test.rs:543,545,561,562,577,578 — `TR_BAD_SOCKET` integer sentinel for "no socket"; use `Option<tr_socket_t>`.
- crates/libtransmission/src/tests/dht_test.rs:968,1300 — `static ... LazyLock<tr_port>` stands in for a `constexpr` port; removable once `tr_port::from_host` is `const fn` (the file's own gap note).
- crates/libtransmission/src/tests/dht_test.rs:803-809 — `contains`-style `get().is_some()` then `unwrap()`; use `self.info_hashes_.get(&id).copied().unwrap_or_default()`.
- crates/libtransmission/src/tests/dht_test.rs:1305-1310 — manual `File::create` / `write_all` / `drop`; `std::fs::write(path, bytes)` is the idiomatic form.
- crates/libtransmission/src/tests/dht_test.rs:1334-1336 — index-and-clone of `pinged_[0]` after an `ASSERT_EQ` on length; `first()` / destructuring reads more directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/dht_test.rs:315-422 and 590-611 — each `MockDht` method is written twice, as an inherent method plus a trait forwarder; same pattern for `MockTimer` (621-697 / 708-730), `MockTimerMaker` (740-755 / 765-769) and `MockMediator` (789-863 / 889-916) — needless indirection.
- crates/libtransmission/src/tests/dht_test.rs:329-361 — four identical "if pointer non-null, write field" blocks in `nodes()`; one helper or the RUSTIFY change above removes them.
- crates/libtransmission/src/tests/dht_test.rs:1069-1077 and 1121-1129 — identical nodes-string loop duplicated across the two load-state tests (also 1063-1066 and 1115-1118 for the expected-count setup).
- crates/libtransmission/src/tests/dht_test.rs:1000-1005, 1018-1021, 1054-1058, 1105-1110, 1155-1159, 1202-1209, 1238-1247, 1269-1276, 1317-1321, 1349-1354, 1392-1410, 1437-1442 — the same "mediator, set config_dir_, create dht" setup repeated about a dozen times; a helper would remove it.
- crates/libtransmission/src/tests/dht_test.rs:1193,1229,1260 — `state_file` is bound and never used in `savesStateIfSwarmIsGood`, `doesNotSaveStateToAConfigDirAnotherSessionHolds` and `doesNotSaveStateIfSwarmIsBad`.
- crates/libtransmission/src/tests/dht_test.rs:541,560,576 — `id_timestamp_` field on `DhtTest__MockDht` is initialised and never read.
- crates/libtransmission/src/tests/dht_test.rs:271,501,516,548,704,761,879,970 — `#[repr(C)]` on test-only mock structs that never cross the C ABI; not needed.
- crates/libtransmission/src/tests/dht_test.rs:281-299, 566-581, 622-626, 742-745, 781-783 — `let mut this = Self { .. }; this` pattern; the binding is unnecessary.
- crates/libtransmission/src/tests/dht_test.rs:706,634,644,654,664,674,684,694 — `real_timer_` is `Option` but always `Some` after construction, forcing seven `.as_mut().unwrap()` calls; `Box<dyn Timer>` is enough.

## COMPLEXITY
- `DhtTest__MockDht::nodes`, line 326, 4 branches, nesting 2.
- `usesBootstrapFile` closure, line 1292, 2 branches, nesting 3 (1305-1312).
- No other function exceeds about 2 branches; the file is low complexity overall.

## REWRITE?
no — it is a near 1:1 gtest port with mock DHT, timer and mediator; the findings are local cleanups (out-params, duplicated setup, repeated forwarders) that do not need restructuring.
