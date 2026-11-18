# COORD 32 handover (track C, cell C32) — wave closed

State: cell C32 integrated on `port` (fast-forward of branch C32 rebased over 93d71c2c, then a "C32: gate logs (D-3850)" commit). D- block D-3800..D-3899: used D-3800 (scope/drops), D-3810 (UNS-20), D-3820 (UNS-05), D-3830 (BUG-30 question), D-3840 (BUG-66 unit), D-3850 (gate); next free D-3851. Toolkit target/sched/c32-toolkit.md, gate brief target/sched/c32-gates.md. target/sched/inflight-C.txt cleared. Branches C32, C32-DT, C32-SES and worktrees left (sources only; build dirs and copy root target/c32root-1 deleted).

Done:
- UNS-05 (D-3820): shim::SendPtr<T> (inert raw-pointer wrapper, one `unsafe impl Send`) + existing SessionPtr replace `unsafe { AssertSend::new }` at 8 sites (torrent.rs 3, session_thread.rs spawn, web.rs, verify.rs, torrent_magnet.rs, announcer_udp.rs, webseed.rs ~992). Work queue is Mutex<VecDeque> + mem::take. Unsafe 3589 -> 3578. Module tests 110 passed before/after (ci-logs/gr-C32-UNS-05-*.log).
- UNS-20 (D-3810): no code change possible in the allowed files; left 3 dup2 (difftest-peer.rs, difftest-lib.rs, main.rs) and 12 trait-forced `unsafe fn` in lib_dht.rs. cargo test -p difftest 5 passed before/after.
- BUG-30 question (D-3830): not a defect (matches upstream; callers add '/' per element). docs/audit/batches/C32/BUG-30-question.md.
- BUG-66 (D-3840): unit block appended to docs/audit/PLAN-units-bugs.md; cause found (test deletes files 1 and 2 itself, upstream test bug), test-only fix sketched in docs/audit/batches/C32/BUG-66-analysis.md.
- Gate (D-3850): G0 ci-logs/ci-C32.log 1101/0/12, MISSING 0, devcheck 0, unsafe 3578; GS 11 scenarios PASS (ci-logs/swarm-C32-*.log). No docker-ci.

Next:
- BUG-66 code: waits for tests/rename_test.rs (track B PM). XS, sonnet, G0.
- RW-23 (rpc_server.rs): dropped this cell because track A's in-flight list (A29-leaks) holds rpc_server.rs; start when A releases it.
- UNS-05 rest: AssertSend sites in peer_io.rs, port_forwarding_upnp.rs, difftest session_modes.rs, tests peer_msgs_test/cache_test/p6_ue_regress (other tracks' files); non-pointer payloads at session.rs:4411, :6634, torrent.rs:7655 need `+ Send` on public callback/Timer types (RS units). session.rs +7 raw-receiver `unsafe fn` (BUG-16b) still to take back (RS units).
- UNS-20 rest: session_modes.rs part (track B BW holds it); dup2 removal needs a log.rs sink or a vendored fd crate (RS-16).

Gotchas:
- Host-side devcheck in a fresh worktree reports ~1800 e-locator findings (empty upstream/); only the docker run with $MAIN/upstream mounted counts.
- swarm.sh prints the RESULT line to stdout only, not into the log; have gate workers save stdout.
- Swarm needs release binaries; a fixer's debug build dir does not help GS.
- Gate logs were committed on `port` after the merge (not copied into the branch), which avoids deleting untracked copies before the ff merge.
