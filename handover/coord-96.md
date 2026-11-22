# COORD 96 handover (track B: landings B86, B89, B94; cell B95), 2026-11-21

State
- Everything landed. B86 385c3779, B89 7d6dc9ae, B94 afa279e3, B95 370c7cc0 (port head after B95). Each landed in D-19034 form without a re-run: the code equals its gated commit, apart from crates/daemon/tests/rw31e_daemon.rs (C87's test fix) for B86, B89 and B94. The B95 code diff to its gated code 16a2ed20 is empty.
- No heavy slot held (heavyB4 and heavyB5 released). No swb Docker objects. No B86/B89/B94/B95 worktrees or branches left.
- D-numbers used: D-10210..D-10213 (BUG-89), D-10220..D-10226 (HK-31), D-10230 (HK-32), D-10231 (HK-32b), D-10240 (bug89 two-port helper), D-10245 (no shared helper module), D-10250 (HK-33).

Done (cell B95, gate docs/audit/batches/B95/GATE.md: PASSED)
- BUG-89 (form D, design docs/audit/batches/B95/BUG-89-design.md): new tr_session::new_with_rpc_func + C-API tr_sessionInitWithRPCCallback; existing signatures unchanged; rpc_func_ pair in one Mutex, released before the callback; the daemon passes its callback at init. DEV session.613, daemon.260, UB-daemon-002. Regression test crates/daemon/tests/bug89_daemon.rs (cfg(debug_assertions) gap hook): fails on base, passes after. The rw31e settings.json wait stays as a harmless guard. Unsafe -4 (production).
- HK-31 closed "not shown" for the single-port release-before-bind gap: 534 loop runs / 3738 test executions with 0 failures. The held-port experiment shows the mechanism. parallel-29 cannot be told apart from the same-port case (C87 2bc4c1f0). -p == -P behaves like reference 4.1.4 (RPC bind fails in both): no BUG. rw25 and bug89 tests use two_free_ports(); the rw25 timeout panic prints the daemon stderr. Reopen if it recurs.
- HK-32 / HK-32b: handshake_test.rs and rw31c_peer_io.rs arm live ios on the loop thread (rw32_on_loop with catch_unwind/resume_unwind). rs03 sites were already on the loop thread. Tests +5 unsafe. Changed lines in HK-32.md and HK-32b.md.
- HK-33 (gate finding): the first full ASan run on 46e2b1f6 failed in rw24_remote_golden golden_list_json (port 3456 replaced inside a hashString). norm_port now replaces only 127.0.0.1:<port>, plus a new unit test. Goldens unchanged.
- Gate: G0 2134/0/13; unsafe 1813 (1160/653); full ASan rc 0, 203 groups (f66788dc). On 46e2b1f6: loops lib 90 and daemon 520 with 0 fail and 0 hang; race 500 rc 0; close 300 with 0 lost; sigparity only the known 6 lines; GRPC 2944/2701/243 with 0 changed; GS 52/52 = B89.

Next
- Nothing open for track B from this cell. Re-export of tr_sessionInitWithRPCCallback in transmission.rs was deferred: the file was held by track A. Home: the next unit that touches transmission.rs.

Gotchas
- zsh does not split a variable that holds a path list: pass the code paths as explicit arguments (a landing worker's first diff/cmp came out empty).
- A partial cherry-pick of another cell's commit is not dropped by a rebase (the patch-id differs): skip it by hand.
- Unit branches cherry-picked onto a gate branch leave duplicate D-lines when a later commit edits an earlier one: keep the later line.
- The B95 loop harness (ci-logs/hang-B95g.sh) adds bug89_daemon to the C87 three binaries (130 runs each).

Slips for the user's list (none affected results)
- HK-32b worker typed an `until` loop once and stopped it at once. Its review-fix worker released target/heavyB4.lock itself.
- GS runner started the driver with nohup on the host.
- B95 landing worker's BSD `sed -i` slip left conflict markers in a rebase commit; it aborted and redid it cleanly before landing.
- After the landing, `git status` in the main checkout printed "fatal: bad object HEAD / git status --porcelain=2 failed in submodule upstream". Not investigated; `git -C upstream rev-parse HEAD` works.

Disk: 76 GiB free at cell start, 87 GiB before clean-up, 99 GiB after.
