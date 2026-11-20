# A86s gate (branch A86s head 405eade0 = A86 on C84f 4a091ef4), GATE RUNNER 86-G3
Date 2026-11-20. Heavy slot heavyA2 taken 19:53, released after the failed G0. upstream/ rsynced without .git. Disk 72 GiB free.

## Result: STOPPED at G0 step [a], cargo fmt --all --check fails (rc 1)
- ci-logs/A86s-prechecks.log: fmt rc 1, devcheck rc 0 (findings 0). ci-logs/ci-A86s.log: ci.sh fails at "[a] cargo fmt", .rc 1.
- Cause: crates/libtransmission/src/tests/mod.rs line ~410. `pub mod rs03_peer_wire_golden;` (A85) sits before `pub mod port02c_net_regress;` (C84f); rustfmt wants rs03_peer_wire_golden after port02c_net_regress (alphabetical). Textual stacking artefact: each side was fmt-clean alone. Fix is a one-line reorder (code change; not made, gate tree must not change).
- Not run: G0 tests, unsafe count, full ASan, rw15 checks (all need a fmt-clean head).

## Load (ci-logs/A86s-load.txt)
- Prechecks 19:53 load 16.83; G0 start 19:53 load about 16.8 (below 20).

## Run 2 (head 68daf5da = A86 on final C84f 32905b6a), GATE RUNNER 86-G5
Date 2026-11-20. Heavy slot heavyA2 taken and released. upstream/ present without .git. Disk 69 GiB free at start. No code change.

### Load (ci-logs/A86s-load.txt)
- Prechecks 19:54 load 19.50 (1 min); G0 start 19:57 load 10.66, end 20:12 load 3.02; unsafe count at low load; full ASan start 20:13 load 2.94, end 20:17 load 9.43. No timeout, no re-run.

### Prechecks (ci-logs/A86s-prechecks2.log)
- `cargo fmt --all --check` rc 0 (the mod.rs order is fixed). devcheck rc 0, findings 0.

### G0 (ci-logs/ci-A86s2.log, .rc 0, "CI PASSED")
- 66 result lines, summed over all binaries (regex over the text, split line included): 1695 passed / 0 failed / 12 ignored. Base ci-logs/ci-C84r.log 1691/0/12. Delta +4 = the 4 new rw15f tests. (scripts/test-names.py reports tests-lib 1477 ok vs result-line 1479: the 2 shim::strings::write_tests names are interleaved, "unresolved" in both logs, as in A85.)
- Base names missing in the new log (test-names.py --base ci-C84r.log --new ci-A86s2.log): 0 (base=1703, new=1707).
- New names (4): tests::rw15b_regress::rw15f_regress::SessionTest_rw15f_{incoming_duplicate_address_keeps_first_handshake, outgoing_handshake_done_adds_peer, reconnect_bad_peers_closed_before_swarm_limit, swarm_stats_active_by_direction}.
- All 24 rw15 / rw15a..e / rw15f tests are ok; no FAILED or panicked line.
- `git diff 32905b6a HEAD -- rw15e_regress.rs`: only the two lines :212, :213 (`tr_peerMgrAddPex(tor, ..)` -> `tr_peerMgrAddPex(&*tor, ..)`), as listed in RW-15f-code-note.md section 5 (D-697).

### Unsafe (ci-logs/unsafe-A86s.log, rc 0)
- TOTAL unsafe=1801, SAFETY=1857. Base ci-logs/unsafe-C84r.log 1823 / 1876. Delta -22.
- Split: production 1238 (base 1264, -26), tests 563 (base 559, +4).
- Per-file: peer_mgr.rs 202 -> 181 (SAFETY 204 -> 186); peer_msgs.rs 37 -> 33 (42 -> 38); torrent.rs 194 -> 193 (188 -> 187); tests/rw15a_regress.rs 9 -> 4; new tests/rw15f_regress.rs 9 (SAFETY 9). No other file differs.

### Full ASan (ci-logs/asan-A86s-full.log, .rc 0)
- rc 0. 180 groups, per-group name/rc/verdict identical to ci-logs/asan-C84r-full.log (180). 98 LEAK-EXIT groups (accepted harness-leak verdict, as in the base). No ASAN-ERROR, no timeout, no test-failed.

### Findings
- None. Denials: none.
