# RF4c-1 applied: handshake.rs (R4c-1)

Source: `docs/phase2/w4-reviews/R4c-1.md` (REJECT 1/6/4), rulings D-084 (C1, C3, C5, C6), D-075(a)/(e), D-079. Files edited: `crates/libtransmission/src/handshake.rs`, `DEVIATIONS.md` (appended lines only).

| # | finding | result |
|---|---|---|
| 1 | `&mut self`/`&mut tr_peerIo` live across `on_done` | applied (D-084 C1). `done`, `fire_done`, `fire_timer` and all 11 `read_*` are `unsafe fn(this: *mut Self, [peer_io: *mut tr_peerIo])` using `(*this).field` place expressions; `can_read` passes `handshake`/`peer_io` raw, `on_error` calls `Self::done(handshake, false)`; the timer closure calls `tr_handshake::fire_timer(this_ptr)`. SAFETY line above each. DEV handshake.201 |
| 2 | DH pool `&mut` taken before the mutex | applied: lock first, then `get()`, SAFETY text corrected (pop and push) |
| 3 | `let mut lock` | applied (both) |
| 4 | `let mut dh` | applied |
| 5 | `let mut handshake` (can_read, on_error) | applied |
| 6 | untagged literal logs / handshake.150 | applied per D-084 C3: all `[deviation: handshake.150]` tags removed, DEV handshake.150 withdrawn (WITHDRAWN line) |
| 7 | `b"req3"` | applied: `sv!("req3")` |
| 8 | SAFETY adjacency next to handshake.151 tag | applied: tag line above SAFETY at both sites |
| 9 | `<cerrno>` tag before `use libc;` | applied: tag dropped |
| 10 | DEV rows name deleted part files | applied as appended `CORRECTION handshake.001` with real path and current tag lines (file is append-only) |
| 11 | StackBuffer construction forms | applied (D-084 C5): `::default()` at all three sites (peer_io.rs uses `Default::default()`) |
| C6 | `#[repr(C)]` on `tr_handshake` | applied: removed |

Counts: 11 findings + C6, all applied, 0 not applied. New DEV: handshake.201. Residual: public entry points above the callbacks and the timer closure hold only raw pointers; Miri list (RULEBOOK 12).

## Verification

- line-check handshake.rs: OK (2 sections, 1235 lines).
- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-RF4c-1.log`): CI PASSED. The first run failed count-unsafe (13 new unsafe fns without SAFETY); fixed.
- `cargo test --workspace`: 470 passed, 0 failed, 9 ignored (libtransmission log `ci-logs/cargo-test-p2w4-RF4c-1.log`: 421/0/9).
- pass-compare (`ci-logs/pass-compare-p2w4-RF4c-1.log`, 33 files): 293 expected, 293 passed, 0 failed, 0 missing, 7 extra.
