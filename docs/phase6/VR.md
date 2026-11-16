# Phase 6 VR: verification (Z5 exit)

Verification of `port` at 9aaf6a4 (source-identical at 084554e: no change under `crates/`, `tools/`, `scripts/`, `upstream`).

## VR-1

Worker VR-1, main tree, serial, each script under `perl -e 'alarm shift; exec @ARGV'`. Logs `ci-logs/<name>-p6-VR.log`. Nothing pushed, `scripts/` and `docs/upstream-watch/` not edited, no soak or miri/asan directories touched. Tracked `ci-logs/*-p4*` files were rewritten by the scripts and are left unstaged (not part of this commit).

| Check | Result | Key numbers | Log |
|---|---|---|---|
| `scripts/ci.sh` (alarm 5400) | PASS, rc 0, `CI PASSED` | tests 836 passed / 0 failed / 14 ignored (sum of 60 `test result` lines; I4 expected 836/0/14). count-unsafe TOTAL unsafe=3830 SAFETY=3820, no MISSING lines. fmt, build, clippy, line-check passed inside the gate. | `ci-logs/ci-p6-VR.log` |
| devcheck (`python3 -I tools/devcheck/devcheck.py <main tree>`) | PASS | `checked 1483 DEV rows, 164 WITHDRAWN, active 1319, findings 0` | `ci-logs/devcheck-p6-VR.log` |
| release build (`scripts/dev.sh cargo build --release -p daemon -p utils`, alarm 1800) | PASS, rc 0 | `target/linux/release/transmission-daemon` rebuilt | `ci-logs/build-release-p6-VR.log` |
| `scripts/difftest-parsers.sh` (alarm 1800) | PASS, rc 0 (script), but metainfo differs from I3 | benc 0/2531, magnet 0/2492 differ. json 12/2590 vs stock reference (8 reference crashes, 3 classes), 8/2590 with `-ffp-contract=off` (1 class), as in I3. **metainfo 49/2579 differ** vs stock (15 classes; I3 had 0/2579). Rust debug vs release: json 15, metainfo 23. See note 1. | `ci-logs/difftest-parsers-p6-VR.log` |
| `scripts/difftest-lib.sh` (alarm 3600) | PASS, rc 0 | 31212 driver-mode cases in 14 modes, 0 differ, 0 unclassified. show 442/442, create 20/20, edit 21/21 agree. remote 580 runs: 577 agree, 3 differ, all class A-low `list-tie-order` (accepted, U9c). | `ci-logs/difftest-lib-p6-VR.log` |
| `scripts/difftest-peer.sh` (alarm 3600) | PASS, rc 0 | 21455 inputs over 8 modes, 0 differ, 0 crash/hang | `ci-logs/difftest-peer-p6-VR.log` |
| `scripts/rpc-diff.sh` (4 batches of 12/10/11/6 groups, then `report`, alarm 900 each) | PASS, rc 0 | 2944 requests, 2925 identical, 19 differ, 3 distinct kinds. Same 19 as I2/I3: body-text 9 (`d163-torrent-1e{57,100,308}-stop/-close`, UB-rpc-402); transport 8 (`protocol.0086`/`.0092` batch-empty, UB-rpc-401, 2; `hang-alt_speed_time_end-1`/`-60`, UB-rpc-400, 6); value 2 (`malformed.0029`/`.0042`, known from Phase 4 U3 6.1). `docs/phase6/uf.md` lists no rpc-diff differences. **Unexpected: none.** | `ci-logs/rpc-diff-p6-VR-b{1,2,3,4}.log`, `ci-logs/rpc-diff-report-p6-VR.log` (report: `ci-logs/rpc-diff-p4.log`) |
| `scripts/disk-compat.sh all` (alarm 1800) | PASS, rc 0 | 18 scenario runs rc 0; 0 failed view calls in every stage. 57 file pairs and 42 view values differ, as in I1b and I3. Stdout identical to `ci-logs/disk-compat-p6-I1b.log` after stripping timestamps. | `ci-logs/disk-compat-p6-VR.log` |

### Notes

1. **difftest-parsers metainfo (49 differing records).** All 49 inputs in the differing records carry a `piece length` outside `1..=u32::MAX` (checked on the corpus files in `target/difftest/corpus/metainfo`). This is the U-F fix (`torrent_metainfo.013`, `docs/phase6/uf.md`), which is in `port` since I4 and explains why I3's 0/2579 no longer holds. Breakdown: 11 records are C++ OK / Rust ERR (the case `docs/phase6/uf.md` describes). The other 38 are ERR on both sides with a different error text or code, because the Rust port now rejects the bad piece length first with `invalid 'piece length': N`. The uf.md text predicted only the first kind, so the count is wider than documented. Not classed as unexpected here, but it should be recorded against `torrent_metainfo.013` for the integrator.
2. The corpus has no magnet with `ws=` webseeds, so the expected `torrent_magnet.108` (url-list) difference is not exercised: magnet 0/2492 differ.
3. The rpc-diff report rewrote `ci-logs/rpc-diff-p4.log` and `rpc-diff-p4-results.json` (script behaviour, tracked files, not committed).

### Unexpected differences

- rpc-diff: none.
- difftest-parsers metainfo: not unexpected (U-F family), but wider than uf.md describes (note 1).
