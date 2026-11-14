# VR4d verification: P2W4 sub-wave 4d (RF4d-1 applied)

Verifier: VR4d (role R + evidence), Phase 2 Wave 4 sub-wave 4d. Subject: `crates/libtransmission/src/peer_msgs.rs` as fixed by commit ac831f5 (RF4d-1, report `RF4d-1-applied.md`), `stubs/peer_mgr.rs`, `stubs/session.rs`, `DEVIATIONS.md`. Rulings checked: D-088 (and D-075(e), D-081, D-084 C1). Only this report and the evidence logs were written.

## Verdicts

| File | Verdict | wrong-behaviour | rule-violation | cosmetic |
|---|---|---|---|---|
| `crates/libtransmission/src/peer_msgs.rs` | reject (one D-088 violation, residual R1) | 0 | 3 (R1 medium, R2 and R3 low, COORD) | 4 |
| `crates/libtransmission/src/stubs/peer_mgr.rs` | sign-off (stale comment, C1) | 0 | 0 | 1 |
| `crates/libtransmission/src/stubs/session.rs` | sign-off | 0 | 0 | 0 |
| `DEVIATIONS.md` (peer_msgs.300-452, WITHDRAWN/CORRECTION lines) | sign-off (stale text in CORRECTION 303, cosmetic) | 0 | 0 | 1 |

## Verification of R4d-1 findings

| # | Verdict | Evidence |
|---|---|---|
| R4d-1 1 | applied | `[deviation: peer_msgs.420]` at both declarations (count 4 = 2 decl + 2 impl) |
| R4d-1 2 | applied | `static tr_peerMsgs__n_peers` (line 341) is private |
| R4d-1 3 | applied | only `pub base` in `tr_peerMsgsImpl` (1854); all other fields private |
| R4d-1 4 | applied | DEV 450 and tag at `MessageBuffer` |
| R4d-1 5 | applied | `impl PartialEq for peer_request` (802) delegates to `operator_eq` (767); used at 3470 |
| R4d-1 6 | applied | `[no-equivalent: ... R4.6]` tag on `tr_peerMsgsImpl__Arg` |
| R4d-1 7 | applied | `peer_msgs.418` named at the log-macro site (943) |
| R4d-1 8 | accepted (not applied) | `[[nodiscard]]` is dropped with no tag per RULEBOOK 1.1 table (`docs/rulebook/RULEBOOK-1.1-full.md:203`) |
| R4d-1 9 | accepted (partial) | direct returns in `peer_request::new` and `tr_incoming::new`; `let mut this` remains at 831 (`tr_incoming__incoming_piece_data::new`) and 4639 (`tr_peerMsgs::new`). Cosmetic residual C4 |
| R4d-1 10 | applied | `reject_all_requests` (1486) iterates `self.peer_requested_`; no raw pointer, no SAFETY |
| R4d-1 11 | applied | boilerplate SAFETY text removed (grep for "as the C++ caller guarantees": 0) |
| R4d-1 12, 13 | accepted (notes only) | `Option<Box<dyn Timer>>` is the standard mapping; dropped `const` has no Rust form |
| R4d-1 14 | accepted (note) | trait impl delegates to the inherent `socket_address`; resolves correctly |
| R4d-1 COORD A | applied per D-088 | `publish(this: *mut Self, ..)` (1759); callers `request_blocks` (1335), `cancel_block_request` (1216), `process_peer_message`, `read_piece_data`, `client_got_block`, `did_write`, `can_read`, `got_error` pass raw pointers; `set_choke` (1250) has no publish call in its chain |

## Verification of R4d-2 findings

