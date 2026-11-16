# P6 I3: swarm route check (u7-transport-mixed, u7-lpd-ref-to-rs, u7-lpd-rs-to-ref)

Question: did three swarm scenarios that FAILED in I3 fail because of a Phase 6 regression, or because of the test environment?

Hypothesis: `scripts/swarm.sh` auto-route (line 61) only enables `SWARM_ROUTE=1` for names starting with `tracker-smoke`, `utp`, `udp`, `dht` or `lpd`. The `u7-*` names do not match, so the I3 runs had `udp-route=0`. Without the dead-end route libtransmission has no source address and drops all UDP. Passing Phase 4 runs had `udp-route=1`.

## Builds

| label | git | release daemon | log suffix |
|---|---|---|---|
| I3 | 2f61b5a / 02899aa / 7994445 (per log header) | built 12:18, before the I3 commits | `-p6-I3` |
| HEAD | 65cd4eb | rebuilt 13:33 (`scripts/dev.sh cargo build --release -p daemon -p utils`) | `-p6-route1` |
| baseline | 31c323b (`port-1to1-baseline`, worktree `target/wt/p6-bl`, removed afterwards) | built 13:41 in Docker | `-p6-bl-route1` |

Baseline with `SWARM_ROUTE=0` was not run, because HEAD with `SWARM_ROUTE=1` passed all three scenarios.

## Results

| scenario | I3 route=0 | HEAD route=1 | baseline route=1 |
|---|---|---|---|
| u7-transport-mixed | FAIL, rounds=18 passed=10 (duration 365.9s) | PASS, rounds=18 passed=18 (248.9s) | PASS, rounds=18 passed=18 (210.0s) |
| u7-lpd-ref-to-rs | FAIL, rounds=1 passed=0 (400.7s) | PASS, rounds=1 passed=1 (72.3s) | PASS, rounds=1 passed=1 (72.2s) |
| u7-lpd-rs-to-ref | FAIL, rounds=1 passed=0 (400.6s) | PASS, rounds=1 passed=1 (72.3s) | PASS, rounds=1 passed=1 (72.2s) |

Log paths:
- I3: `ci-logs/swarm-p4-u7-transport-mixed-p6-I3.log`, `ci-logs/swarm-p4-u7-lpd-ref-to-rs-p6-I3.log`, `ci-logs/swarm-p4-u7-lpd-rs-to-ref-p6-I3.log`
- HEAD: `ci-logs/swarm-p4-u7-transport-mixed-p6-route1.log`, `ci-logs/swarm-p4-u7-lpd-ref-to-rs-p6-route1.log`, `ci-logs/swarm-p4-u7-lpd-rs-to-ref-p6-route1.log`
- baseline: `ci-logs/swarm-p4-u7-transport-mixed-p6-bl-route1.log`, `ci-logs/swarm-p4-u7-lpd-ref-to-rs-p6-bl-route1.log`, `ci-logs/swarm-p4-u7-lpd-rs-to-ref-p6-bl-route1.log`

## Failure reasons (I3, route=0)

- u7-transport-mixed: 8 of 18 rounds failed. Two kinds of failure appear:
  - `round completed: SwarmError: deadline 90s exceeded` for `rs1>ref1` and `ref2>rs2` (utp/utp, both/utp, both/both). The stalled daemon showed 0 bytes, 0 valid pieces and 0 peers.
  - `transport is utp (reference behaviour for this pair): is_utp=False`, on the same pairs, where a uTP connection was expected.
- u7-lpd-ref-to-rs: `deadline 400s exceeded`. `rs1` had 0 bytes and 0 peers. The LPD check is multicast UDP, so it cannot pass without a UDP route.
- u7-lpd-rs-to-ref: `deadline 400s exceeded`. `ref1` had 0 bytes and 0 peers.

Route evidence: each I3 log has 0 `default route via` lines, because `docker/swarm/daemon-entry.sh` line 10 installs the route only when `SWARM_ROUTE=1`. The HEAD route=1 log has 4 such lines.

## Verdict

**Environment (udp-route=0 in the I3 run), not a Phase 6 regression.**

- The same scenarios pass at HEAD and at the baseline with `SWARM_ROUTE=1`, so no Phase 6 code change breaks them.
- The I3 failures are the signature of missing UDP: LPD and uTP scenarios fail with zero progress, and the logs show no route installed.
- The soak project `soaklong` was running during the I3 runs and during these runs. The HEAD and baseline runs passed under the same conditions, so soak interference is not supported as a cause.

Caveats:
- The I3 logs are labelled with git commits 2f61b5a, 02899aa and 7994445, but the release daemon used then was built at 12:18. That binary is not the HEAD build. The verdict does not depend on it, because the route=1 runs pass on both HEAD and baseline.
- The HEAD route=0 failure was not reproduced directly. The route cause is inferred from the I3 headers and the missing route line, not from a route=0 rerun.

Follow-up (not done here, `scripts/` is out of scope): the auto-route case in `scripts/swarm.sh` line 61 should also match `u7-*` scenarios that need UDP, or the I3 run should be launched with `SWARM_ROUTE=1`.
