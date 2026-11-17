# BUG-50a: shim API soundness (SHIM-B3, SHIM-B4, UB-tr_strbuf-001, UB-getopt_test-001)

Branch B04-BUG-50a. Records (DECISIONS D-1310, DEV tr_strbuf.021/.022, tr_getopt.005, UPSTREAM_BUGS "Fixed in audit" notes) are in the branch's own record files (D-625). The UPSTREAM_BUGS `CORRECTION UB-tr_strbuf-001 | translated-as: faithful behaviour ...` line (:114) is superseded by the fix note; LEDGER: no row.

- API: `&CStr` / `&[u8]` in tr_strbuf `*__3` and Arg, `std_locale::new`, gtest `CharPtr`, `tr_getopt`, `tr_option`.
- Not done: `c_stdio_write` private (already not pub in this tree if absent) and `tr_getopt` callers in BUG-51/52 follow this API.
- unsafe (scripts/count-unsafe.sh TOTAL): before 3830, after see CI log; per module: daemon.rs +1, utils remote/show +1 each (the `tr_getopt_argv` entry calls), tests/test_fixtures.rs +2 (helpers cs, cs_opt) against -3 getopt_test, -3 strbuf_test, -3 tr_strbuf.rs.
- Usage text of the five binaries: ci-logs/usage-audit-BUG-50a.log (identical).
- GR: ci-logs/gr-audit-BUG-50a-before.log (fails on parent strbuf move) / -after.log (passes).