| # | Verdict | Evidence |
|---|---|---|
| F1 | applied | DEV 452 and tag at the `TR_NAME " "` concat (2803) |
| F2 | applied | stub `reqq` returns `usize` (session.rs:703); `.into()` gone (`client_reqq` 1561); DEV 410 WITHDRAWN, 405 CORRECTION |
| F3 / C1 | applied | `PartialEq`/`PartialOrd for tr_pex` (stubs/peer_mgr.rs:127-143) implement upstream `operator==` and `operator<` (peer-mgr.h:658-666); no `unimplemented!` on either; DEV 402 CORRECTION |
| F4 / C2 | applied for the named sites | `parse_ltep_handshake` (2852) takes raw `peer_info`/`tor`/`io`; `maybe_start_metadata_transfer` (2986) via raw `tor`; `tr_peerMgrAddPex` (3088, 3104) via raw pointers. Residual R1/R2 below for other sites |
| F5 | applied | see R4d-1 11 |
| F6 | applied | `[deviation: peer_msgs.401]` on both `set_difference` call sites (count 3 = helper + 2) |

## Verification of R4d-3 findings

| # | Verdict | Evidence |
|---|---|---|
| 1 | applied | `process_peer_message(this: *mut Self, ..)` (3229); `can_read` (4058) passes `msgs`; SAFETY (3945) and CORRECTION 301 updated. Residual R3 (payload `&mut`) |
| 2 | applied | `tor` raw in `client_got_block` (3854), `process_peer_message` (3231), `read_piece_data` (3710); no shared ref live across `write_block` or `publish` |
| 3 | applied | `create` (4712-4722) derives `msgs_ptr` from `ret.get_unsized()` after `from_box`; DEV 303 CORRECTION (text says `ret.get()`, cosmetic C5) |
| 4 | applied | `weak_this` read via `addr_of!` field place in `did_write` (3917) and `can_read` (3951) |
| 5 | applied | duplicate 413 tag removed (count 1); `[gap]` text near `can_read` removed; orphan SAFETY at `maybe_send_metadata_requests` removed. Residual orphan at 4178 (C3) |
| 6 | applied | `piece.is_none()` (4316) |

## Verification of D-088 rulings

- `publish` raw receiver (1759) and its callers: all call sites (cancel, request, process_peer_message, read_piece_data, client_got_block, did_write, can_read, got_error) use `Self::publish(this|msgs|vmsgs, ..)`. Exception: the `&mut` temporaries `(*this).base.peer_info.get()` at 3385, 3408, 3595, 3626, 3779, 3929 end before the publish on the following statement. Conforming.
- `process_peer_message` raw receiver (3229) and its `can_read` call (4058): conforming (residual R3 on the payload reference).
- `create` raw pointer taken after the Box placement (4716-4720): conforming.
- No `&mut tr_torrent`/`&mut tr_peer_info` across peer-mgr calls: violated in `maybe_send_block_requests` (4181), see R1. Other sites conforming: `tr_peerMgrAddPex` at 2440, 2467, 3088, 3104 take raw pointers; `tr_peerMgrGetPeers` at 2513 takes raw `self.tor_`.
- `tr_pex` comparisons as upstream: conforming (stubs/peer_mgr.rs:127-143).

## Residual findings

**R1.** `crates/libtransmission/src/peer_msgs.rs:4181` — D-088 (no `&mut tr_torrent` across peer-mgr calls), D-075(e) — `maybe_send_block_requests` passes `&mut *self.tor_` and `&self.base.base` into `tr_peerMgrGetNextRequests` while the `&mut self` of the same object is live. Fix: pass `self.tor_` (raw) to a peer-mgr entry that takes a pointer, or derive both from a raw `this`, as at 1216/1335. Severity: rule-violation, medium. (New finding, not in R4d-1..3; the stub signature at stubs/peer_mgr.rs:51 also takes `&mut tr_torrent` and should become a raw pointer when peer-mgr is translated.)

**R2.** `crates/libtransmission/src/peer_msgs.rs:2366`, `2373`, `2479`, `3126` (`(*this).parse_ut_pex`, `(*this).parse_ut_metadata`, `send_ut_pex`, `parse_ut_metadata` via `&mut self`) — D-075(e) — a whole-object `&mut self` is live across `tr_peerMgrAddPex` (2440, 2467), `tr_peerMgrGetPeers` (2513) and `set_metadata_piece` (3182). Not covered by D-088's literal wording (which names `publish` and the tr_torrent/tr_peer_info references). Fix or COORD ruling; no re-entry path is visible in this range. Severity: rule-violation, low (COORD).

