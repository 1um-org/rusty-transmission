# crates/libtransmission/src/tests/ip_cache_test.rs
lines: 630 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/ip_cache_test.rs:42 — safe fn `ip_cache_mut` turns `&SharedPtr` into `&mut tr_ip_cache`, so safe callers (e.g. :184, :308, :359, :600) can alias mutable references (soundness hole).
- crates/libtransmission/src/tests/ip_cache_test.rs:289 — `tr_ip_cache::create(&mut mediator)` stores a borrow of a stack-local mediator in `this.ip_cache_`, which lives until TearDown (:184) after the closure ends; the Rust type erases that borrow, so the cache can hold a dangling mediator pointer (same pattern at :347, :405, :459, :570).
- crates/libtransmission/src/tests/ip_cache_test.rs:420 — the `GTEST_SKIP!` path is assumed to return from the closure; if it does not, `addr.as_ref().unwrap()` at :424 panics (same at :474 / :478 for IPv6).

## UNSAFE
- crates/libtransmission/src/tests/ip_cache_test.rs:44 — removable-with-refactor (hold the cache as an owned or `&mut` value in the fixture instead of dereferencing a SharedPtr) — the raw deref exists only to mutate through a shared handle; the comment confirms it mirrors upstream operator->.

## RUSTIFY
- crates/libtransmission/src/tests/ip_cache_test.rs:293,296,305 — manual index counters in nested `while` loops (`i`, `j_`, with a Cell workaround); use `for i in 0..NUM_TR_AF_INET_TYPES.0 as usize` and `for j in 0..AddrTests[i].len()`.
- crates/libtransmission/src/tests/ip_cache_test.rs:351,370 — manual `while i < AddrStr.len()` with `i.wrapping_add(1)`; use `for (s, expected) in AddrStr.iter().zip(AddrTests)`.
- crates/libtransmission/src/tests/ip_cache_test.rs:578,586,593 — three nested `while` loops over `Rc<Cell>` state; use `for` ranges (`0..NUM_TR_AF_INET_TYPES.0`, `100..=599`, `AddrStr.iter().enumerate()`).
- crates/libtransmission/src/tests/ip_cache_test.rs:286,287,567,568 — `Rc<Cell<...>>` shared mutable state exists only to get around the borrow held by `tr_ip_cache::create`; let the mediator own the counters and read them through the mediator accessor.
- crates/libtransmission/src/tests/ip_cache_test.rs:42 — raw SharedPtr deref helper; an owned or `&mut` cache handle removes the need for it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/ip_cache_test.rs:59,78,154 — each mock defines an inherent method and a trait impl that only forwards to it; keep only the trait impl.
- crates/libtransmission/src/tests/ip_cache_test.rs:269,381,435,545 — four near-identical `LocalMockMediator` definitions repeat the same `timer_maker` forwarder; one generic mediator parameterised by bind address would do.
- crates/libtransmission/src/tests/ip_cache_test.rs:381,435 — `globalSourceIPv4` and `globalSourceIPv6` mediators are identical except for the returned literal `"0.0.0.0"` vs `"::"`.
- crates/libtransmission/src/tests/ip_cache_test.rs:276,395,449 — `settings_bind_addr` trait method only forwards to the inherent method of the same name (needless indirection).
- crates/libtransmission/src/tests/ip_cache_test.rs:245,250,335,340,502,507 — the same `TR_AF_INET` / `NUM_TR_AF_INET_TYPES` static asserts are repeated in three tests; move them to one place.
- crates/libtransmission/src/tests/ip_cache_test.rs:329,489 — `AddrStr` tables are redeclared per test with overlapping IP literals; hoist shared data.

## COMPLEXITY
- crates/libtransmission/src/tests/ip_cache_test.rs:215 — `bindAddr` closure: 2 nested loops plus EXPECT, about 4 branch points, depth 3.
- crates/libtransmission/src/tests/ip_cache_test.rs:325 — `setGlobalAddr`: one loop, ASSERT, if-let and EXPECT, about 3 branch points, depth 2.
- crates/libtransmission/src/tests/ip_cache_test.rs:484 — `onResponseIPQuery`: three nested `while` loops plus `if` and `&&` in the EXPECT, about 6 branch points, depth 4.
- crates/libtransmission/src/tests/ip_cache_test.rs:376 — `globalSourceIPv4`: one `if`, depth 1.
- crates/libtransmission/src/tests/ip_cache_test.rs:430 — `globalSourceIPv6`: one `if`, depth 1.

## REWRITE?
no — this is a faithful gtest port; the loop, Rc/Cell and duplicated-mediator issues are local cleanups and do not need a redesign.
