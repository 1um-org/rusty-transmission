# C77: rebase of C61 onto port, round 2

- Base: `port` 781c5593 (D-19008: A75 accepted; ...), from `git rev-parse port`. Previous base 35e0e9e1; port moved by A75 code (BUG-80b, RW-18, RW-15c: peer_mgr.rs, rpc_server.rs, session.rs, tests bug80b_regress, rw15b_regress, rw15c_regress, rw18_regress, tests/mod.rs) plus records and logs.
- Prep: `ci-logs/asan-p4.log` and `ci-logs/miri-p4.log` restored; `ci-logs/gs-C77-rerun.log.rc` committed (f562b498).
- Old head: C61 f562b498 (47 commits). Rebased code-and-record head before this record: 8d83d8d0 (47 commits, same order, none dropped or squashed). Done in `target/wt/C61` only (`git rebase port`); `port` not touched.

## Conflicts (1 file, D-683: both sides' intent kept)

| File | Commit | Resolution |
|---|---|---|
| DECISIONS.md | 59e7426d RW-31a, RW-31b: records | append conflict after D-8300: port's D-19008 kept, C61's D-6710 and D-6720 appended after it; markers removed; diff vs port is additions only (0 lines removed). |

## Silent merges (changed on both sides, no conflict)

crates/libtransmission/src/rpc_server.rs, crates/libtransmission/src/session.rs, docs/audit/PLAN-units-rewrites.md (and DECISIONS.md outside the hunk above). For each, the sorted +/- lines of C61's change (`git diff 35e0e9e1 f562b498`) equal those of `git diff port 8d83d8d0` (same md5), so C61's hunks apply unchanged and port's A75 hunks survive. C61's rpc_server.rs change (isIPAddressWithOptionalPort -> `crate::net::parse_sockaddr_port`) and session.rs change (`udp4_event_`/`udp6_event_` -> `Option<FdWatch>`) do not overlap A75's code; A75's added lines use none of `evutil_*`, `event_unique_ptr`, `udp*_event_` or `timer_ev`.

Tree check: every file that differs between f562b498 and 8d83d8d0 was changed by port since 35e0e9e1; every file that differs between port and 8d83d8d0 was changed by C61. Record files (DECISIONS, DEVIATIONS, UPSTREAM_BUGS, LEDGER, PLAN-units-rewrites): 0 conflict markers; duplicate non-blank lines equal port's (0, 1, 17, 0, pre-existing); added lines contain no duplicates. devcheck: findings 0.

## Test names

`ci-logs/C77-rebase2-testnames.txt` (source scan of crates/ and tools/ `*.rs`, vendor excluded; wider pattern than round 1, so counts differ from round 1's):
`port=1425 old_c61=1442 rebased=1450 missing=0`. 1450 = port 1425 + C61's 25 additions (old_c61 1442 - old base 35e0e9e1 1417). 0 bare names missing vs port or vs old_c61; none on the rebased head that is on neither side. One path move, test present: `sigfd_is_closed_once` (daemon.rs -> daemon_posix.rs, RW-25).

## Cargo.lock and vendor

`git diff f562b498 8d83d8d0 -- Cargo.lock vendor Cargo.toml '*/Cargo.toml'` is empty; port changed no Cargo or vendor file since 35e0e9e1.

## Build, clippy, fmt, module tests

- `scripts/dev.sh` (Linux container): `cargo build --workspace --all-targets` rc 0, `cargo clippy --workspace --all-targets -- -D warnings` (ci-inner.sh line) rc 0, `cargo fmt --all --check` rc 0 (`ci-logs/C77-rebase2-build.log`).
- Module tests (`ci-logs/C77-rebase2-modtests.log`): `cargo test -p libtransmission --lib -- rpc_server:: session:: tests::session_test tests::session_alt_speeds_test tests::timer_test tests::bug80b_regress tests::rw15c_regress tests::rw18_regress tests::rw15b_regress`: rc 0, 83 passed, 0 failed, 2 ignored (TimerTest_DISABLED_*, ignored upstream). Per module: rpc_server 13, session 4, session_test 20, session_alt_speeds_test 6, timer_test 27, bug80b_regress 3, rw15b_regress 8 (of which rw15c_regress 3, nested under rw15b_regress), rw18_regress 2. ci.sh not run (batch gate is the COORD's).
- `git log port..C61 -i --grep='co-authored-by' --format=%h`: empty.
