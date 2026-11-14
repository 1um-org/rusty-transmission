# VR4c-2 verification: RF4c-3 (commit f5ee748) fixes VR4c F1-F3 (P2W4 sub-wave 4c)

Verifier: VR4c-2 (role R + evidence), Phase 2 Wave 4 sub-wave 4c. Subject: commit f5ee748 (RF4c-3, `handshake.rs`, `torrent_magnet.rs`, `DEVIATIONS.md`). Prior report: `docs/phase2/w4-reviews/VR4c.md`. Rulings checked: D-084 (C1, C2, C6), D-085. Only this report and the evidence logs were written.

## Verdicts

| File | Verdict | wrong-behaviour | rule-violation | cosmetic |
|---|---|---|---|---|
| `crates/libtransmission/src/handshake.rs` | sign-off (F1 fixed) | 0 | 0 | 0 |
| `crates/libtransmission/src/torrent_magnet.rs` | sign-off (F3 fixed) | 0 | 0 | 0 |
| `DEVIATIONS.md` | sign-off (F2 fixed; DEV ids unique) | 0 | 0 | 0 |

## F1: handshake.201 tags (handshake.rs)

- 14 `[deviation: handshake.201]` tags, at lines 399, 788, 949, 1027, 1081, 1122, 1275, 1329, 1411, 1468, 1583, 1615, 2124, 2157.
- Each tag sits one line above its `// SAFETY:` line (400, 789, ...), and the SAFETY line sits one line above its `unsafe fn` (401 `done`, 790 `read_yb`, 951 `read_vc`, 1029 `read_crypto_select`, 1083 `read_pad_d`, 1124 `read_handshake`, 1277 `read_peer_id`, 1331 `read_ya`, 1413 `read_pad_a`, 1470 `read_crypto_provide`, 1585 `read_pad_c`, 1617 `read_ia`, 2126 `fire_done`, 2159 `fire_timer`). Tag, SAFETY, code order holds at all 14.
- The 14 tagged functions are exactly the set the DEV handshake.201 row names (`done`, `fire_done`, `fire_timer`, all 11 `read_*`). `grep unsafe fn` lists no other raw-`this` function that carries a handshake.201 SAFETY line, so no site is missing and none is spurious.
- Tag count (14) equals the count of SAFETY lines naming handshake.201 (14).

## F2: CORRECTION handshake.001 line numbers (DEVIATIONS.md)

- Compared each claimed line of the CORRECTION entry with `grep -n "[deviation: <id>]"` on the current `handshake.rs`. All 24 ids match exactly: handshake.001 518, .002 527, .003 555, .101 753, .102 777, .103 817, .104 985, .105 1042, .106 1058, .107 1085, .108 1128, .109 1284, .110 1305, .111 1358, .112 1396, .113 1429, .114 865, .151 (9 lines), .152 (3), .153 (4), .154 (2), .155 (2), .200 72. No mismatch.

## F3: magnet functions (torrent_magnet.rs)

- `tr_torrentGetMagnetLink(tor: *const tr_torrent)` and `tr_torrentGetMagnetLinkToBuf(tor: *const tr_torrent, buf, buflen)` match the form declared in `crates/libtransmission/src/transmission.rs:1502` and `:1508` (`tr_torrent const* tor`), as D-084 C2 requires.
- The deref in `tr_torrentGetMagnetLink` is inside `unsafe { (*tor).magnet() }` with a `// SAFETY:` line directly above it. The ToBuf caller passes the pointer through unchanged.

## DEV id uniqueness (DEVIATIONS.md)

- `grep` over all `DEV`, `WITHDRAWN` and `CORRECTION` lines: no duplicate DEV or WITHDRAWN id. The only repeated ids are `CORRECTION peer_io.111`, `CORRECTION web.010` and `CORRECTION web.017`, which the append-only rule permits (as VR4c noted). `DEV handshake.201` appears once (line 703). `handshake.150` and `torrent_magnet.105` remain WITHDRAWN.

## New findings

None. Checked: the RF4c-3 diff touches only the 14 tag lines, one CORRECTION line, and the two magnet signatures plus one body line. No code or `//|` upstream line changed. The DEVIATIONS.md change is one line.

## Residuals (non-blocking, no action required for sign-off)

- `tr_torrentGetMagnetLink` is a safe `pub fn` that dereferences its raw-pointer argument. This is the form D-084 C2 and transmission.rs mandate, so it is compliant. The safety precondition lives in the SAFETY comment, not the signature. Candidate for a rulebook 1.5 note (C-API functions with raw receivers), not a 4c fix.

## Evidence

Logs under `ci-logs/`, suffix `p2w4-4c-final2`:

- `ci-run-p2w4-4c-final2.log`: `scripts/ci.sh` under the cargo lock, rc 0, **CI PASSED**. count-unsafe TOTAL unsafe=1731 SAFETY=1717 (unchanged from RF4c-3).
- `cargo-test-p2w4-4c-final2.log`: `scripts/dev.sh cargo test --workspace` under the cargo lock, rc 0. Totals: **470 passed, 0 failed, 9 ignored**.
- `pass-compare-p2w4-4c-final2.log`: `tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w4-4c-final2.log --pass-list reference/pass-list.txt` on the same 33 files as `pass-compare-p2w4-RF4c-3.log`: **293 expected, 293 passed, 0 failed, 0 missing, 7 extra**.
- `scripts/count-unsafe.sh`: exit 0, TOTAL unsafe=1731 SAFETY=1717 (no unsafe without a SAFETY line).
- `scripts/count-stubs.sh`: 5 stub files, 274 forward-stub items.
- `line-check` (host `target/host/debug/line-check --upstream upstream`): `OK crates/libtransmission/src/handshake.rs (2 sections, 1235 lines)`; `OK crates/libtransmission/src/torrent_magnet.rs (2 sections, 467 lines)`.

Note: the pass-compare file list is taken from the 33 files in `ci-logs/pass-compare-p2w4-RF4c-3.log`, run under zsh word split.
