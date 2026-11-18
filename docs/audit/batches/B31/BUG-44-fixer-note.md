# BUG-44 fixer note (cell B31, track B, wide unit, branch B31-44 from port 7ef2d57d)

Findings: A12-B2, A12-B5, A12-B6, A12-B7, A12-B16, UB-utils-002. All six are upstream-inherited
(UPSTREAM_BUGS: yes for each; the C++ has the same code: 128-byte buffer in tr_truncd, umask(0)/fchmod and no
temp cleanup in tr_file_save, `if (*error)` and `info->size` in tr_file_read, prefix-keeping and unbounded
tr_num_parse_range, non-thread-safe strerror, `(int)ratio` sentinel compare in tr_strratio).

## What changed and why

- `tr_strerror(e) -> Vec<u8>` (A12-B16): built with the XSI `libc::strerror_r` (glibc `__xpg_strerror_r`) into a
  local 1024-byte buffer; an unknown errno keeps the "Unknown error N" text that buffer receives (EINVAL), else
  "Unknown Error". One unsafe in one funnel; every caller drops `unsafe { cstr_to_sv(..) }`. Text unchanged.
- `tr_truncd` (A12-B2): `String` from `fmt_fixed(x, DBL_DIG)`, cut at 127 characters exactly as `format_to_n` did,
  then truncated at `dot + dp + 1` (dp 0: at the dot). Same results as before for every input upstream defines
  (the 127 cut keeps 1e127/1e128/1e300 identical to the C++ oracle); no stack write. A negative `decimal_places`
  counts as 0 (upstream indexed before the dot or far past the buffer). 5 unsafe gone.
- `tr_file_save` (A12-B5): temp file `<name>.tmp.XXXXXX` created by `OpenOptions::create_new(true).mode(0o666)`
  with a random 6-char suffix, retried on EEXIST: the kernel applies the umask (no process-wide `umask(0)` window,
  no fchmod, 3 unsafe gone). The temp file is unlinked when write, close or rename fails. A write that reports 0
  bytes is EIO instead of an endless loop. Not kept: `tr_sys_file_open_temp`'s fadvise hint (set_file_for_single_pass;
  private to file_posix.rs, a hint only).
- `tr_file_read` (A12-B6): branches on the stat result (`info.is_none()`), so a stale error in the caller's
  `tr_error` no longer fails a good read; `usize::try_from(size)` → EFBIG instead of a truncated length.
- `tr_num_parse_range(str, max)` (A12-B7): any malformed fragment gives an empty result (upstream returned the values
  before it, contradicting its own comment); `max` caps how many values the ranges expand to (counted before
  de-duplication), more gives an empty result. Remote passes `RangeMax = 1 << 20`; `rpc_parse_list_str` and
  `make_files_list` print `Invalid range: '<arg>'` on stderr for an empty parse (ids keep upstream's fallback of
  sending the string; files select nothing); `add_days` already prints its "Please specify the days" message.
  Tests/oracle pass `usize::MAX` (no cap).
- `tr_strratio` (UB-utils-002): `ratio == TR_RATIO_NA as f64` / `== TR_RATIO_INF as f64` (exact sentinels;
  -1.5 is no longer "None", -2.5 no longer "Inf").

## Files

- crates/libtransmission/src/utils.rs: the six definitions above (+ temp-file helpers), INT_MAX test adapted to `max`.
- crates/libtransmission/src/error.rs: `set_from_errno` uses the owned `tr_strerror`.
- crates/daemon/src/daemon.rs (5 tr_strerror sites only), crates/daemon/src/daemon_posix.rs, blocklist.rs (4),
  net.rs (2), peer_mgr.rs (2), port_forwarding_natpmp.rs, rpcimpl.rs (2), subprocess_posix.rs, tr_lpd.rs
  (strerror_sv -> Vec + 2 borrows): drop `cstr_to_sv`.
- tr_udp.rs: only the tr_strerror sites (D-652): `strerror_sv` returns `Vec<u8>`, its 5 `let error_str` lines borrow it
  (`let error_str: &[u8] = &strerror_sv(..)`), one test line borrows it. No other line touched.
- watchdir_inotify.rs: `errno_message` now calls `tr_strerror` (one funnel; same text as the std-based version).
- crates/utils/src/remote.rs: `RangeMax`, 3 `tr_num_parse_range` calls pass it, "Invalid range" messages.
- tools/difftest/src/bin/difftest-lib.rs: `do_range` passes `usize::MAX`.
- crates/libtransmission/src/tests/handshake_test.rs: 2 tr_strerror sites adapted (same assertions).
- crates/libtransmission/src/tests/utils_test.rs: 5 `tr_num_parse_range` calls pass `usize::MAX` (same assertions),
  8 new tests.
