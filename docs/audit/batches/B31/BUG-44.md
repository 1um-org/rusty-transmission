# BUG-44 core utils: strerror, truncd, file save/read, range parse, strratio (B31, track B, D-3710)

## Cause
A12-B2, A12-B5, A12-B6, A12-B7, A12-B16 and UB-utils-002 in docs/audit/review. All six are upstream-inherited: the C++ has the same code (128-byte buffer in tr_truncd, umask(0)/fchmod and no temp cleanup in tr_file_save, `if (*error)` and `info->size` in tr_file_read, prefix-keeping and unbounded tr_num_parse_range, non-thread-safe strerror, `(int)ratio` sentinel compare in tr_strratio).

## Fix
Code commit 6323720a, summarised in docs/audit/batches/B31/BUG-44-fixer-note.md. Owned `tr_strerror` via strerror_r, String `tr_truncd`, `tr_file_save` with create_new and cleanup, `tr_file_read` from the stat result, `tr_num_parse_range(str, max)` rejecting malformed input, exact `tr_strratio` sentinels. Behaviour changes are DEV utils.103-108 and remote.1623.

## Tests (GR)
- Utils_bug44_truncd_huge_value_and_negative_places: SIGSEGV before, ok after.
- Utils_bug44_file_save_removes_temp_file_on_failure, Utils_bug44_file_read_ignores_stale_error, Utils_bug44_strratio_exact_sentinels: FAILED before, ok after.
- Utils_bug44_file_save_mode_follows_umask: preservation check, ok before and after.
- Utils_bug44_num_parse_range_rejects_malformed_fragment, Utils_bug44_num_parse_range_caps_expansion, Utils_bug44_strerror_owned_and_thread_safe: type-level, compile errors before, ok after.
- Logs: ci-logs/gr-B31-BUG-44-before.log, ci-logs/gr-B31-BUG-44-after.log.

## Records
- DEVIATIONS.md: utils.103, utils.104, utils.105, utils.106, utils.107, utils.108, remote.1623 (one row each).
- UPSTREAM_BUGS.md: "Fixed in audit (BUG-44)" note, six entries.
- LEDGER.csv: note on the utils.cc row.
- DECISIONS.md: D-3710.
- Fixer note: docs/audit/batches/B31/BUG-44-fixer-note.md.
