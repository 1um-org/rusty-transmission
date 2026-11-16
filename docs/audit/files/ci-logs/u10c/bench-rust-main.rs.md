# ci-logs/u10c/bench-rust-main.rs
lines: 30 | unsafe: 0

## BUG?
- ci-logs/u10c/bench-rust-main.rs:10-17,18-26 — each timed loop includes `DH::new` key setup inside the `Instant` interval, so the printed per-op times on line 29 overstate `publicKey` and `setPeerPublicKey` cost.

## UNSAFE
- none

## RUSTIFY
- ci-logs/u10c/bench-rust-main.rs:7,8,23,27,28 — camelCase C++-style method names `publicKey` and `setPeerPublicKey` (declared at crates/libtransmission/src/peer_mse.rs:426,449) instead of snake_case.

## DRY / YAGNI / KISS
- ci-logs/u10c/bench-rust-main.rs:11-16,19-25 — the two loops repeat the same key-construction pattern (`[fill; 20]`, `k[0]=i as u8`, `DH::new(&k)`) with only constants differing.
- ci-logs/u10c/bench-rust-main.rs:10,17,18,26 — duplicated `Instant` timing scaffolding across the two loops.

## COMPLEXITY
- none

## REWRITE?
no — a 30-line benchmark; only the timing scope needs fixing, not a rewrite.
