# RF4f-3 applied: VR4f residuals, D-098 rulings (1)-(4)

Role B review-fix. Input: VR4f (d0e6465 / bfbd697), findings 1-4 and 6 as ruled in D-098. Finding 3 (ruling 1), finding 1 (ruling 2), finding 2 (ruling 3), findings 4-6 (ruling 4). Ruling (5) (finding 7) and (6) (Miri list) need no edit.

## Applied

| Ruling | Finding | File | Change |
|---|---|---|---|
| (1) C-A | 3 | `crates/libtransmission/src/stubs/torrent.rs:54-60` | `CumulativeCount::operator_add_assign` back to `unimplemented!("forward stub: CumulativeCount::operator_add_assign")` (parameter `_n`); tag `peer_mgr.652` removed. |
| (1) | 3 | `DEVIATIONS.md` | `WITHDRAWN peer_mgr.652` line appended (D-022 stands, not amended). |
| (2) | 1 | `crates/libtransmission/src/peer_mgr.rs:5791-5795` | `ComparePeerByLeastActive` is a `const` fn-pointer item initialised with the captureless closure at the same position; `[gap: lambda as fn item]` removed. Call sites unchanged. |
| (3) | 2 | `crates/libtransmission/src/peer_mgr.rs:3942` | `// [deviation: peer_mgr.002]` restored above `tr_peerMgrGetNextRequests`. |
| (3) | 2 | `DEVIATIONS.md` | `CORRECTION peer_mgr.002` text now reads `*const dyn tr_peer__virtual`; DEV 002 locator 3941 to 3942. |
| (4) | 4 | `crates/libtransmission/src/stubs/torrent.rs` | `// [deviation: peer_mgr.653]` above `swarm` (fields), above `CumulativeCount` (stub), above `webseed_count` (impl methods): 3 tags. |
| (4) | 5 | `crates/libtransmission/src/stubs/session.rs` | `// [deviation: peer_mgr.654]` above `top_bandwidth_` and above `uploadSlotsPerTorrent`: 2 tags. |
| (4) | 6 | `crates/libtransmission/src/stubs/announcer.rs` | `// [deviation: peer_mgr.655]` above `TR_ANN_UP` and above `tr_announcerAddBytes`: 2 tags. |
| (4) | 4-6 | `DEVIATIONS.md` | DEV rows `peer_mgr.653` (torrent.rs:25), `.654` (session.rs:23), `.655` (announcer.rs:6), category `compile`. |

Counts: tags added 8 (653 x3, 654 x2, 655 x2, peer_mgr.002 x1); tags removed 2 (peer_mgr.652, the gap tag on `ComparePeerByLeastActive`); DEV rows added 3; WITHDRAWN lines added 1; CORRECTION texts fixed 1; locators fixed 1. Rule-mandated code and `//|`/`//@` lines were not edited.

Not touched (per D-098(1)): `stubs/session.rs` `tr_session::unique_lock` (session.004) and the 4f items outside the rulings.

## Evidence

- Build (D-092): `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2 timeout 1500 bash /w/scripts/ci-inner.sh`, serialised with `<scratchpad>/cargo2.lock` (`lockf -k`), foreground. No other container was touched.
- CI: **CI PASSED** (`ci-logs/ci-run-p2w4-RF4f-3.log`). line-check `OK` for `peer_mgr.rs` (3579 lines), `net_test.rs` (977), `tr_peer_info_test.rs` (161). count-unsafe TOTAL unsafe=2213 SAFETY=2203; peer_mgr.rs 272/266 (unchanged), no MISSING line.
- cargo test: `cargo test --workspace -- --test-threads=1` (`ci-logs/cargo-test-p2w4-RF4f-3.log`): **544 passed, 0 failed, 9 ignored** (sum of `test result` lines).
- pass-compare: `tools/pass-compare/pass_compare.py` over the 36 upstream test files (`ci-logs/pass-compare-p2w4-RF4f-3.log`): **367 expected / 367 passed / 0 failed / 0 missing**, 7 extra. net-test 31/31, tr-peer-info-test 2/2.
- No test failed; ruling (1) needed no revert.
