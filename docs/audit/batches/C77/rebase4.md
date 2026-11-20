# C77: rebase of C61 onto port, round 4

- Base: `port` 14f52d22 (D-19022: A78 with A78P accepted; C61 round 4; A82 next), from `git rev-parse port` = 14f52d22f799e129f988c5e92046f41bc5719fc2 (later than e5ff324c). Previous base 85de65ce; port moved by B79 (announcer.rs, announcer_udp.rs, log.rs, announcer_udp_test.rs, announcer_test.rs, rw20c/uns17a regress), A78 + A78P (peer_mgr.rs, rpcimpl.rs, utils.rs, port_forwarding_natpmp.rs, tests/mod.rs, rw15b/rw15d/rw22/uns18/bug85/p02b regress, peer_mgr_wishlist_test.rs) plus records, docs, handover and ci-logs.
- Check first: `target/wt/C61/upstream/.git` does not exist (D-19009).
- Prep: `ci-logs/asan-p4.log` restored; no untracked C77 logs (no leftover-logs commit).
- Old head: C61 84c51860 (64 commits on 85de65ce). Rebased head: 43786e63 (64 commits, same order, none dropped or squashed). Code head (last commit touching crates/, tools/, scripts/, tests/, Cargo or vendor): fba1b779 (round-3 8eb6f6d2 rebased); the 6 commits after it are records and logs only. Done in `target/wt/C61` only (`git rebase port`); `port` not touched.

## Conflicts (1 file, D-683: both sides' intent kept)

| File | Commit | Resolution |
|---|---|---|
| DECISIONS.md | f7e1d670 RW-31a, RW-31b: records | append conflict after D-19014: port's D-8440, D-8445..D-8447, D-8491, D-19015..D-19021, D-8600, D-8490, D-19022 kept, C61's D-6710 and D-6720 appended after them; 3 marker lines removed, nothing else changed; `git diff port 43786e63 -- DECISIONS.md` removes 0 lines. Mechanical. |

## Silent merges (changed on both sides, no conflict)

Code: none. The files changed both by port since 85de65ce and by C61 are only records: DECISIONS.md (above), DEVIATIONS.md, LEDGER.csv, UPSTREAM_BUGS.md, docs/audit/PLAN-units-rewrites.md (auto-merged appends). For DEVIATIONS.md and LEDGER.csv the +/- lines of `git diff port 43786e63` equal those of `git diff 85de65ce 84c51860` (C61's own row edits, nothing of port's removed); UPSTREAM_BUGS.md and PLAN-units-rewrites.md remove 0 lines against port.

Port did not change session.rs or torrent.rs since 85de65ce (the B79 session lines named in the brief were already on 85de65ce or are in announcer files); C61 touches none of port's changed code files.

Tree check: every file that differs between 84c51860 and 43786e63 was changed by port since 85de65ce; every file that differs between port and 43786e63 was changed by C61. So every C61 file on the rebased head equals port's version plus C61's original hunks, byte for byte; no C61 file needed more than a mechanical resolution.

Explicit (OWNER gate choice): session.rs no; rpc_server.rs no; peer_io.rs no (not touched by either side since 85de65ce); Cargo files no (Cargo.toml, */Cargo.toml, Cargo.lock unchanged by port). Only DECISIONS.md needed a resolution, and it was a mechanical append.

Records: 0 conflict markers in DECISIONS, DEVIATIONS, UPSTREAM_BUGS, LEDGER, PLAN-units-rewrites; duplicate non-blank lines equal port's (0, 1, 18, 0, 1, pre-existing); no duplicate D-number. devcheck `python3 -I tools/devcheck/devcheck.py .`: findings 0 (1809 DEV rows, 289 withdrawn, 1520 active).

## Cargo.lock and vendor

Port changed no Cargo or vendor file since 85de65ce, so nothing was regenerated. Cargo.lock blob a9b366d7 and vendor tree aa00e604 are identical on 84c51860 and 43786e63; `git diff 84c51860 43786e63 -- Cargo.lock vendor Cargo.toml '*/Cargo.toml'` is empty (mio stays 1.2.5).

## Test names

`ci-logs/C77-rebase4-testnames.txt`: `port=1443 old_c61=1442 rebased=1468 missing=0`. 1468 = port 1443 + C61's 25 additions (old_c61 1442 - old base 85de65ce 1417). 0 bare names missing vs port or vs old_c61 (multiset); none on the rebased head that is on neither side. One path move, test present: `sigfd_is_closed_once` (daemon.rs -> daemon_posix.rs, RW-25). Scanner: round 3's script was not kept; the new one scans line-start `#[test]`/`#[tokio::test]` fns (skipping `fn [<..>]` macro templates and `//` lines) and TEST!/TEST_F!/TEST_P! calls. On 85de65ce it counts 1417 against round 3's 1420; the 3 extra of round 3 are comment matches (shim/gtest.rs `Prefix_Suite_name_index`, run_transmission_show.rs `is`/`named`), not tests.

## Build, clippy, fmt, module tests (on 43786e63's tree; code identical to fba1b779)

- `scripts/dev.sh` (Linux container): `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings` (ci-inner.sh line), `cargo fmt --all --check`: rc 0 (`ci-logs/C77-rebase4-build.log`, `.rc`). Load 18.6 at start.
- Module tests (`ci-logs/C77-rebase4-modtests.log`, rc 0). No code module conflicted or merged silently, so the set is the named one:
  - `cargo test -p libtransmission --lib -- tests::timer_test tests::announcer_udp_test`: 44 passed, 0 failed, 2 ignored (TimerTest_DISABLED_*, ignored upstream); timer_test 27 + 2 ignored, announcer_udp_test 17.
  - `cargo test -p daemon`: 16 passed, 0 failed (5 + 2 + 7 + 2 over its binaries).
  - ci.sh not run (batch gate is the COORD's).
- `git log port..C61 -i --grep='co-authored-by' --format=%h`: empty.
- Heavy slot `target/heavyC2.lock` taken and released. Build directory `target/wt/C61/target` kept for the COORD's gate on this worktree.
