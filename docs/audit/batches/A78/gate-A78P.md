# A78P gate (assembly branch A78P = port 85de65ce + A78-P02a (merge 8c164aed) + A78-P02b (merge 587a2385); PORT-02 wildmat and libnatpmp)
Date 2026-11-20, GATE WORKER 78-G2, COORD 78. Heavy slots heavyA2 (G0 and fmt) and heavyA3 (full ASan) held per job and released after each rc file existed. Disk before: 86 GiB free on /.

## Merges
- `A78-P02a` into A78P: conflict in DECISIONS.md only (HEAD D-19014 and D-8440 kept, both lines). Merge commit 8c164aed.
- `A78-P02b` into A78P: conflict in DECISIONS.md only (D-19014 and D-8440 kept, D-8445, D-8446, D-8447 kept). Merge commit 587a2385.
- Check: no conflict markers in DECISIONS.md or docs/audit/*.md; no duplicated D-number line in DECISIONS.md.
- upstream/ copied into the worktree (upstream/.git not copied). P02a logs copied into ci-logs/ (A78P-P02a-*).

## Step 1: fmt
`cargo fmt --all --check` in the dev container (scripts/dev.sh): rc 0 (ci-logs/A78P-fmt.log).

## Runs (uptime at start / end)
- G0 `scripts/ci.sh` -> ci-logs/ci-A78P.log (+.rc = 0), "CI PASSED". start 06:05 load 15.19 12.87 13.59; end 06:18 load 21.34 18.86 17.73. Summed over all 65 `test result:` lines: 1510 passed / 0 failed / 12 ignored. Base ci-logs/ci-B74-G0m.log: 1504 / 0 / 12 (65 lines). Delta +6 = tests::p02b_natpmp_regress (6 tests, all `ok`: natpmp_bad_version_opcode_and_unexpected_type, natpmp_invalid_protocol_is_refused, natpmp_mapping_reply_for_another_private_port_is_ignored, natpmpc_add_mapping_flow, natpmpc_public_address_flow, natpmpc_server_result_codes_and_messages).
- Base test names missing from ci-A78P.log (by `... ok` string), each checked for its own result:
  - `tests::scaffold_rejects_missing_path`: base line 1551. In A78P the name is at line 1651, the "ok" sits on line 1652 after the interleaved "Running unittests src/main.rs" text; the line-check binary summary (line 1655) is `15 passed; 0 failed`. Pass, not dropped.
  - `tests::serializer_tests::rw06_golden::rw06_golden_custom_converter_registry`: base line 1047. In A78P the name is at line 1147 with interleaved stderr "ERROR: No serializer registered ..." and no own `ok` line. This is the known HK-25 interleaving (D-19014), not a new finding. Its pass is established by the count: the summed passed total is base +6 with 0 failed, which leaves no room for a dropped or failed test.
  - New `... ok` names not in base (interleaved stderr hid them in base): `remote::tests::flush_conflict_retries_at_most_once` (A78P line 1740), `remote::tests::host_and_port_parsing_handles_brackets_and_bad_ports` (line 1742); both base lines also carry the stderr text, both pass.
- Full ASan `scripts/asan.sh test` -> ci-logs/asan-A78P-full.log (+.rc = 0). Run in parallel with G0. Groups: 159 (base asan-B74m-full.log 158). The one extra group is `tests::p02b_natpmp_regress`, verdict clean (expected new group). The per-group verdicts for the other 158 groups are identical to the base (86 LEAK-EXIT+LEAK(harness) and the other LEAK labels, 68 clean vs base 67 clean plus the new one). No ASAN-ERROR, no timeout, no failed group.
- Unsafe `scripts/count-unsafe.sh` -> ci-logs/unsafe-A78P-gate.log (rc 0): TOTAL unsafe=1862, SAFETY=1918. Base 1862 (unchanged; expected).

## Findings
- None new. HK-25 (rw06 golden interleaving) appeared as already recorded. The new p02b and wildmat code adds no unsafe and no failing test.

## Denials
- None.
