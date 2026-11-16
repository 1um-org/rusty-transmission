# crates/libtransmission/src/tests/phase6_regress.rs
lines: 105 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/phase6_regress.rs:85 — JSON validity is judged by the port's own `serde.parse`, which is the code under test, so the check is circular; only the exact-text assertion at :87 is independent.
- crates/libtransmission/src/tests/phase6_regress.rs:32-39 — the spawned thread is never joined, so when `recv_timeout` expires the hung `update_minutes` thread is leaked for the rest of the test process.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/phase6_regress.rs:53-57 — the RPC response comes back through a callback that pushes into an `Rc<RefCell<Vec>>`; if the API allows a returned response, the shared cell is unnecessary.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/phase6_regress.rs:50-51, 79-80, 83-84 — the `tr_variant_serde::json()` and `inplace()` setup is repeated three times; one helper would do.
- crates/libtransmission/src/tests/phase6_regress.rs:46 — `type P6RpcRegress = SessionTest;` is an alias used once (:49) and adds nothing.
- TEST-ONLY: crates/libtransmission/src/tests/phase6_regress.rs:16 P6Mediator — test-only mediator with no production caller; not removed now.

## COMPLEXITY
- none

## REWRITE?
no — three small regression tests; the repeated serde setup and the alias are local tidy-ups.
