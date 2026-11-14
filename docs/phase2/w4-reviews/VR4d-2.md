# VR4d-2 verification: P2W4 sub-wave 4d (RF4d-2 applied, commit 71c970f)

Verifier: VR4d-2 (role R + evidence). Subject: commit 71c970f, report `RF4d-2-applied.md`. Rulings: D-089, D-088, D-075(e), D-081. Only this report and the evidence logs were written.

## Verdicts

| File | Verdict | Notes |
|---|---|---|
| `crates/libtransmission/src/peer_msgs.rs` | sign-off | R1, R2, R3 fixed; no `&mut self`, `&mut tr_torrent` or `&mut` into the msgs object live across peer-mgr calls or `publish` (checked). Observation O1 only |
| `crates/libtransmission/src/webseed.rs` | sign-off | R1 fixed at 765; raw `tor` and `addr_of!` of the base; SAFETY true; DEV webseed.011 matches its tag (line 764 vs tag 763, cosmetic) |
| `crates/libtransmission/src/stubs/peer_mgr.rs` | sign-off | C1 applied (comment at 36, 63 now accurate); `tr_peerMgrGetNextRequests` takes raw pointers (51-53); CORRECTION peer_mgr.002 matches |
| `DEVIATIONS.md` | reject | Commit introduces duplicate ids (N1). Fix: remove the stale duplicate rows or merge them into one CORRECTION row per id |

## Verification of VR4d residuals

| # | Verdict | Evidence |
|---|---|---|
| R1 | applied | `maybe_send_block_requests(this: *mut Self)` (4155), `tr_peerMgrGetNextRequests((*this).tor_, addr_of!((*this).base.base), n)` (4187); `pulse` passes `self as *mut Self` (4103); webseed.rs:765 raw `(*this).tor` |
| R2 | applied | `parse_ut_pex` (2390), `parse_ut_metadata` (3129), `send_ut_pex` (2480) take `this: *mut Self`; `tr_peerMgrAddPex` (2441, 2468, 3090, 3106) and `tr_peerMgrGetPeers` (2515) use `(*this).tor_` raw |
| R3 | applied | `payload: *mut MessageReader` through `parse_ltep` (2325), `parse_ltep_handshake` (2854), `parse_ut_pex`, `parse_ut_metadata`, `process_peer_message` (3232), `read_piece_data` (3711); `can_read` passes `current_payload` (4061, from `addr_of_mut!((*msgs).incoming_.payload)`, 4030) |
| C1 | applied | stubs/peer_mgr.rs:36, 63 comments |
| C3 | applied | no orphan `// SAFETY:` above the block at maybe_send_block_requests; single note at 4155 |
| C5 | applied in text, but duplicated (N1) | CORRECTION peer_msgs.303 now says `get_unsized()` (line 740), code matches (`get_unsized`); the earlier CORRECTION 301/421 rows are still present (N1) |
| C4 | accepted as structural per D-089 | `let mut this` at 831 and 4639 remain |

## Checks of the commit

- `&mut` audit: the only remaining `&mut` into the object are disjoint-field or temporary: `blocks = &mut (*this).incoming_.blocks` (3806) ends at `blocks.remove` before `client_got_block`; `requests = &mut (*this).peer_requested_` (3470) has no publish or peer-mgr call in scope; `&mut *(*this).tor_` (3160, 3185) has no peer-mgr call and no publish; `&mut *self.io_.get()` (2254, 2312) is peer-io, not peer-mgr. Conforming.
- Observation O1 (not a finding): `pulse(&mut self)` (4095) passes `self as *mut Self` to `maybe_send_block_requests` while the `&mut self` binding is still in scope; it is not used during the call. Same pattern as DEV 460's note. COORD may want this stated.
- SAFETY notes touched by the commit (4155, 4187 region, 3948, 2389, 2480, 3128, 1215, 1334, 3231, 3710, 3856, webseed.rs:763-764): all true for the code as written.
- Stub `tr_peerMgrGetNextRequests` has no other call sites outside peer_msgs.rs:4187 and webseed.rs:765.
- No new `&mut` introduced across `publish` or peer-mgr calls.

## Findings

**N1 (new, rule-violation, DEVIATIONS.md, medium).** Commit 71c970f adds `CORRECTION peer_msgs.301` (DEVIATIONS.md:747) and `CORRECTION peer_msgs.421` (DEVIATIONS.md:748), but the earlier rows `CORRECTION peer_msgs.301` (739) and `CORRECTION peer_msgs.421` (744) are kept. DEV ids must be unique. Row 739 is now false: it says `process_peer_message(this, id, payload: &mut MessageReader)` and `can_read` passes `&mut *current_payload`; the code passes `*mut MessageReader`. Row 744 is the superseded base text that RF4d-2 says it replaces. Check: `grep -o "^[A-Z]* [a-z_]*\.[0-9]*" DEVIATIONS.md | sort | uniq -c | awk '$1>1'` lists `CORRECTION peer_msgs.301`, `CORRECTION peer_msgs.421` (also `CORRECTION peer_io.111`, `CORRECTION web.010`, `CORRECTION web.017`, which predate this commit and are not in scope). Fix: delete the stale rows 739 and 744, or merge them into the new rows 747 and 748.

**O2 (cosmetic).** DEV peer_msgs.460 and .461 cite lines 4103 and 4181; the tags are at 4106 and 4185. DEV webseed.011 cites 764; the tag is at 763. Line numbers in DEV rows are informational.

**O3 (cosmetic).** `CORRECTION peer_mgr.002` shares its id with the DEV row at DEVIATIONS.md:635. This follows the existing DEV+CORRECTION convention used for peer_msgs.301 but makes the same duplicate-id check fail if it is applied strictly. COORD ruling needed.

## Evidence

Each run under the cargo lock (`scratchpad/cargo.lock`), dev container:

- `ci-logs/ci-run-p2w4-4d-final2.log`: `scripts/ci.sh`, rc 0, **CI PASSED**. count-unsafe TOTAL unsafe=1830 SAFETY=1825; no MISSING line in the script output. Versus VR4d (1826/1821) the total rose by 4, from the tag and code lines added in this commit (peer_msgs 99/107, webseed 92/91, stubs/peer_mgr 1/1).
- `ci-logs/cargo-test-p2w4-4d-final2.log`: `scripts/dev.sh cargo test --workspace`, rc 0: **470 passed, 0 failed, 9 ignored**.
- `ci-logs/pass-compare-p2w4-4d-final2.log`: 33 files, **293 expected, 293 passed, 0 failed, 0 missing, 7 extra** (same file set as RF4d-2).
- `ci-logs/count-unsafe-p2w4-4d-final2.log`: TOTAL unsafe=1830 SAFETY=1825. peer_msgs.rs 99/107, webseed.rs 92/91, stubs/peer_mgr.rs 1/1.
- `ci-logs/count-stubs-p2w4-4d-final2.log`: 5 stub files, 311 forward-stub items.
- `ci-logs/line-check-p2w4-4d-final2.log`: `OK peer_msgs.rs (2 sections, 2417 lines)`, `OK webseed.rs (2 sections, 550 lines)`. The stubs/peer_mgr.rs error is expected: it has no `//@ upstream:` marker and CI excludes it.