- inout.rs, port_forwarding_upnp.rs: no change needed (inout uses `set_from_errno`; upnp no longer calls tr_strerror).

## Tests (tests::utils_test::)

| test | finding | before (base 7ef2d57d) | after |
|---|---|---|---|
| Utils_bug44_truncd_huge_value_and_negative_places | A12-B2 | SIGSEGV (whole test binary) | ok |
| Utils_bug44_file_save_removes_temp_file_on_failure | A12-B5 | FAIL (`.tmp.` file left) | ok |
| Utils_bug44_file_save_mode_follows_umask | A12-B5 | ok (preservation check, not a GR) | ok |
| Utils_bug44_file_read_ignores_stale_error | A12-B6 | FAIL (returns false, empty buf) | ok |
| Utils_bug44_strratio_exact_sentinels | UB-utils-002 | FAIL (-1.5 "None", -2.5 "Inf", -1.25 "None") | ok |
| Utils_bug44_num_parse_range_rejects_malformed_fragment | A12-B7 | type-level GR: E0061 (1 argument) | ok |
| Utils_bug44_num_parse_range_caps_expansion | A12-B7 | type-level GR: E0061 | ok |
| Utils_bug44_strerror_owned_and_thread_safe | A12-B16 | type-level GR: E0277/E0308/E0599 (raw pointer) | ok |

Logs: ci-logs/gr-B31-BUG-44-before.log (part 1 behavioural, part 2 compile errors), ci-logs/gr-B31-BUG-44-after.log.
Module tests after: filters utils 33, error 18, handshake 8, blocklist 9, tr_udp 8, tr_lpd 10, watchdir 6 (+2 ignored),
subprocess 7 (needs `cargo build --bin subprocess-test` first; without it 4 SpawnAsync tests fail, environment),
port_forwarding 14, peer_mgr 43, rpc 34; `cargo test -p utils` and `-p daemon` all ok. `cargo check --workspace
--all-targets`, clippy `-D warnings`, `fmt --check` clean; line-check ok on all 15 changed `//@ upstream:` files.

## Unsafe (`grep -c unsafe`, base -> branch)

utils.rs 30->22, error.rs 2->1, daemon.rs 101->96, daemon_posix.rs 29->28, blocklist.rs 10->6, inout.rs 3->3,
net.rs 89->87, peer_mgr.rs 244->244, port_forwarding_natpmp.rs 1->0, port_forwarding_upnp.rs 14->14,
rpcimpl.rs 113->111, subprocess_posix.rs 1->0, tr_lpd.rs 25->24, tr_udp.rs 27->26, watchdir_inotify.rs 15->15,
remote.rs 65->65, difftest-lib.rs 1->1, handshake_test.rs 28->26, utils_test.rs 8->8. Total 806 -> 777.

## Suggested DEV rows (ids checked free on port, C30, C30-SES, C30-TOR and B31*)

- utils.103 utils.rs tr_strerror: returns owned `Vec<u8>` via XSI strerror_r (thread-safe); same text. Also anchors
  error.rs set_from_errno.
- utils.104 utils.rs tr_truncd: String, 127-char cut kept; negative decimal_places counts as 0.
- utils.105 utils.rs tr_file_read: failure decided by the stat result, not a pre-set error; size > usize is EFBIG.
- utils.106 utils.rs tr_file_save: temp created create_new + 0666 (kernel umask, no umask(0)/fchmod), unlinked on
  failure, a 0-byte write is EIO; no fadvise hint on the temp file.
- utils.107 utils.rs tr_num_parse_range: `max` parameter; malformed fragment or more than `max` values → empty.
- utils.108 utils.rs tr_strratio: exact sentinel compare (UB-utils-002).
- remote.1623 remote.rs: RangeMax (1<<20) passed to tr_num_parse_range; "Invalid range: '<arg>'" on stderr for an
  empty parse of an id list (string still sent) or a file list (no file selected).

## Gate impact (for the COORD; compare_lib.py is not in this unit's files)

- GL (difftest-lib): new expected diff classes, both deliberate deviations: `range` mode, inputs whose malformed
  fragment follows a valid one (e.g. "1-3,x", "1,2-", "1-5,,7", random corpus) — C++ keeps the prefix, Rust is empty
  (utils.107); `pct` mode `ratio=` field for x in (-3,-1) except -2 — C++ `(int)` truncation gives None/Inf
  (utils.108). truncd fields are expected unchanged (127 cut kept; oracle dp values 0..8).
- GRPC: transmission-remote may print "Invalid range" on stderr for malformed id/file lists (remote.1623).

## DEFERRED

None.
