# BUG-54 rest: repeatable Docker test of case (d) (A85, worker 83-3)

Case (d) of docs/phase6/shutdown-timing.md: a seeding daemon whose tracker accepts connections and never answers (docker pause)
when `session_close` arrives. The fix (session.601, `WebMediator::now()` reads the wall clock, session.rs:4442, D-3212) should make the
close return at the 10 s web deadline instead of the 15 s `tr_sessionClose` deadline.

## How to run
`tools/bug54/run.sh [rust|ref]` (default rust). Compose project `swa`, containers `A85-B54-{tracker,daemon,driver}`, internal network,
volumes `swa_cfg`, `swa_dl`; everything is removed on exit (trap). Images used read-only: `rusty-transmission/transmission:latest`
(Rust daemon, entrypoint overridden), `rusty-transmission/reference:4.1.4` (tracker `tools/swarm/tracker.py`, driver with python3 and
transmission-create). Steps: start; dead-end default route (`tools/swarm/addroute.py`); driver makes an 8 MiB torrent, adds it, waits for
status seeding and a `started` announce at the tracker; `docker pause` the tracker; `session_close` RPC; time to `docker wait` return.
Exit 0 PASS, 1 FAIL. Takes about 30 s plus the close. Override the bound with `BUG54_BOUND`.

## Bound and why
PASS if time-to-exit < 13 s. Fixed code is the 10 s web deadline + about 0.8 s RPC close/teardown + up to 1 s curl wait granularity
(+ about 0.3 s host timing overhead) = 10.4 to 11.3 s measured. Unfixed is the full 15 s deadline + 0.8 s = about 16 s (shutdown-timing.md (d)).
13 s sits between the two with about 1.7 s margin on the fixed side and about 2.7 s on the unfixed side.

## Results (base 7671ec2e, image built Nov 20 07:36, includes the fix; log ci-logs/docker-A85-BUG54-d.log)
| Run | Close time | Verdict |
|---|---|---|
| Rust | 10.36 s | PASS |
| Rust | 11.31 s | PASS |
| C++ 4.1.4 reference (pre-fix behaviour, same defect) | 15.88 s, 15.73 s | FAIL (expected) |

The reference image is the cheap pre-fix comparison: it has the original defect, so it shows the test discriminates. No pre-fix Rust image was built.
Note: the daemon runs as root in the container (volumes are root-owned); the host timing includes about 0.3 s of docker exec/wait overhead.

## Record row proposals (not written)
- DECISIONS: D-8810: BUG-54 case (d) is now a repeatable Docker test `tools/bug54/run.sh` (bound 13 s); Rust 10.4 and 11.3 s PASS, C++ 4.1.4 15.7/15.9 s FAIL.
- LEDGER/unit BUG-54 rest: evidence `ci-logs/docker-A85-BUG54-d.log`, note this file.
- No DEVIATIONS or UPSTREAM_BUGS change (UB-session-553 already covers the upstream defect).