**R3.** `crates/libtransmission/src/peer_msgs.rs:4058` (call site, payload `&mut` in `can_read`) — D-075(e) — `&mut *current_payload` (a `&mut MessageBuffer` into `incoming_.payload`) is live across the `publish` calls inside `process_peer_message` (3280-3671, 3781). The D-088 ruling fixed only the receiver. The SAFETY note at 3945 says "the only `&mut` is the disjoint field" and is true for aliasing with `&mut self`, but the reference is still live across a re-entrant callback. Severity: rule-violation, low (COORD ruling on whether the payload should also be a raw pointer).

**C3.** `crates/libtransmission/src/peer_msgs.rs:4178` — 1.4 SAFETY placement — orphan `// SAFETY:` line above the bare `{` block in `maybe_send_block_requests`; the note that matches the `unsafe` at 4181 is the second one. Severity: cosmetic.

**C4.** `crates/libtransmission/src/peer_msgs.rs:831` and `4639` — clippy `let_and_return` pattern (`let mut this = Self {..}; this`) not converted (RF4d-1 #9 partial). Severity: cosmetic.

**C5.** `DEVIATIONS.md:740` — CORRECTION peer_msgs.303 says `msgs_ptr` is derived from `ret.get()`; the code uses `ret.get_unsized()` (4720). Severity: cosmetic. DEV 421 base line (DEVIATIONS.md:736) also still describes the pre-fix `self as *mut ...` form; CORRECTION 744 supersedes it.

**C6.** `crates/libtransmission/src/stubs/peer_mgr.rs:65-66` — stale comment says the tr_pex comparison is "unimplemented until the peer-mgr translation"; the comparisons are now implemented (127-143). Severity: cosmetic.

## Fix introduced no new finding

- The raw-receiver changes compile and pass the test suite; no new `&mut` across `publish` was found.
- `PartialOrd`/`PartialEq` for `tr_pex` are consistent with `compare`; `set_difference` now runs with a correct `<`.
- DEV ids: no duplicates among DEV/WITHDRAWN/CORRECTION for `peer_msgs.*`. Every `deviation: peer_msgs.N` tag in `peer_msgs.rs` has a DEV row, and every DEV row has at least one tag (WITHDRAWN 302 and 410 have none, as intended).
- SAFETY notes checked and true: `publish` (1758), `cancel_block_request` (1215), `request_blocks` (1334), `process_peer_message` (3228), `read_piece_data` (3707), `client_got_block` (3853), `did_write` (3914-3916), `can_read` (3945), `create` (4716-4718), `reject_all_requests` (1487). `maybe_send_block_requests` SAFETY at 4178 is true but misplaced (C3).

## Evidence

Logs under `ci-logs/` (suffix `p2w4-4d-final`), each run under the cargo lock (`scratchpad/cargo.lock`):

- `ci-run-p2w4-4d-final.log`: `scripts/ci.sh`, **CI PASSED** (rc 0). count-unsafe TOTAL unsafe=1826 SAFETY=1821; MISSING 0.
- `cargo-test-p2w4-4d-final.log`: `scripts/dev.sh cargo test --workspace`, 470 passed, 0 failed, 9 ignored (sum of all `test result` lines).
- `pass-compare-p2w4-4d-final.log`: 33 files (the list in `pass-compare-p2w4-RF4d-1.log`), 293 expected, 293 passed, 0 failed, 0 missing, 7 extra.
- `count-unsafe-p2w4-4d-final.log`: TOTAL unsafe=1826 SAFETY=1821; peer_msgs.rs 94/103, stubs/peer_mgr.rs 1/1, stubs/session.rs 3/3.
- `count-stubs-p2w4-4d-final.log`: 5 stub files, 311 forward-stub items.
- `line-check-p2w4-4d-final.log`: `OK crates/libtransmission/src/peer_msgs.rs (2 sections, 2417 lines)`.
