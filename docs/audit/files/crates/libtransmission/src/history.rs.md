# crates/libtransmission/src/history.rs
lines: 126 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/history.rs:81-94 — `count` walks the ring with a manual `let mut i` / `while i < Seconds` loop inside a bare block; `self.timestamps_.iter().zip(&self.count_).filter(|(t, _)| **t >= oldest).fold(...)` expresses it directly.
- crates/libtransmission/src/history.rs:97 — explicit `return sum;` on the tail expression (C++-ism).

## DRY / YAGNI / KISS
- crates/libtransmission/src/history.rs:45,72 — the `add` and `count` methods sit in two separate `impl` blocks with identical bounds; one block suffices.

## COMPLEXITY
- none

## REWRITE?
no — a 126-line ring buffer that matches the C++ line for line; only the `count` loop needs an iterator form.
