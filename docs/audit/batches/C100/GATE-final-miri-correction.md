# GATE-final: correction of the Miri failing lines of the four DHT tests (C108-M3)

Source: `ci-logs/C108-M2-step1/` (worker 108-M2, SB, `MIRI_JOBS=3 MIRI_TIMEOUT=900`, code f5608128 = base `4c88ba2f` for `dht_test.rs`, test file unchanged at that point). `GATE-final.md:50` on branch C100-g wrote "dht_test.rs:1078/1082 state file id/nodes differ" for the three DHT tests and "1535" for BUG43a without reading the logs. The lines measured, in the base file `crates/libtransmission/src/tests/dht_test.rs` (line numbers of 4c88ba2f; the file has shifted since, the cfg(miri) edits of da4836ac add lines):

| Test | Failing line(s) | Expectation | Log |
|---|---|---|---|
| DhtTest_loadsStateFromStateFile | 1078 and 1082 | `EXPECT_EQ!(state_file.id_, mock_dht_.id_)` (line 1078) and `EXPECT_EQ!(state_file.nodesString(), actual_nodes_str)` (line 1082): no node was pinged within the 5 s wait (actual_nodes_str empty) | tests__dht_test__DhtTest_loadsStateFromStateFile.txt:117,120 |
| DhtTest_loadsStateFromStateFileExpiredId | 1137 only | `EXPECT_EQ!(state_file.nodesString(), actual_nodes_str)`: same empty list; the id check (`EXPECT_NE`) passed | ...ExpiredId.txt:112 |
| DhtTest_callsPeriodicPeriodically | 1491 | `EXPECT_NEAR!(n_periodic_calls_, baseline + Periods, Periods / 2)`: difference 9.0 (1 call of 10 expected) | ...callsPeriodicPeriodically.txt:123 |
| DhtTest_BUG43a_timersFireAfterOwnerMutCall | 1535 | `EXPECT_TRUE!(n_periodic_calls_ > baseline + 2)` | ...BUG43a_timersFireAfterOwnerMutCall.txt:122 |

So the GATE-final guess was right for loadsStateFromStateFile (1078, 1082), wrong for ExpiredId (1137, not 1078/1082) and not given for callsPeriodicPeriodically (1491). All four are the same Miri-time symptom: too few 40 ms mock ticks of the Rust event loop in the wall-clock wait.

Later (C108-M2 step 2, ci-logs/C108-M2-step2-*): with a 1800 s predicate wait the loadsState tests pass alone in 21 s (SB), but one of them failed after 1816 s / 1831 s in each of the two parallel runs (JOBS=3, host load 17 to 28), nodes list empty; see worker-108-M3-handover.md for the re-runs of M3.
