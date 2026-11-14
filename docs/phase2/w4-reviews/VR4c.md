# VR4c verification: P2W4 sub-wave 4c (RF4c-1 and RF4c-2 applied)

Verifier: VR4c (role R + evidence), Phase 2 Wave 4 sub-wave 4c. Subject: commits 8cc32a0 (RF4c-1, handshake.rs, DEVIATIONS.md) and 85b867d (RF4c-2, torrent_magnet.rs, stubs/session.rs, stubs/torrent.rs, DEVIATIONS.md). Rulings checked: D-084 (C1-C6 for R4c-1, C1-C10 for R4c-2). Only this report and the evidence logs were written.

## Verdicts

| File | Verdict | wrong-behaviour | rule-violation | cosmetic |
|---|---|---|---|---|
| `crates/libtransmission/src/handshake.rs` | reject (one tag missing, see F1) | 0 | 1 | 0 |
| `DEVIATIONS.md` (handshake.001-201 rows, CORRECTION line, torrent_magnet.105/107) | reject (see F2) | 0 | 1 | 0 |
| `crates/libtransmission/src/torrent_magnet.rs` | reject (see F3) | 0 | 1 | 0 |
| `crates/libtransmission/src/stubs/session.rs` (session.005) | sign-off | 0 | 0 | 0 |
| `crates/libtransmission/src/stubs/torrent.rs` (torrent.005, T9) | sign-off | 0 | 0 | 0 |

Totals: wrong-behaviour 0, rule-violation 3, cosmetic 0. Every RF4c-1 and RF4c-2 finding is applied as stated, and the core fixes hold: the DH pool `&mut` is taken only under the mutex, no `&mut self` or `&mut tr_peerIo` is live across `on_done` in the `done`/`fire_done`/`fire_timer`/`read_*`/`on_error`/`can_read` chain, and the handshake.150 and torrent_magnet.105 entries and tags are gone.

## Verification of RF4c-1 (handshake.rs, commit 8cc32a0)

- Finding 1 (raw `this` for `done`, `fire_done`, `fire_timer`, all 11 `read_*`): applied. `done` is `unsafe fn done(this: *mut Self, ..)` (400), `fire_done` (2113) takes raw `this` and swaps the callback out before `(cb)(..)` (2134-2135), `fire_timer` (2145) takes raw `this`. `can_read` (1704) and `on_error` (1836) pass raw pointers on. Every `read_*` return to `done` is `return Self::done(this, ..)` (843 to 1659), with no `&mut` alive. The only `&mut self` calls left (`send_handshake`, `send_ya`, `set_state`, `maybe_recycle_dh`, `get_dh`) are short and do not reach a callback.
- Finding 2 (DH pool): applied. `pop_dh_pool` (525) and `push_dh_pool` (553) lock `tr_handshake__dh_pool_mutex` first, then take `tr_handshake__dh_pool.get()`, and the SAFETY text matches.
- Findings 3, 4, 5 (`let mut lock`, `let mut dh`, `let mut handshake`): applied (530, 541, 558, 1705, 1837 area).
- Finding 6 (handshake.150): applied per D-084 C3. Zero `[deviation: handshake.150]` tags remain; DEV 150 is WITHDRAWN (DEVIATIONS.md:702).
- Finding 7 (`sv!("req3")`): applied (874, 1481 area).
- Finding 8 (SAFETY adjacency at 1710 and 1815): applied, the tag now sits above the SAFETY line, which is directly above the `unsafe`.
- Finding 9 (`<cerrno>` tag): applied (tag dropped).
- Finding 10 (DEV path/line rows): applied as an appended CORRECTION, but the line numbers it gives are stale (F2).
- Finding 11 and C5 (`StackBuffer::default()`): applied.
- C6 (`#[repr(C)]` removed): applied.
- New DEV handshake.201 (DEVIATIONS.md:703) is recorded but no site carries its tag (F1).

## Verification of RF4c-2 (torrent_magnet.rs, stubs, DEVIATIONS, commit 85b867d)

- T1 (`std::mem::take`, 552), T2 (`shim::slice_from_raw_parts`, 684), T3 (`shim::copy_n` with bounds-checked `dst`, 686-687), T6 (`let mut` on `info_dict_v`, `msg`, `tor`), T7 (`use libc;` removed): applied and verified in the file.
- T5 and T10 (`torrent_magnet.105`): tag removed, DEV WITHDRAWN (DEVIATIONS.md:697). No tag remains.
- T8 (table lines of torrent_magnet.002-009): the rows match the tag lines.
- C6 (`queue_session_thread`): call at 726-728 has the tag, SAFETY, and `unsafe { }` in D-068(a) order; the session stub (stubs/session.rs:686-687) takes `this: *mut tr_session`, as D-084 C6 rules. DEV torrent_magnet.107 (DEVIATIONS.md:698) is unique and points at 728.
- T9 (`metadata_download_` `pub(crate)`, stubs/torrent.rs:22): applied.
- T4 (`tr_torrentGetMagnetLink` / `…ToBuf` changed to `tor: &tr_torrent`): contrary to D-084 C2 (see F3).

