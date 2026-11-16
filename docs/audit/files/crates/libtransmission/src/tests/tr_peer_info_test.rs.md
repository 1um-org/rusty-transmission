# crates/libtransmission/src/tests/tr_peer_info_test.rs
lines: 263 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/tr_peer_info_test.rs:120,130 — `set_connected(0, connected, false)` passes a third argument that the upstream calls at 119/129 (`set_connected(time_t{}, connected)`) do not have; the meaning of `false` must be confirmed or the test exercises a different path than upstream.
- crates/libtransmission/src/tests/tr_peer_info_test.rs:133 — `info_this.merge(&mut info_that)` takes `info_that` mutably, while upstream line 132 passes it by const reference, so the Rust test can mutate state the C++ test cannot.
- crates/libtransmission/src/tests/tr_peer_info_test.rs:240,255 — the closure stored in `tr_peer_info` reads `client_sockaddr` through a raw `*const` to a stack local; it is sound only because `info` is dropped before `client_sockaddr` in the same iteration, an invariant the borrow checker does not enforce.

## UNSAFE
- crates/libtransmission/src/tests/tr_peer_info_test.rs:255 — removable-with-refactor (clone the `Option<tr_socket_address>` into the `move` closure and drop the raw pointer) — the block dereferences a raw pointer to a local only to satisfy the `'static` boxed callback.

## RUSTIFY
- crates/libtransmission/src/tests/tr_peer_info_test.rs:233-237,249,252 — `is_none() || is_none()` then `continue` followed by repeated `unwrap()` is a let-else; `let (Some(client), Some(peer)) = ... else { continue };` removes the unwraps.
- crates/libtransmission/src/tests/tr_peer_info_test.rs:114-118,124-128 — `if x.is_some() { x.unwrap() }` is an `if let Some(v) = x` in idiomatic Rust.
- crates/libtransmission/src/tests/tr_peer_info_test.rs:226,228 — `let mut` on `client_sockaddr` and `peer_sockaddr`, neither of which is mutated afterwards.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/tr_peer_info_test.rs:105-110 — the two `tr_peer_info::new__2(...)` constructors are identical apart from the name; one helper builds both.
- crates/libtransmission/src/tests/tr_peer_info_test.rs:112-130 — the connectable/connected setup is duplicated for `this` and `that`; a helper taking one peer and its tuple would remove the copy.

## COMPLEXITY
- none

## REWRITE?
no — a direct port of two small table-driven tests; the fixes are the let-else cleanup, the constructor helper and confirming the `set_connected` and `merge` signatures match upstream.
