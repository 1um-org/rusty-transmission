# BUG-50a: shim API soundness (SHIM-B3, SHIM-B4, UB-tr_strbuf-001, UB-getopt_test-001)

Branch B04-BUG-50a. Records (DECISIONS D-1310, DEV tr_strbuf.021/.022, tr_getopt.005, UPSTREAM_BUGS "Fixed in audit" notes) are in the branch's own record files (D-625). The UPSTREAM_BUGS `CORRECTION UB-tr_strbuf-001 | translated-as: faithful behaviour ...` line (:114) is superseded by the fix note; LEDGER: no row.

- API: `&CStr` / `&[u8]` in tr_strbuf `*__3` and Arg, `std_locale::new`, gtest `CharPtr`, `tr_getopt`, `tr_option`.
- `c_stdio_write` was `pub` at base and is now private (only c_stdout_write/c_stderr_write use it). BUG-51/52 follow the new tr_getopt API.
- unsafe (scripts/count-unsafe.sh): no module grows. Per module vs port: daemon.rs 107->106, create.rs 5->4, edit.rs 3->2, remote.rs 70->67, strbuf_test 4->3, test_fixtures 48->47, getopt_test 3->0, tr_getopt.rs 4->0, tr_strbuf.rs 3->0; total see CI log.
- Usage text of the five binaries: ci-logs/usage-audit-BUG-50a.log (identical).
- GR: ci-logs/gr-audit-BUG-50a-before.log (fails on parent strbuf move) / -after.log (passes).