## Residual findings

**F1.** `crates/libtransmission/src/handshake.rs:399, 787, 947, 1024, 1077, 1117, 1269, 1322, 1403, 1459, 1573, 1604, 2112, 2144` (the SAFETY lines that name handshake.201, and the `done`/`fire_done`/`fire_timer`/`read_*` functions they govern) — rule-violation — DEV handshake.201 is recorded (DEVIATIONS.md:703) but no `[deviation: handshake.201]` tag appears in the source; a grep for `handshake.201` finds only SAFETY text, so the deviation cannot be located by tag as the rule requires. Fix: add the tag line above the SAFETY line at each site (tag, SAFETY, code order). Severity: rule-violation, low.

**F2.** `DEVIATIONS.md:704` (CORRECTION handshake.001) — rule-violation — the current tag lines it lists are stale, most by 1 to 50 lines. Actual tag lines from grep: handshake.001 at 517 (listed 516), .002 at 526 (525), .003 at 554 (553), .101 at 752 (751), .102 at 776 (775), .103 at 815 (813), .104 at 982 (979), .105 at 1038 (1034), .106 at 1054 (1050), .107 at 1080 (1075), .108 at 1122 (1116), .109 at 1277 (1270), .110 at 1298 (1291), .111 at 1350 (1342), .112 at 1388 (1380), .113 at 1420 (1411), .114 at 863 (861), .151 at 1504 ... 1855 (listed 1494 ... 1843), .152 at 1521, 1623, 1942 (listed 1511, 1611, 1930), .153 at 1977-1986 (listed 1965-1974), .154 at 2122, 2131 (listed 2109, 2118), .155 at 2229, 2258 (listed 2215, 2244). Only .200 at 72 is correct. Fix: rewrite the line list from the current file. Severity: rule-violation, low.

**F3.** `crates/libtransmission/src/torrent_magnet.rs:844` and `:853` (`tr_torrentGetMagnetLink(tor: &tr_torrent)`, `tr_torrentGetMagnetLinkToBuf(tor: &tr_torrent, ..)`) — rule-violation — D-084 C2 says C-API functions take "the parameter form already declared in the W1-reviewed transmission.rs if declared there, else R4.13". transmission.rs:1502 and :1508 declare both functions in the C header as `tr_torrent const* tor` (the re-exports at :1503 and :1509 carry no other form). The declared form is therefore the pointer form, and the applied `&tr_torrent` departs from the ruling. The R4c-2 finding T4 and the RF4c-2 report say the ruling applies R4.13, but the declaration exists in the file. Fix: restore `tor: *const tr_torrent` and dereference inside a `unsafe` block with a SAFETY note, or record a 1.5 candidate ruling that overrides D-084 C2. Severity: rule-violation, medium (no current C caller; no behaviour change).

## Checked and found correct

- Line structure: `line-check` OK for handshake.rs (2 sections, 1235 lines) and torrent_magnet.rs (2 sections, 467 lines).
- Deviation tags: none for handshake.150 or torrent_magnet.105. Tags for 001-003, 101-114, 151-155, 200 and torrent_magnet.001-009, 100-104, 106, 107 each map to a DEV row.
- DEV ids: no duplicate `DEV`/`WITHDRAWN` ids for handshake or torrent_magnet. The only repeated ids are `CORRECTION` lines for other families (peer_io.111, web.010, web.017), which the append-only rule permits.
- SAFETY adjacency: count-unsafe reports handshake.rs 52 unsafe / 53 SAFETY and torrent_magnet.rs 6 / 6; the script's CI check passed.

## Evidence

Logs under `ci-logs/` (suffix `p2w4-4c-final`):

- `ci-run-p2w4-4c-final.log`: `scripts/ci.sh` run under the cargo lock, **CI PASSED** (rc 0). Includes count-unsafe TOTAL unsafe=1730 SAFETY=1716.
- `cargo-test-p2w4-4c-final.log`: `cargo test --workspace`, 470 passed, 0 failed, 9 ignored (libtransmission 421 / 0 / 9).
- `pass-compare-p2w4-4c-final.log`: 33 files, 293 expected, 293 passed, 0 failed, 0 missing, 7 extra.
- `count-unsafe-p2w4-4c-final.log`: TOTAL unsafe=1730 SAFETY=1716; handshake.rs 52/53, torrent_magnet.rs 6/6, stubs/session.rs 3/3.
- `count-stubs-p2w4-4c-final.log`: 5 stub files, 274 forward-stub items.
- `line-check-p2w4-4c-final.log`: both files OK.

Note: pass-compare was run without the cargo lock, since it reads the cargo log and builds nothing.
