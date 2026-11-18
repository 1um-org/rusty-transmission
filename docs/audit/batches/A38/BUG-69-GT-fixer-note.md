# BUG-69 GT fixer note (A38-GT)

Changes (crates/libtransmission/src/):
- tests/getopt_test.rs runTest: static OPTIND_LOCK held for the whole body (serialises tr_optind users). tr_getopt.rs unchanged. New test bug69_concurrent_getopt_runs_do_not_share_optind.
- shim/gtest.rs: helper_thread_failure_fails_the_test now uses owned `spawn` (its raw std::thread::spawn failure went to the global HELPER_FAILURES pool and was stolen by any concurrently finishing test, and stole into others). New test helper_failures_do_not_cross_concurrent_tests. global_state_lock unchanged.
- announce_list.rs add__2: leaf `intern_lock()` around the announce and scrape interning. Root cause is tr_quark_new (quark.rs) check-then-push: ret = base+len, push later, so concurrent interners get each other's quark (a tracker's announce read back as another thread's scrape URL). New test announce_list_test.rs bug69_concurrent_add_keeps_announce_urls.

DEFERRED: quark.rs:tr_quark_new (~3030): do lookup, len, push under one my_runtime lock acquisition (also tr_quark_lookup: one guard). Needed for races between announce_list and other interners; owned by track B.

Tests: before (fixes reverted) gr-A38-BUG-69-GT-before.log: helper_failures_do_not_cross_concurrent_tests and bug69_concurrent_add_keeps_announce_urls FAIL in 3/3 runs, getopt stress FAIL. After: gr-A38-BUG-69-GT-after.log: 72 passed 0 failed x3 (getopt_test gtest announce_list_test bug69 helper_).
Unsafe: TOTAL 3442 before/after; announce_list 4/4, gtest 1/1, tests 0/0, 26/26.
Gates: fmt, clippy -D warnings, line-check (announce_list, tr_getopt), devcheck 0 findings.
No behaviour change in production except a leaf lock in announce_list add; no DEV rows.
