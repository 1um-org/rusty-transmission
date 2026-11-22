# Handover: worker 109-D106 (COORD 109, track A, cell A106), BUG-106 design note

## State

- Branch A106-D106 (base f4d49008), worktree target/wt/A106-D106.
- No build dir.
- Done: docs/audit/batches/A106/BUG-106-design.md and crates/libtransmission/src/tests/bug106_model.rs.
  - Both are written, not run.
  - The model is not yet in src/tests/mod.rs; the test commit appends `pub mod bug106_model;`.

## Result

- The class: D (the daemon main thread) writes session bytes in `tr_torrent::init` under the lock (W1-W4). Any S
  (session thread) `&tr_session` that is unlocked at that time is UB under SB and TB.
  - S forms such borrows everywhere: 9 named rows plus the R10 class.
  - 5 of them are byte-level races on `torrents_` (B1-B5).
- Recommended fix: F1, which runs an off-thread `tr_torrentNew` on S through the safe `SessionLoops::run`. The caller
  waits; if it already holds the lock, the call stays inline.
  - Production unsafe: +1.
  - F2 (lock before the borrow, 0 unsafe) for R1 (tr_utp.rs:297) and for BUG-103's own forms (R4/R5).

## Next

1. A fixer follows the commit plan in sec. 6 of the design note.
2. Miri runs in a heavy slot, SB and TB, with the base cases `--ignored`.

## Gotchas

- `session_lock(&self)` waits for the lock while its `&self` is protected. Lock-first must use the raw
  `tr_session::unique_lock(ptr)`.
- bug103_regress.rs is Track B. Under F1 it must still pass unchanged (sec. 5 of the design note).
- Sec. 7 of the design note lists the findings outside BUG-106.
