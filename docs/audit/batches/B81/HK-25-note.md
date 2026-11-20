# HK-25: G0 name-check robust against interleaved stderr (D-19014)

Problem: serializer.002 writes "ERROR: No serializer registered ..." to the C stderr, so in a combined cargo log
text sits between `test NAME ... ` and its `ok` (ci-B79-G0b.log:1052; also scaffold_rejects_missing_path and two remote::tests names in ci-A78P.log). A per-line `^test .* ok` grep loses these names.

Fix: `scripts/test-names.py` (python3 -I, stdlib). It pairs each `test NAME ... ` with the next status (own line, or glued to the end of a partial stderr line such as `rpc_server.rs:280ok`); nested child runs and names that never get a status are kept as `unresolved` (still present). `--base LOG --new LOG` prints base names missing in new, rc 1 if any; `--self-test` uses fixtures cut from real logs under tools/test-names/.
No production or test file changed; no assertion changed; no existing test line changed. Unsafe count unchanged (no Rust touched).

Evidence (ci-logs/B81-HK25-*):
- B74-G0m vs B79-G0b: missing 0, rc 0 (compare-B74-B79.log). Both logs: 2 names unresolved (`shim::strings::write_tests::full_device_write_is_an_error`, `writes_to_a_regular_file_succeed`: their status is not in the log at all; child-process output replaces it), so they are present but not shown as ok.
- ci-A78P.log (on branch A78P) as base vs B79-G0b: 6 missing, all `p02b_natpmp_regress::*`, tests that exist only on A78P and are not in B79's base; A78P as new vs B79 base: the three interleaved names are found as ok.
- `rw06_golden_custom_converter_registry`: ok in B79-G0b and A78P by the tool; plain grep loses it.
- 10 runs of `cargo test -p libtransmission --lib serializer_tests` (stdout+stderr in one file, default threads as ci-inner.sh): name ok 10/10 by the tool, 0/10 by plain grep; 24 passed each (B81-HK25-runs.log).
- self-test rc 0 (B81-HK25-selftest.log).
