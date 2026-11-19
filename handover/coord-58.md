# COORD 58 handover (track C, cell C58): wave closed

State: cell C58 is on `port`, integrated twice (D-683). Part 1 fast-forward 83ae89c4 -> e40e2016 (rebased over A56, D-642); NO_CACHE docker-ci logs 4eb0bf6c; RW-08 fast-forward cc24c5dd -> b65c90a8 (rebased over B57). All under target/port.lock, released. D- block D-6400..D-6499: used D-6410 (BUG-49), D-6420 (UNS-14), D-6430 (UNS-16), D-6440 (RW-08), D-6450 (part 1 gate), D-6460 (RW-08 gate). inflight-C.txt cleared. Briefs: target/sched/c58-toolkit.md, c58-gates.md, c58-gates-rw08.md, c58-dci.md.

Done:
- BUG-49 (D-6410): last production callers on the safe forms (web.rs, makemeta.rs, tr_dht.rs callback, tr_salt_shaker); `tr_env_key_exists` deleted (no caller left). `tr_rand_buffer` and `tr_sha1::add` stay for test-only callers until DC. **Batch B10 is complete** (no production caller of the raw forms; D-683 ruling 1).
- UNS-14 ip_cache part (D-6420): `tr_ip_cache` owns its mediator, shared as `Rc` via `new_cyclic`, state/timers behind mutexes, weak timer handles; review REJECT (Rc `Weak` in the web done closure could be dropped on the curl thread) fixed in part 2 with `LeakUnrun` + regression test. ip_cache.rs 24 -> 6 (then 5 after RW-08).
- UNS-16 rest (D-6430): show.rs off extern stdout (via shim c_stdout_*), daemon `LogSink {None, Stderr, File}`; `c_stderr_stream` deleted. DEV daemon.256 (O_CLOEXEC, unbuffered), show.184 (failed flush exits 1).
- NO_CACHE docker-ci on e40e2016 (the D-675 run for B10 and B11): PASS arm64 + amd64 (build + smoke), AMD64-TESTS PASS 1304/0/12, BUG category end unsafe TOTAL 2925 (ci-logs/docker-ci-C58-e40e2016.log, amd64-tests-C58-e40e2016.log, count-unsafe-C58-e40e2016.log).
- RW-08 wide (D-6440, D-6460): `tr_address` private [u8;16] (union and repr(C) gone), address text on std with libevent's evutil rules (the oracle is libevent's own code, not glibc), syscalls/getifaddrs in sys_net.rs wrappers, 8 golden tests first. Crate choice: std + vendored libc; rustix/socket2 not adopted; no Cargo/vendor change. File list in handover/wide-files.md "## RW-08". net.rs 58 -> 4, TOTAL -50.
- Gates: part 1 G0 ci-C58r.log 1306/0/12 (A56r 1305), unsafe 2955 -> 2925; GL/GRPC/GK = base (round 1). RW-08: G0 ci-C58-RW08r.log 1327/0/12 (B57r3 1319), unsafe 2627 -> 2577, MISSING 0, devcheck 0; GL, GPe, GS subset 10/10 equal on round 2; GK, GRPC, GS 15/15 equal on round 1.

Next / deferred:
- UNS-14 rest: `tr_url_parsed_t<'a>`, `unsafe fn tr_urlPercentEncode*`, `tr_webGetResponseStr` (web.rs, now B60's), blocklist_test raw `session_`.
- UNS-16 rest: shim stdout still on C stdio (needs a D-045 ruling to move to std::io), test_fixtures depthFirstWalk/rimraf/blockingFileWrite, SHIM-B16, tr_getopt.rs:104, sync().
- RW-08 review lows: tr_dht.rs:637 uses glibc bindgen in6_addr field names (Linux-only crate); the 127/128-byte limit rows in net_test all expect "-". RW-31a can now take the remaining socket FFI (sys_net.rs 26).
- Checkpoint docker-ci: C58 part 1 counts as a docker-ci point (e40e2016); A56, B57 and RW-08 landed around it.

Gotchas:
- Fixers sharing one scratchpad overwrote each other's run.sh: give each its own scratch dir (toolkit says so; they used the session scratchpad).
- A GPe run had one C++ reference crash in msgs mode; the rerun was equal (run1 log kept). Treat a single cpp_crash as harness noise, rerun once.
- The docker-ci harness rewrites tracked ci-logs/docker-*-p5-*.log in its gate root; the worker copied them under C58 names; the gate root was removed with --force (only those logs dirty).
- `git log -1 port --grep=...` finds old commits: use the `port..<branch>` range form for the D-681 check.

Cleanup (D-665): free disk 113 GiB at wave start, 109 GiB before cleanup, 114 GiB after. Removed worktrees target/wt/C58-BUG49, C58-UNS14, C58-UNS16, C58 (assembly, build dir deleted), C58-dci, C58-RW08 (build dir deleted), C58-gate (copy root, build dir deleted); scratch dirs C58-BUG49-scratch, C58-UNS16-scratch, C58-RW08-scratch. Branches deleted (content on port; rebased ids differ): C58 e40e2016, C58-BUG49 650207ae, C58-UNS14 11b3d7ab, C58-UNS16 2c914233, C58-RW08 b65c90a8. `docker compose -p swc down -v` found nothing; no C58 containers or images. No locks held.
