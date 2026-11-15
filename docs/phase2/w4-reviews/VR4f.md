# VR4f verification: RF4f-1 (1d8a9ac) and RF4f-2 (289e1f9) fixes for R4f-1..R4f-4 (sub-wave 4f)

Verifier: VR4f (role R, read-only except this report and the logs). Baseline reviewed: 50dd9d6 (BF4f). Applied reports: RF4f-1-applied.md, RF4f-2-applied.md. Rulings: D-097 (a)-(j), D-092, D-093(a), D-022, D-044.

## Verdicts

| File | Verdict | wrong-behaviour / rule-violation / cosmetic |
|---|---|---|
| crates/libtransmission/src/peer_mgr.rs | **REJECT** | 0 / 2 / 0 |
| crates/libtransmission/src/tests/net_test.rs | **SIGN-OFF** | 0 / 0 / 0 |
| crates/libtransmission/src/tests/tr_peer_info_test.rs | **SIGN-OFF** | 0 / 0 / 0 |
| crates/libtransmission/src/stubs/torrent.rs | **REJECT** (pending COORD ruling on D-022, finding 3) | 0 / 1 / 1 |
| crates/libtransmission/src/stubs/session.rs | **SIGN-OFF** for the 4f content | 0 / 0 / 1 |
| crates/libtransmission/src/stubs/announcer.rs | **SIGN-OFF** | 0 / 0 / 1 |
| DEVIATIONS.md (peer_mgr, net_test, tr_peer_info_test rows) | **SIGN-OFF** except the DEV 002 row (finding 2) | 0 / 0 / 1 |

Sub-wave 4f is not closed by RF4f-1 and RF4f-2 alone: two files reject. The two peer_mgr.rs findings are small (one line each). Finding 3 needs a COORD ruling on D-022 before it can be closed.

## Findings

### crates/libtransmission/src/peer_mgr.rs

1. `crates/libtransmission/src/peer_mgr.rs:5791-5792` — R4.16 (`docs/rulebook/callbacks-statics.md:10`: "A lambda in a `constexpr auto` … is `let` with the closure"), §8 (a non-rule change needs a DEV row; a `[gap:]` tag is for rule silence only) — `ComparePeerByLeastActive` (upstream `constexpr auto ComparePeerByLeastActive = [](…)`, `upstream/libtransmission/peer-mgr.cc:2314`) is a namespace-scope `fn` item tagged `[gap: lambda as fn item]`. R4.16 is not silent. RF4f-2 R13 declined the closure because "a closure would move the definition site", but a `const` fn-pointer item or a `let`-closure keeps the definition at the same place. Fix: use the R4.16 form, or add a `compile` DEV row that states the namespace-scope reason and tag it. Severity: rule-violation (low).

2. `crates/libtransmission/src/peer_mgr.rs:3941` — §8 (every active DEV row has its tag above the changed code) — DEV peer_mgr.002 (`DEVIATIONS.md:635`, active) has no `[deviation: peer_mgr.002]` tag anywhere in `crates/`. Its CORRECTION row (`DEVIATIONS.md:747`) describes `*const tr_peer`, but the code is `*const dyn tr_peer__virtual`. Fix: restore the tag above line 3941 with the current text, or WITHDRAW 002 per D-093(a) and delete the stale CORRECTION text. Severity: rule-violation (low, bookkeeping).

Checked and conforming in peer_mgr.rs (no finding): see "Checks" below.

### crates/libtransmission/src/stubs/torrent.rs

3. `crates/libtransmission/src/stubs/torrent.rs:57-59` — D-022 (`DECISIONS.md:39`: "every function body is `unimplemented!`"; "a stub reached at run time fails the test honestly; therefore a module whose code a scheduled test executes must be translated, not stubbed"), §8 — DEV peer_mgr.652 keeps a real body in `CumulativeCount::operator_add_assign` (`self.0 = self.0.wrapping_add(n)`). Judgment: **the exception is not valid under D-022 as written.** Its reason (`unimplemented!` would fail the peer paths) is exactly the honest failure D-022 says a run-time stub must produce; its remedy under D-022 is translation of the defining module (`torrent.h`, W5), not a body in the stub. The only comparable case is `stubs/session.rs:82` (`tr_session::unique_lock`, DEV session.004, from RF4b-4, not a 4f change), which also has a real body without a D-022 amendment. COORD must rule: (i) amend D-022 to admit real bodies for one-line run-time-reached stub items, recorded as DEV rows (then this finding and the session.004 question close), or (ii) restore `unimplemented!` and accept the failing peer tests until W5. Severity: rule-violation (medium, COORD ruling).

