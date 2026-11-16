# crates/libtransmission/tests/log_queue.rs
lines: 61 | unsafe: 2

## BUG?
- none

## UNSAFE
- crates/libtransmission/tests/log_queue.rs:28,56 — removable-with-refactor (have `tr_logGetQueue` return an owned `Vec` of messages instead of a raw linked list freed by `tr_logFreeQueue`) — raw-pointer deref of list nodes returned by the log module.

## RUSTIFY
- crates/libtransmission/tests/log_queue.rs:23-40 — manual raw linked-list walk with a counter and a manual `tr_logFreeQueue`; an owned collection makes this a plain iterator with automatic drop.

## DRY / YAGNI / KISS
- crates/libtransmission/tests/log_queue.rs:53-58 — the single-message case repeats the get, check and free sequence already done at 23-43; a small helper would cover both.

## COMPLEXITY
- none

## REWRITE?
no — a 61-line test; only the log queue API it exercises is worth changing.
