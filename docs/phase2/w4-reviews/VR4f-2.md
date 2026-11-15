# VR4f-2 verification: RF4f-3 (98bef06) applied D-098 (1)-(4), and final sub-wave 4f evidence

Verifier: VR4f-2 (role R, read-only except this report and the logs). Diff reviewed: `git show 98bef06` (parent 9420972). Rulings: D-098 (1)-(6), D-022, D-092, D-096. Previous: VR4f.md (d0e6465 / bfbd697). Fix report: RF4f-3-applied.md.

## Verdicts

| File | Verdict | wrong-behaviour / rule-violation / cosmetic |
|---|---|---|
| crates/libtransmission/src/peer_mgr.rs | **REJECT** (bookkeeping only; code correct) | 0 / 1 / 0 |
| crates/libtransmission/src/stubs/torrent.rs | **SIGN-OFF** (RF4f-3 hunks correct) | 0 / 0 / 1 (pre-existing, not RF4f-3) |
| crates/libtransmission/src/stubs/session.rs (RF4f-3 hunks) | **SIGN-OFF** | 0 / 0 / 0 |
| crates/libtransmission/src/stubs/announcer.rs (RF4f-3 hunks) | **SIGN-OFF** | 0 / 0 / 0 |
| DEVIATIONS.md (002, 652 withdrawn, 653-655) | **SIGN-OFF** for these rows; the locator slip in finding 1 is in the same file | see finding 1 |

The peer_mgr.rs REJECT is one bookkeeping slip introduced by RF4f-3: the restored `peer_mgr.002` tag (+1 line) moved four DEV locators one line below their code. The fix is four DEVIATIONS.md locator values; no code change is needed. RF4f-3 is otherwise correct.

## Findings

### crates/libtransmission/src/peer_mgr.rs (and DEVIATIONS.md)

1. `DEVIATIONS.md:808` (`DEV peer_mgr.200`, locator `4451`), `:830` (`peer_mgr.502`, `4004`), `:831` (`peer_mgr.503`, `4896`), `:849` (`peer_mgr.603`, `5129`) — §8 locator convention (VR4f Checks: the locator is the first code line below its tag) — the four locators are now the tag lines, not the code lines. At 9420972 each locator was the code line; RF4f-3 inserted one line at `peer_mgr.rs:3941` (`// [deviation: peer_mgr.002]`), so the code moved down by one (now `peer_mgr.rs:4452`, `4005`, `4897`, `5130`) and the rows did not follow. RF4f-3 claims "locators fixed 1" and did not re-check these rows. Fix: set the four locators to `4452`, `4005`, `4897`, `5130`. Severity: rule-violation (low, bookkeeping; no code effect).

Checked and conforming in peer_mgr.rs (RF4f-3 hunks):
- `peer_mgr.rs:3941-3942`: `// [deviation: peer_mgr.002]` sits directly above `pub fn tr_peerMgrGetNextRequests` (after the `//|` lines, as other tags). `DEV peer_mgr.002` locator `3942` is that code line. The CORRECTION text (`DEVIATIONS.md:747`, `*const dyn tr_peer__virtual`) matches the code. D-098(3) satisfied.
- `peer_mgr.rs:5790-5797`: `ComparePeerByLeastActive` is now `const ComparePeerByLeastActive: fn(&shim::SharedPtr<dyn tr_peerMsgs__virtual>, &shim::SharedPtr<dyn tr_peerMsgs__virtual>) -> bool = |a, b| { … };` at the position of the C++ `constexpr auto` (`//| {` before it, `//| };` after the body). The gap tag is gone, the body is unchanged, and the call sites (`:5878`, `:5883`, `:5885`) are unchanged. D-098(2) satisfied. The namespace-scope form has no DEV row, as D-098(2) specifies ("no gap tag").
- `DEV peer_mgr.650` (`:5800`) and `peer_mgr.651` (`:6220`) still match their code lines: the net shift below the ComparePeer hunk is zero (+1 at 3941, -1 at 5789).
- `[deviation: peer_mgr.652]` is absent from all of `crates/`. `DEVIATIONS.md:854` keeps the old `DEV peer_mgr.652` row and `:856` appends `WITHDRAWN peer_mgr.652`. This is the existing pattern for withdrawn rows (`DEV peer_mgr.350/.351` at `:821-822` with `WITHDRAWN` at `:836-837`), so it is accepted; the withdrawn line is the status. D-098(1) satisfied.

### crates/libtransmission/src/stubs/torrent.rs

No new finding. RF4f-3 hunks:
- `:24` `[deviation: peer_mgr.653]` above `pub swarm` (`DEV peer_mgr.653` locator `25`, the first code line). The row's field range `swarm` to `bytes_uploaded_` (`:25-50`) is covered.
- `:54` tag above `#[derive(Default)] pub struct CumulativeCount`. `:59-61` `operator_add_assign(&mut self, _n: u64)` with `unimplemented!("forward stub: CumulativeCount::operator_add_assign")`, the same signature and the D-022 form. The former real body and its tag are gone. D-098(1) satisfied.
- `:76` tag above `webseed_count`, the first member after `unique_lock` (`:71-75`, `peer_mgr.601`). Covers the impl members from `webseed_count` onward. D-098(4) satisfied.
- Verdict SIGN-OFF for the 4f content. The VR4f finding 3 (D-022, DEV 652 real body) and finding 4 (4f stub group untagged) are both closed.