4. `crates/libtransmission/src/stubs/torrent.rs:68-` (to the end of the `impl tr_torrent` block) (the BF4f forward-stub block, `impl tr_torrent` members such as `webseed_count`, `webseed`, `stop_if_seed_limit_reached`, `on_block_received`, `count_missing_bytes_in_piece`, `client_can_upload`, `block_count` and the 4f fields at `:24-49`) — §8 / repo convention (torrent.001-005 and peer_msgs.403 each have a DEV row for their stub group) — no DEV row and no tag for the 4f stub members added by BF4f (BF4f.md "Stub items" table: +25). Only `unique_lock` (`:70`) and `operator_add_assign` (`:57`) carry peer_mgr tags. Fix: one DEV row for the 4f group (`compile`, "forward stub members of tr_torrent used by peer_mgr.rs; W5 replaces"). Severity: cosmetic (bookkeeping).

### crates/libtransmission/src/stubs/session.rs

5. `crates/libtransmission/src/stubs/session.rs:21-22` and `:733-749` — §8 / repo convention (session.001, .002, .005, peer_msgs.405 each cover their stub group) — the 4f additions (field `top_bandwidth_` at `:22`, methods `uploadSlotsPerTorrent`, `blocklist`, `add_uploaded`, `add_downloaded` at `:735-749`) have no DEV row and no tag (the `:21` comment is not a tag, and `[deviation: session.001]` at `:23` covers a different member). Fix: one DEV row for the 4f group. Severity: cosmetic.
   Note for COORD (not a 4f item): `stubs/session.rs:82` `tr_session::unique_lock` real body (DEV session.004) has the same D-022 question as finding 3; the ruling should cover both.

### crates/libtransmission/src/stubs/announcer.rs

6. `crates/libtransmission/src/stubs/announcer.rs:9-11` — §8 / convention — `tr_announcerAddBytes` (BF4f, D-074 A6) has no DEV row. Header form and `unimplemented!` body conform to D-022. Severity: cosmetic.

### DEVIATIONS.md (peer_mgr, net_test, tr_peer_info_test rows)

7. `DEVIATIONS.md:821-822` (WITHDRAWN peer_mgr.350/.351, DEV rows still category `logic`) — §8 category list (`compile | test | replaced-library | platform`) — stale category on withdrawn rows; the rows are withdrawn, so no action beyond a note. Severity: cosmetic.

No other locator, tag or category problem in the in-scope rows (see Checks).

## tests

- `crates/libtransmission/src/tests/net_test.rs`: SIGN-OFF. The RF4f-2 removal of the `[no-equivalent: #include of C/C++ standard library]` tag at line 28 is correct (R4.26). `use std::ffi::c_void;` at line 2 stays: RULEBOOK.md:63 and D-044 place the C-type `use` directly after `use crate::*;`, so R4f-1 finding 4 is declined validly. Open COORD item C1 (`Port`, `ExpectedPort` `let`) is covered by D-097(f); no new finding.
- `crates/libtransmission/src/tests/tr_peer_info_test.rs`: SIGN-OFF. The `client_sockaddr__p` change (`:240`, `*const` from `&client_sockaddr`, tag at `:239`) is correct: the closure (`:254-256`) only reads, and the test reads `client_sockaddr` through its owner before the call. DEV tr_peer_info_test.302 is present with the tag. No assertion changed.

## Checks (what was run or read)

