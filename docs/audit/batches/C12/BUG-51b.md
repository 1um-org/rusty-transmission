# BUG-51b transmission-remote (COORD 12, worker)

Findings: A14-B3..B10 (review `docs/audit/review/utils-daemon.md`). A14-B3 per PD-4 / D-703 / D-1820.

## Changes (crates/utils/src/remote.rs only)
- B3 `tr_curl_easy_init`: `--ssl` verifies by default; `TR_REMOTE_SSL_NO_VERIFY=1` keeps the old options (helper `tls_verify_disabled`). The existing `UB-remote-350` tags stay on the opt-out lines; that tag was wrong for the verify-by-default bug (audit A16).
- B4 `flush`: wrapper + `flush_attempt(.., allow_retry)`; one retry after 409, then an error and EXIT_FAILURE.
- B5 `strlratio` clamps negatives to 0; saturating add/sub for have and availability (`availability_pct`); `bandwidth_priority_index` uses wrapping add.
- B6 `print_file_list`: `priorities.get(i)`, `wanteds.get(i)`; a missing entry skips the row.
- B7 `filter_ids` `r:`: `parse_ratio_filter` (str::parse::<f32>), error message and exit 1; strtof unsafe block removed.
- B8 missing `TR_AUTH` with `-ne`: exit 1 (was 0).
- B9 `process_args` default arm: `status |= EXIT_FAILURE`.
- B10 `get_host_and_port_and_rpc_url` returns bool: `[v6]:port` split; a bad port is an error; `tr_main` returns EXIT_FAILURE on error.

## Records
- DEVIATIONS.md: remote.1615 .. remote.1622 (one per finding; anchors in code).
- DECISIONS.md: D-1820 (B3), D-1821 (exit semantics).
- UPSTREAM_BUGS.md: all eight are upstream-inherited, noted under "Fixed in audit (BUG-51b, C12)": B3 (utils/remote.cc:2402,2405), B4 (:2488), B5 (:181,1100,1345), B6 (:1392-1393), B7 (:2192), B8 (:2645-2646), B9 (:3519-3521), B10 (:3600-3608). The DEV rows say "deliberate deviation from upstream". The B3 UB-remote-350 tag is still not an upstream bug (audit A16 NOT-A-BUG).

## Tests (remote.rs `mod tests`)
- ssl_verify_opt_out_only_for_exact_one (B3)
- flush_conflict_retries_at_most_once (B4, local TCP stub answering 409)
- server_integers_do_not_overflow_or_go_negative (B5)
- file_list_tolerates_short_priority_and_wanted_arrays (B6)
- ratio_filter_parses_or_rejects (B7)
- missing_tr_auth_exits_with_failure (B8, child process of the test binary)
- unknown_option_code_fails (B9)
- host_and_port_parsing_handles_brackets_and_bad_ports (B10)

Logs: ci-logs/gr-C12-BUG-51b-before.log (compile fails: the helpers do not exist yet, E0425; the new tests cannot run on the unfixed code), ci-logs/gr-C12-BUG-51b-after.log (8 passed).

## Unsafe
remote.rs lines containing `unsafe`: 66 before, 65 after (strtof block removed).

## Gate follow-up (cell gate, GL/count-unsafe)
- count-unsafe: the SAFETY comment now sits directly above the `unsafe { &mut *cfg }` line (bound to `cfg_ref`) in the 409 retry branch; no MISSING note.
- Regression found by difftest-lib (class UNCLASSIFIED runs=5): B5 `availability_pct` saturated the partial sum desired + sizeWhenDone, so a huge sizeWhenDone gave 66.6% where C++ (wrapping, exact when the result fits) gives 83.3%. Now computed in i128. Test `remote::tests::availability_pct_exact_when_partial_sum_exceeds_i64`; logs gr-C12-BUG-51b-2-before.log (FAILED) and gr-C12-BUG-51b-2-after.log (utils all pass). The remote.1617 text "saturating add/sub for availability" is now "exact i128 for availability"; saturating stays for have.
- Runs: edge.129 (-t 18 -i) and edge.224 (-t abc -i) = regression, fixed. edge.218 and random.176 (-ne -l, TR_AUTH unset, rc 1 vs 0) plus the same command on the typical profile = intended, A14-B8, DEV remote.1620.
- Re-run: ci-logs/difftest-lib-C12-2.log.