Cosmetic, pre-existing, not RF4f-3 (COORD follow-up): the `DEV torrent.001`-`torrent.005` locators (`DEVIATIONS.md`, rows with `stubs/torrent.rs` 334, 406, 406, 419, 21) do not match their tags' first code lines. The same mismatches exist at 9420972, and RF4f-3 did not touch those rows. VR4f did not check them. Confirm and fix in a later pass.

### crates/libtransmission/src/stubs/session.rs (RF4f-3 hunks)

- `:22` `[deviation: peer_mgr.654]` above `pub top_bandwidth_` (`DEV peer_mgr.654` locator `23`).
- `:736` tag above `uploadSlotsPerTorrent` (the first method of the 4f impl block).
- `unique_lock` (session.004, `:82`) untouched, as D-098(1) requires.
- SIGN-OFF. Same pre-existing locator note as torrent.rs for `DEV session.001`/`.003`-`.005` (not RF4f-3).

### crates/libtransmission/src/stubs/announcer.rs (RF4f-3 hunks)

- `:5` tag above `TR_ANN_UP`, `:10` tag above `tr_announcerAddBytes`. `DEV peer_mgr.655` locator `6` is the `TR_ANN_UP` line. Both bodies `unimplemented!`.
- SIGN-OFF.

## Scope of RF4f-3 (git show 98bef06)

Nine files: `DEVIATIONS.md` (8 lines), `crates/libtransmission/src/peer_mgr.rs` (2 hunks: the 3941 tag, the ComparePeerByLeastActive form), `stubs/torrent.rs` (4 hunks: tags at 24, 54, 76; the CumulativeCount body), `stubs/session.rs` (2 tags), `stubs/announcer.rs` (2 tags), the report, and three logs. Nothing else in `crates/` changed. Code changes are only the RF4f-3 items above.

## Evidence (D-092: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2`, serialised with `<scratchpad>/cargo2.lock` via `lockf -k`, foreground, `timeout 1500` inside the container; no other container touched)

- CI: `ci-logs/ci-run-p2w4-4f-final2.log`: **CI PASSED** (steps a-f ran; exit 0). line-check (step e) OK for `peer_mgr.rs` (2 sections, 3579 lines), `tests/net_test.rs` (977), `tests/tr_peer_info_test.rs` (161); self-test good.rs OK, altered.rs exit 1. count-unsafe (step f): TOTAL unsafe=2213 SAFETY=2203, no MISSING.
- cargo test: `ci-logs/cargo-test-p2w4-4f-final2.log` (`cargo test --workspace -- --test-threads=1`, exit 0): **544 passed, 0 failed, 9 ignored** (47 `test result` lines summed). The CI run's own test step also totals 544/0/9.
- pass-compare: `ci-logs/pass-compare-p2w4-4f-final2.log` (`tools/pass-compare/pass_compare.py --cargo-log` over the same 36 upstream files as RF4f-3, `reference/pass-list.txt`): **367 expected / 367 passed / 0 failed / 0 missing**, 7 extra. net-test 31/31, tr-peer-info-test 2/2. Row-for-row identical to `ci-logs/pass-compare-p2w4-RF4f-3.log`.
- count-unsafe (host run, exit 0): TOTAL unsafe=2213 SAFETY=2203, MISSING 0. peer_mgr.rs 272/266, net_test.rs 17/17, tr_peer_info_test.rs 1/1.
- count-stubs (host run): 5 stub files, **323** forward-stub items. Base 9420972 has 322; the +1 is `CumulativeCount::operator_add_assign`'s `unimplemented!` restored by D-098(1). The 322 in D-098 and VR4f is superseded by 323.
- line-check (host binary `target/host/debug/line-check`, `ci-logs/line-check-p2w4-4f-final2.log`, committed as extra evidence): `OK crates/libtransmission/src/peer_mgr.rs (2 sections, 3579 lines)`, `OK crates/libtransmission/src/tests/net_test.rs (1 sections, 977 lines)`, `OK crates/libtransmission/src/tests/tr_peer_info_test.rs (1 sections, 161 lines)`. (The task named `tests/net_test.rs` and `tests/tr_peer_info_test.rs`; the real paths are under `src/tests/`.)
- Tag/locator cross-check (script in `scratchpad/VR4f-2/tagcheck.py`, heuristic): 708 ids. At 9420972: 11 flags (peer_mgr.002 untagged; session.001-.005; torrent.001-.005). At 98bef06: 13 flags: 002 cleared; session.002 no longer flagged (its site shifted); four new peer_mgr locator flags (200, 502, 503, 603) = finding 1; session.001, .003-.005 and torrent.001-.005 unchanged (cosmetic note above).

## COORD items

- Finding 1 needs a DEVIATIONS.md locator edit (four values) before 4f is closed. No code change.
- Pre-existing torrent.001-.005 and session.001/.003-.005 locator mismatches (see above): not 4f scope, cosmetic, for a later bookkeeping pass.
- Not run: Miri (Phase 4 list, D-097(h), unchanged per D-098(6)).
