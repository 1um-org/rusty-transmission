# C84 gate record (COORD 84, track C, D-9090)

Evidence files are in ci-logs/. Load is `uptime` at start and end (1/5/15-minute averages).

## (a) Final head C84f

Code = C84r e8f27a44 + tests/mod.rs module order (D-19035). Port base fc926ba8 (code = 46957d4b).

| Gate | Result | Evidence | Load start / end |
|---|---|---|---|
| fmt | rc 0 on C84f; on e8f27a44 fmt failed on the tests/mod.rs order (finding, fixed in 32905b6a) | C84f-check.log | not recorded |
| devcheck | 0 findings | devcheck-C84-report.txt | not recorded |
| G0 | 1691 pass / 0 fail / 12 ignored vs 1661/0/12 on the base (ci-A85.log); +30 new tests (bug83_regress 4, port02c_net_regress 7, port02c_timer_regress 19); no base test name missing | ci-C84r.log | 13.33 17.33 14.70 / 10.32 16.67 16.77 |
| unsafe | 1823 vs 1799 on the base: production 1264 (+1, timer_ev.rs 8 -> 9), tests 559 (+23, port02c_timer_regress.rs) | unsafe-C84r.log | not recorded |
| full ASan | rc 0, 180 groups vs 177 on the base, 3 new groups | asan-C84r-full.log | 11.51 16.27 15.73 / 24.57 22.22 18.39 |
| GPe | identical to difftest-peer-A85.log | gpe-C84r.log | 17.68 20.64 18.00 / 8.29 14.44 15.91 |
| GRPC | 2944 / 2690 / 254 / 29, identical to rpc-diff-A85.log | grpc-C84r.log | 13.43 16.40 16.66 / 3.58 6.07 9.89 |
| GS | 52/52 PASS | gs-C84r-summary.log | 6.60 13.55 15.55 / 14.28 15.45 11.10 |
| hang loops (rw10, rw13a) | serial 60, parallel 30, hangs 0, failures 0 | hang-C84r-rw10-rw13a.log | 11.63 14.77 10.95 / 2.23 2.47 2.83 |

## (b) Old head C84 3378ff67 on 25902279 (extra evidence)

| Gate | Result | Evidence | Load start / end |
|---|---|---|---|
| G0 | 1675 / 0 / 12; devcheck finding timer_ev.006 (anchor), fixed by 91b20ebb | ci-C84.log | 19.76 33.73 32.74 / 16.64 20.96 25.46 |
| full ASan | rc 0, 178 groups | asan-C84-full.log | 16.80 22.38 27.60 / 17.70 21.32 25.63 |
| GPe | identical to A82 | gpe-C84.log | 16.03 20.76 25.36 / 16.23 16.94 22.30 |
| GL | addr and dht identical. Not re-run on the rebased head: A85 changed none of its inputs | gl-C84.log | 12.75 17.61 23.42 / 16.90 17.06 22.28 |
| GRPC | identical. Started at load 25.84 without the 30-minute wait: rule slip | grpc-C84.log | 25.84 18.99 22.88 / 5.18 7.09 13.39 |
| GS | 52/52 PASS | gs-C84-summary.log | 22.89 18.99 22.64 / 15.44 18.94 14.83 |
| hang loops (rw10, rw13a) | 0 hangs, 0 failures | hang-C84-rw10-rw13a.log | 5.79 7.11 13.26 / 12.55 16.85 15.91 |

## Findings

- fmt order: on e8f27a44 `cargo fmt --check` failed on the module order in tests/mod.rs (rebase merge order). Fixed in 32905b6a, no behaviour change (D-19035).
- devcheck anchor: on the old head devcheck reported timer_ev.006 (an anchor). Fixed by 91b20ebb.
- many_events bridge finding: fixed in PORT-02c (D-9006).
- HK-22b V66 occurrence: not proven. The mechanism is shown (D-9003).

## Denied commands (word for word, none retried)

- Gate runner 1 (D-19031): `M=/Users/amartins/Desktop/1um/rusty-transmission; G=$M/target/wt/C84-gate; cp -cR $M/upstream/. $G/upstream/ && ls -la $G/upstream/.git`
- Runner A: a mistyped `rm -rf /dev/null` in a compound command.
- Runner B, a lock-take loop: `for i in 1 2; do mkdir $M/target/heavyC1.lock 2>/dev/null && mkdir $M/target/gpe2.lock 2>/dev/null && { echo locks; break; }; rmdir $M/target/heavyC1.lock 2>/dev/null; sleep 40; done`