- Fix application (RF4f-1 `1d8a9ac`, RF4f-2 `289e1f9`), all items of R4f-1, R4f-2, R4f-3, R4f-4 and D-097 (a)-(j) checked against the applied reports:
  - D-097(a) constants vs `upstream/libtransmission/peer-mgr.cc:1152-1167`: `BandwidthTimerPeriod` 500 ms (`peer_mgr.rs:3600`), `PeerInfoPeriod` 1 min (`:3604`), `RechokePeriod` 10 s (`:3608`), `MaxConnectionsPerSecond` 18 (`:3615`), `MaxConnectionsPerPulse` = 18*500/1000 = 9 (`:3621`, upstream `size_t(18 * 500ms / 1s)` = 9), `OutboundCandidatesListTtl` 2000 ms (`:3630`, upstream `BandwidthTimerPeriod * 4U`), `OutboundCandidateListCapacity` = 9*2000/500 = 36 (`:3638`, upstream = 36). Correct; no wrong-behaviour remains.
  - D-097(b) aliasing: read `rechoke_pulse_marshall` (`:3787-3800`), `unique_lock` (`:3720`), `rechokeUploads` head (`:5372-5440`), `rechoke_pulse` head (`:5581-5600`), `reconnect_pulse` head (`:5964-6000`), `peer_info_pulse` head (`:6108-6150`), `pumpAllPeers` and `bandwidth_pulse` (`:6217-6300`), `initiate_connection` and `make_new_peer_connections` (`:6627-6754`), `on_handshake_done` head (`:4024-4047`), `on_got_bad_piece` (`:2938-2962`). No `&mut` of the manager or swarm is held across `set_choke`, `peer.pulse()`, `remove_peer` or the handshake callback in these bodies. Not run under Miri (Phase 4 list, D-097(h)).
  - D-097(c): 12 `tr_swarm::unique_lock(...)` / `tr_torrent::unique_lock(...)` call sites in peer_mgr.rs (lines 2260, 2306, 2485, 2780, 2848, 2882, 3036, 4563, 4676, 4707, 5118, 5375) each carry DEV 601 above them; the swarm-internal call at `:2177` is under DEV 104. Stub signature `stubs/torrent.rs:70-72` matches.
  - D-097(d): hoisted `unsafe` at `close_bad_peers` (`:5835-5850`), `peer_info_pulse` (`:6108`), `initiate_connection` (`:6627`); the `tr_logAddTraceSwarm!` callers have no caller-side `unsafe`.
  - D-097(e)/(g): `partial_sort` sites use `sort_unstable_by` with `[gap: stl partial_sort]`/`[gap: stl partial_sort_copy]`; `std::sort(pex)` at `:4662` is `sort_unstable_by`; URBG `thread_local!` with tag 605.
  - R4f-2 F1-F13: `to_compact__2` (`:1104-1125`) now has `out` after `return out;` and `} }` after `//|     }`; `rebuild_webseeds` loop is `{ let mut i …; while … { …; i += 1 } }` with the body after its `//|` lines; WishlistMediator out-of-line bodies (`:3507-3520`, e.g. `observe_got_have_all`) have the head after `//| {` and `} }` after `//| }`; `CompareAtomsByUsefulness.operator_call` (ordinal 1); `count_piece_replication` uses `wrapping_add`; `WishlistMediator::new(this_ptr)` (DEV 602); `on_got_bad_piece` one raw `this` (CORRECTION 155); `char* pch` as `*mut u8` with per-site SAFETY (`pch.add(1)`, `:4979`).
  - R4f-4 R1 placement, spot check: about 25 of the ~47 listed sites in the `rechoke`, `ComparePeerByMostActive`, `disconnect`, `reconnect`, `peer_info_pulse`, `bandwidth` and `connect` ranges (`:5372-5440`, `:5747-5800`, `:5835-5866`, `:5964-6000`, `:6108-6150`, `:6217-6300`, `:6627-6754`) are correct: head and `{` after the C++ `{`, each body after its `//|` lines, `}` after `//| }`, `else {` after its `//| {`. Two mismatches found: none.
  - No statement moved or changed beyond the intended edits: token-level comparison (Rust code only, `//|` lines, braces and `;` ignored) of 50dd9d6 vs bfb76d0 (RF4f-1) and bfb76d0 vs 289e1f9 (RF4f-2). Every removed or added token belongs to an item listed in RF4f-1/RF4f-2 (wrapping_*, shim::transform, `Msec` Global, `contains_key` guard, `Self::` calls, `#[repr(C)]`/`#[derive]`, `impl ChokeData`, DEV tags). Order was checked by reading the spot-check sites above, not mechanically.
  - DEV rows: 42 in-scope rows (peer_mgr.*, tr_peer_info_test.*): 8 WITHDRAWN, 34 active. All 33 distinct source tag ids have an active row. Every active row's locator is the first code line below its tag (multi-site ids use the first site; no stale `parts/` locator remains in an active row). Active categories: compile, replaced-library only. Only active row without a tag: peer_mgr.002 (finding 2).
  - Judgments on not-applied items: R4f-1 #4 (c_void position): not applied, valid (D-044, RULEBOOK.md:63). R4f-1 #6 (enum head tag): not applied, valid (RULEBOOK.md:17 exempts head lines whose Rust is placed later; cosmetic). R4f-3 #11 and #14: COORD-accepted, not re-judged. R4f-4 R13: not valid (finding 1). R4f-4 C3 / DEV 652: not valid as written (finding 3). R4f-2 C2, C3 (D-097(b)) and C4 / R4f-3 C1 (D-097(h), Phase 4 list): accepted. R4f-1 C2: no action.
  - Constants and new code: no new wrong-behaviour found. `static Msec` as `shim::Global` (D-072(2)) gives the same value 500; the `contains_key` + `insert` form is the R4.15 emplace rule; `wrapping_*` cases cannot overflow in practice (R4.18.3 form).

