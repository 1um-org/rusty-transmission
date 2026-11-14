# RF4d-1 applied: peer_msgs.rs (R4d-1, R4d-2, R4d-3)

Rulings: D-088 (and D-075(e), D-081, D-084 C1). Files: `crates/libtransmission/src/peer_msgs.rs`, `stubs/peer_mgr.rs`, `stubs/session.rs`, `DEVIATIONS.md` (appended WITHDRAWN/CORRECTION/DEV lines).

## R4d-1
| # | result |
|---|---|
| 1 | applied: `[deviation: peer_msgs.420]` at both trait declarations |
| 2 | applied: `tr_peerMsgs__n_peers` private |
| 3 | applied: all `tr_peerMsgsImpl` fields private except `base` |
| 4 | applied: DEV peer_msgs.450 + tag at `MessageBuffer` |
| 5 | applied: `impl PartialEq for peer_request` glue (via `operator_eq`), no tag (operators rule) |
| 6 | applied: `[no-equivalent: Rust-only glue trait ... R4.6]` tag on `tr_peerMsgsImpl__Arg` |
| 7 | applied: peer_msgs.418 named at the myLogMacro site |
| 8 | not applied: `[[nodiscard]]` is a rule-dropped attribute (RULEBOOK 1.1 table, no tag needed) |
| 9 | partial: direct returns in `peer_request::new`, `tr_incoming::new`; `incoming_piece_data::new` keeps `let this` because `//|` ctor-body lines sit between literal and return |
| 10 | applied: `reject_all_requests` iterates `self.peer_requested_` directly, raw pointer and notes removed |
| 11 | applied with 5/F5: boilerplate SAFETY texts replaced by per-site text (tor_/io_/session/peer_info/span) |
| 12, 13 | not applied (notes only: `Box<dyn Timer>` is the standard mapping; dropped `const` on members has no Rust form) |
| 14 | not applied (note: trait impl delegates to the inherent method, correct) |
| COORD A | applied per D-088: `publish(this: *mut Self, ..)`; `request_blocks`, `cancel_block_request` raw-receiver; callers pass `self as *mut Self` for the call only. `set_choke` has no publish call (nothing to change) |

## R4d-2
| # | result |
|---|---|
| F1 | applied: DEV peer_msgs.452 + tag at the `TR_NAME " "` concat |
| F2 | applied: stub `reqq` returns `usize`; `.into()` and its tag removed; DEV 410 WITHDRAWN, 405 CORRECTION |
| F3 / C1 | applied: `PartialEq`/`PartialOrd for tr_pex` in stubs/peer_mgr.rs from `operator==` / `operator<`; DEV 402 CORRECTION |
| F4 / C2 | applied: in `parse_ltep_handshake` `peer_info`, `tor`, `io` are raw pointers across `maybe_start_metadata_transfer`/`tr_peerMgrAddPex`/`publish`; `tor` in `request_blocks`, `process_peer_message`, `read_piece_data`, `client_got_block` raw. `parse_ut_metadata` unchanged (no re-entrant call, `&mut tor` is a temporary use) |
| F5 | applied (see R4d-1 #11) |
| F6 | applied: `[deviation: peer_msgs.401]` at both `set_difference` calls |

## R4d-3
| # | result |
|---|---|
| 1 | applied: `process_peer_message(this: *mut Self, ..)` (and `read_piece_data`, `client_got_block`, `parse_ltep`, `parse_ltep_handshake`) raw; `can_read` passes `msgs`; SAFETY note and DEV 301 corrected |
| 2 | applied: `tor` raw pointer in `client_got_block`, `process_peer_message`, `read_piece_data` (no shared ref across `write_block`/`publish`) |
| 3 | applied: `create` derives `msgs_ptr` from `ret.get_unsized()` after `from_box` (the Box keeps its heap address, so `Box::into_raw` was unnecessary); DEV 303 CORRECTION |
| 4 | applied: `weak_this` read via `addr_of!` field place in `did_write`/`can_read` |
| 5 | applied: duplicate 413 tag, stale `[gap]` removed; orphan SAFETY lines (`maybe_send_metadata_requests`, `add_next_block`) removed; boilerplate SAFETY replaced |
| 6 | applied: `piece.is_none()` |

DEV: new 450, 452; WITHDRAWN 302, 410; CORRECTION 301, 303, 402, 405, 414, 421. (Id 451 unused.)

## Verification
- line-check peer_msgs.rs: OK.
- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-RF4d-1.log`): CI PASSED (unsafe 1826 / SAFETY 1821 total, as the web.rs/webseed.rs gap before).
- `cargo test --workspace` (`ci-logs/cargo-test-p2w4-RF4d-1.log`): 470 passed, 0 failed, 9 ignored.
- pass-compare (`ci-logs/pass-compare-p2w4-RF4d-1.log`): 293/293/0/0, 7 extra.
- Residual: the trait entry points (`request_blocks`, `maybe_cancel_block_request`, `pulse` etc.) still have `&mut self` params and derive the raw receiver from them; Miri list.
