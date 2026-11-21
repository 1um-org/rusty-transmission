# C90 gate (COORD 93, worker 93-23)

Gated head: e0d5c7b0 (branch C90g: RW-31d phase 1 + BUG-90) over track B's gated head 84258eeb (B94-gate, code acc52bfc). fmt rc 0, devcheck rc 0, count-unsafe 1812 before the gate. Gate worktree target/wt/C90-gate, one heavy job at a time (slot heavyC2). Load lines: ci-logs/C90g-load.txt. Disk free before every run 45 to 55 GiB.

| Gate item | Result | Log | Load (1 min) start/end |
|---|---|---|---|
| G0 | rc 0, CI PASSED, 2132 passed / 0 failed / 13 ignored summed over all `test result:` lines; base B94 1971/0/12: +161 passed (156 rw31d + 5 bug90), +1 ignored (W22), 0 failed. test-names --base B94 --new C90g: base=1983 new=2145 missing=0, 3 NOT-OK unresolved (shim write_tests x2, SessionTest_honorsSettings) identical class to earlier gates | ci-logs/ci-C90g.log, ci-logs/ci-C90g.log.rc, ci-logs/test-names-C90g.log | 6.84 / 10.28 |
| Unsafe | 1812 (production 1164, tests 648) vs B94 1807 (1164/643): production unchanged, tests +5. Split by path (tests/, *_test.rs, *_regress.rs = test), the method reproduces B94 1164/643 | ci-logs/count-unsafe-C90g.log (also unsafe-C90g.log), base ci-logs/unsafe-B94.log | - |
| Full ASan | rc 0, 203 groups vs 197 in asan-B94-full.log: +6 new groups (tests::bug90_regress, rw31d_access, rw31d_evhttp_conn, rw31d_evhttp_parse, rw31d_rpc_http, rw31d_web_listener), all rc=0 clean; no other group differs in name, rc or class | ci-logs/asan-C90g-full.log, ci-logs/asan-C90g-full.log.rc | 13.46 / 24.58 (other tracks' jobs; no failure) |
| W22 `--ignored` (container) | rc 101 (FAILED as expected on the evhttp build, UB-daemon-001): 44 of 50 session-close replies lost (got ""), rounds 12, 30, 33, 36, 41, 45 received | ci-logs/w22-C90g.log, ci-logs/w22-C90g.log.rc | 26.23 / 20.33 (started above 20 right after ASan, single-test run, no timeout involved) |
| GRPC (full corpus, BUILD=1) | rc 0; 2944 requests, 2701 identical, 243 differing, 29 classes; base grpc-B89 2690/254 (B94 has no GRPC run). Only change: 11 rows that differed are now identical, 0 new differences, 0 changed rows; all other group lines identical | ci-logs/grpc-C90g.log, ci-logs/grpc-C90g.rc, ci-logs/grpc-C90g-results.json | 17.66 / 3.33 |

## Unsafe +5 (all in tests, no production change)
Net +5 = the new test files: rw31d_common.rs +1 (`tr_sessionClose` in RpcSession::close_now), rw31d_web_listener.rs +4 (`tr_sessionSetRPCEnabled`, the callback's `&*(user_data ...)` deref, `tr_sessionSetRPCCallback`, `Box::from_raw` free). In rpc_server.rs 3 unsafe blocks (evbuffer/httpd test helper) were removed and 3 added (same test code rewritten), net 0, production total unchanged.

## GRPC rows before/after (base grpc-B89 vs C90g)
- 409 (BUG-90): http.0001.post-no-session-id, http.0002.post-bad-session-id, http.0004.get-rpc-no-sid, http.0042.post-session-id-lowercase-header: before differing (both statuses 409, body text differed), after identical to the reference.
- 421: hostwl.0009.host-RD-ALLOWED.example, 0012.host-evil.example, 0013.host-evil.example:9091, 0014.host-empty, 0015.host-rd-allowed.example., 0017.no-host-header, 0019.session_set-noop: before differing (421 on both sides, body text), after identical to the reference.
- All 243 remaining differing rows are the same rows with the same diffs as the base (compared by request id and diff content: 0 changed). Class table differs from base only by the removed rows (body-text 20 -> 9 requests).

## Findings
- None: no failure that passed on re-run, no load timeout. W22 failing under `--ignored` is the documented expectation.
- Tracked logs overwritten by the runs (ci-logs/rpc-diff-p4.log, rpc-diff-p4-results.json, asan-p4.log) were restored with git checkout after copying the results to grpc-C90g-results.json.
