# HK-49: rw20c_regress failure under the full ASan gate (OWNER D-19077)

Finding: full ASan gate on 31b468224, tests::rw20c_regress passed 8/9. Four messages from the failing test (the connect-wait
checks). Kept log: target/wt/C115/ci-logs/asan-fail-tests__rw20c_regress-20261125T102843Z.txt.

Cause: the process-global tr_time was moved +100 by the sibling mover (rw20c_regress.rs:194, the udp timeout test) after the
victim's connect was stamped and before rw20c_wait_connect read the datagram. The tests share one process and the clock.

Evidence:
- demo (C117-H49-demo, ec1aaaa2a): jump placed before the stamp gives only :405, 2/5 (hk49-demo.log).
- E1 forcing (C117-H49-e1, ddb620f51, log commit 9d7130724): 20/20 exactly the 4 messages (hk49-e1-head.log).
- E1 on port (C117-H49-e1-port, e4ac99632, log 84ad84c2b): 20/20 the same: the race is older than C115 (hk49-e1-port.log).

Victim list (9 tests in the group): movers rw20c_udp_timeout_completes_inside_upkeep and rw20c_udp_scrape_timeout_inside_upkeep
(already hold global_state_lock); victims rw20c_upkeep_flushes_stops_before_walk and rw20c_reset_between_request_and_completion
(run upkeep); rw20c_completion_order_across_responses locked as a cheap extra (stamps times); the other 4 call no upkeep.

Fix: `let _global = global_state_lock();` as first line of the three tests. No assertion changed, no test removed (D-697).

Open note: tests outside rw20c in the same process mostly do not hold global_state_lock (clearest: rw20b_regress.rs,
bug102_regress.rs, bug109_regress.rs, bug38b_regress.rs, bug40_regress.rs; not verified per test; rw18, rw19c, rw19c_wave2,
uns07r, uns17a only in some tests) and are exposed to the +100 window. No wider change now (OWNER D-19077).