## Evidence

- CI: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2 timeout 1500 bash /w/scripts/ci-inner.sh` → **CI PASSED** (`ci-logs/ci-run-p2w4-4f-final.log`, exit 0). Steps a-f all ran.
- line-check (inside CI, step e): `OK crates/libtransmission/src/peer_mgr.rs (2 sections, 3579 lines)`, `OK crates/libtransmission/src/tests/net_test.rs (1 sections, 977 lines)`, `OK crates/libtransmission/src/tests/tr_peer_info_test.rs (1 sections, 161 lines)`; self-test good.rs passes, altered.rs fails with exit 1.
- count-unsafe (CI step f and standalone run, exit 0): TOTAL unsafe=2213 SAFETY=2203; no MISSING line. peer_mgr.rs 272/266; net_test.rs 17/17; tr_peer_info_test.rs 1/1.
- cargo test --workspace (`ci-logs/cargo-test-p2w4-4f-final.log`, exit 0): **544 passed, 0 failed, 9 ignored** (sum of all `test result` lines). `tests::net_test::NetTest_*` 31 tests; tr_peer_info_test 2 tests.
- pass-compare (`ci-logs/pass-compare-p2w4-4f-final.log`, 36 upstream test files vs `reference/pass-list.txt`): **367 expected / 367 passed / 0 failed / 0 missing**, 7 extra. net-test.cc 31/31; tr-peer-info-test.cc 2/2.
- TEST_F / assertions vs upstream (grep, comments excluded): net-test.cc TEST_F 31 = 31; EXPECT_EQ 60 = 60; EXPECT_TRUE 7 = 7; ASSERT_EQ 2 = 2; ASSERT_TRUE 29 = 29. tr-peer-info-test.cc TEST_F 2 = 2; EXPECT_EQ 2 = 2; EXPECT_TRUE 1 = 1; `static_assert(std::size(Tests) == 25U)` = `const _: () = assert!(Tests.len() == 25)` (tr_peer_info_test.rs:97).
- count-stubs: 5 stub files, 322 forward-stub items (unchanged by RF4f-1/2).
- Not run: Miri (Phase 4); no build of the hung container (D-092: `target/linux`, not touched).

## COORD items

- C-A (D-022, finding 3): rule on DEV 652 and on `stubs/session.rs:82` (session.004): amend D-022 or restore `unimplemented!`.
- C-B: whether 4f stub groups need DEV rows (findings 4-6): repo convention says yes; BF4f added none.
- C-C: Phase 4 Miri list unchanged (D-097(h)): `rebuild_webseeds` `self as *mut` user data; `Wishlist::new(&mut self.wishlist_mediator)`.
