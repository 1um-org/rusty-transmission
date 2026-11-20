# A85 gate, part 1 (branch A85 head 3a0d53d9 = A85 rebased on port 49316582)
Date 2026-11-20, GATE RUNNER 83-G1, COORD 83. Heavy slot heavyA2 (taken before the first run, released after the last). upstream/ copied without its .git (an accidental copy of upstream/.git was removed at once, worktree status clean). Disk 115 GiB free at start. No code change, no rebase or merge.

## Load (ci-logs/A85-load.txt)
- Prechecks 15:37 load 11.98 -> 16.38. G0 start 15:37 load 17.63 (below 20), end 15:53 load 40.36.
- Unsafe count 15:54, load 35.84.
- Full ASan start 15:54 load 37.38 (1-minute load was above 20 at start, the machine load from other tracks plus the tail of our G0; started without the D-19005 wait, a deviation), end 16:02 load 26.39. No timeout, no re-run.

## Prechecks (ci-logs/A85-prechecks.log)
- `cargo fmt --all --check` rc 0. devcheck: first call without the repo argument gave usage rc 2 (my call error); re-run as ci-inner does (`python3 -I tools/devcheck/devcheck.py .`) rc 0, findings 0.
- line-check (inside the dev container via scripts/dev.sh, `cargo run -q -p line-check -- --upstream upstream <file>`): torrent.rs OK (4171 lines), torrent_magnet.rs OK (467), peer_io.rs OK (1206), peer_msgs.rs OK (2417), bandwidth.rs OK (622), peer_mse.rs OK (278), peer_socket.rs OK (253); all rc 0.

## G0 (ci-logs/ci-A85.log, .rc 0, "CI PASSED")
- 66 `test result:` lines. Naive sum of the lines that match as written: 1660/0/12, because one result line is split by stdout interleaving (line 1771 `test result:      Running unittests src/lib.rs (...tr_libdeflate_sys...)`, the rest `ok. 1 passed; 0 failed; ...` on line 1772). With that line counted: 1661 passed / 0 failed / 12 ignored. Base ci-logs/ci-B81L.log (66 lines): 1645/0/12. Expected 1645 + 16 = 1661. Matches. Per-binary lines differ only in tests-lib 1429 -> 1445 (+16) and that split line.
- New names (16): tests::bug86_regress (7): Bug86Test_bug86_{completeness_callback_removes_torrent, idle_callback_removes_torrent, idle_pulse_completeness_callback_removes_torrent, ratio_callback_removes_torrent, set_download_dir_completeness_callback_removes_torrent, set_metainfo_from_file_completeness_callback_removes_torrent, torrent_new_completeness_callback_removes_torrent}; tests::rs03_peer_wire_golden (9): SessionTest_rs03_peer_io_{out_param_reads_on_a_short_buffer, read_family_and_read_state_loop, set_enabled_toggles_pending_events}, rs03_bandwidth_{defaults_and_setters_report_changes, priority_lists_fall_through, speed_history_and_budget, tree_cycle_refused_and_priority_default}, rs03_mse_{dh_agrees_and_is_deterministic, filter_stream_is_pinned}.
- Base `... ok` names missing in the new log: 0 (1638 base names by string, all present; 1654 in the new log = 1638 + 16). The same 9 names have an interleaved (non-`ok`-ending) line in both logs (remote::tests::*, shim::strings::write_tests::*, rw06_golden_*, SessionTest_honorsSettings); the set is identical in both, so no direct run was needed. No FAILED or panicked lines.

## Unsafe (ci-logs/unsafe-A85.log, scripts/count-unsafe.sh run on the worktree root, rc 0, no MISSING)
- TOTAL unsafe=1799, SAFETY=1852. Base ci-logs/unsafe-B81L.log 1753 / 1806. Delta +46.
- Split (tests/, *_test.rs, *_regress.rs = test): production 1263 (base 1243, +20), tests 536 (base 510, +26).
- Per-file diff: peer_io.rs 45 -> 42 (SAFETY 51 -> 48); torrent.rs 171 -> 194 (SAFETY 165 -> 188); new tests/bug86_regress.rs +20 (SAFETY +20); new tests/rs03_peer_wire_golden.rs +6 (SAFETY +6). No other file differs. (The +20 production is torrent.rs +23 less peer_io.rs 3; the fixer notes for the units give removed vs moved.)

## Full ASan (ci-logs/asan-A85-full.log, .rc 0)
- rc 0. 177 groups (base ci-logs/asan-B81L-full.log: 175). Per-group name/rc/verdict identical to base for all 175; the 2 new groups are tests::bug86_regress and tests::rs03_peer_wire_golden, both rc=1 LEAK-EXIT+LEAK(harness) (the accepted harness-leak verdict, as the base's 95 other LEAK-EXIT groups, e.g. tests::bug54_regress). No ASAN-ERROR, no timeout, no test-failed.

## Findings
- None. The split G0 result line is an output-interleaving artefact, not a test problem. Full ASan started above load 20 (see Load); results clean, no re-run needed.

## Denials
- None. (Foreground calls over 180 s are moved to the background by the harness; I waited on the .rc files in foreground polls of < 170 s.)
