# Phase 6 U-C: disk I/O bug fixes

Branch `p6-uc`. Modules: `crates/libtransmission/src/inout.rs`, `file_posix.rs`. Bug-fix unit (no unsafe refactor): unsafe count unchanged (see section 4). Line mapping kept (`//@ upstream:` marker and every `//|` line untouched; only Rust lines between them changed, added lines tagged `// [p6-fix: UB-...]`).

## 1. Fixes

| Bug | Fix | Where |
|---|---|---|
| UB-inout-001 | In `read_entire_buf`, when `tr_sys_file_read_at` returns false and no error is set (0 bytes read, i.e. EOF: file shorter than recorded), set `EIO` so the existing "Couldn't read '{path}': ..." path in `read_or_write_bytes` fires and `tr_ioRead` returns non-zero. Root cause UB-file_posix-004 is deliberately left unchanged (verify.rs relies on `num_read > 0`). `write_entire_buf` unchanged: its failure path always sets the error from errno. | `inout.rs` l.137 |
| UB-file_posix-002 | The condition of the user-space fallback in `tr_sys_path_copy` now calls the pure fn `p6_copy_fallback_errno(errno_cpy)`, true for 0, EXDEV, EINVAL, and also ENOSYS, EOPNOTSUPP, EPERM. | `file_posix.rs` l.745 (call), l.1914 (fn, after the mapped code) |
| UB-file_posix-001 | Before `return true` at the end of `tr_sys_path_copy`, if `errno_cpy` is neither 0 nor EXDEV (so `set_from_errno` was called for it) the error is cleared with `set_from_errno(0)` (code 0, empty message). Failure paths keep their error. | `file_posix.rs` l.831 |

## 2. Regression tests (all new, no existing test touched)

| Test | Bug | Before fix | After fix |
|---|---|---|---|
| `file_posix::p6_uc_tests::uc_copy_fallback_errno_predicate` | -002 | FAILED: "errno 38 must fall back" (ENOSYS), with the predicate in its original upstream form | ok |
| `file_posix::p6_uc_tests::uc_copy_fallback_success_leaves_no_error` | -001 | FAILED: "stale error after a successful copy: Invalid argument (22)" (copy of a 100 KB file to `/dev/null`: `copy_file_range` to a non-regular destination gives EINVAL, the fallback copy succeeds) | ok |
| `inout::p6_uc_tests::P6UcInoutTest_truncated_file_read_reports_error` | inout-001 | FAILED: `tr_ioRead` returned 0 after the data file was truncated to 8192 bytes (first 16 KiB block half missing) | ok (intact read still 0, truncated read non-zero) |

Run: `cargo test -p libtransmission p6_uc` in the worktree container. Before (tests added, fixes absent): 0 passed, 3 failed. After: 3 passed, 0 failed.
For -002 the real syscall cannot be forced to fail with ENOSYS/EOPNOTSUPP/EPERM, so the predicate is tested directly; the wiring is covered by the -001 test (it goes through the same condition with EINVAL).

## 3. Not fixed / notes

- UB-file_posix-004 (root of UB-inout-001) stays as is by decision in the triage.
- Behaviour change to be aware of: a torrent whose file is truncated behind the daemon now gets a "Couldn't read" log line and a non-zero `tr_ioRead` result (piece upload / piece test fails) instead of reading stale buffer contents. Callers (cache.rs read path, `tr_ioTestPiece`) already handle a non-zero error.

## 4. Unsafe count and gates

`scripts/count-unsafe.sh` (before -> after): `file_posix.rs` 40 unsafe / 38 SAFETY -> 40 / 38; `inout.rs` 18 / 19 -> 19 / 20 (one `unsafe { &*tor }` with SAFETY in the new regression test; no production unsafe added or removed). Total 4274 / 4258 -> 4275 / 4259, 0 MISSING. CI log: `ci-logs/ci-p6-uc.log` (main tree). Result: `CI PASSED` (fmt, clippy -D warnings, line-check OK for both files, count-unsafe 0 MISSING). Tests: 765 passed, 0 failed, 14 ignored over 57 binaries (baseline 762 / 0 / 14; +3 new tests).

## 5. Rows for the integrator

DEVIATIONS.md (kind `p6-fix` is new; use `platform` if the checker rejects it):

```
DEV inout.007 | crates/libtransmission/src/inout.rs | 137 | p6-fix | libtransmission/inout.cc:155 | P6 U-C, UB-inout-001: read_entire_buf sets EIO when tr_sys_file_read_at returns false with no error (EOF, file shorter than recorded), so tr_ioRead reports the failure instead of returning with stale buffer contents; upstream returns success silently.
DEV file_posix.103 | crates/libtransmission/src/file_posix.rs | 745 | p6-fix | libtransmission/file-posix.cc:474 | P6 U-C, UB-file_posix-002: the user-space copy fallback condition is p6_copy_fallback_errno (errno 0, EXDEV, EINVAL, and also ENOSYS, EOPNOTSUPP, EPERM) instead of the three-errno test, so copy_file_range failing on old kernels, NFS or under seccomp still copies.
DEV file_posix.104 | crates/libtransmission/src/file_posix.rs | 831 | p6-fix | libtransmission/file-posix.cc:397 | P6 U-C, UB-file_posix-001: when the user-space fallback finishes the copy, the error recorded for the failed copy_file_range (errno other than 0 and EXDEV) is cleared before returning true; upstream returns true with the error still set.
```

(Check the next free ids: the worktree base had inout.006 and file_posix.102 as last; adjust if other units added rows.)

UPSTREAM_BUGS.md: for each entry replace the `- status:` line:

```
UB-inout-001:        - status: fixed in P6 (U-C; read_entire_buf sets EIO on a 0-byte read, inout.rs [p6-fix]; regression test inout::p6_uc_tests::P6UcInoutTest_truncated_file_read_reports_error). write_entire_buf needs no change.
UB-file_posix-001:   - status: fixed in P6 (U-C; error cleared when the fallback copy succeeds, file_posix.rs [p6-fix]; regression test file_posix::p6_uc_tests::uc_copy_fallback_success_leaves_no_error)
UB-file_posix-002:   - status: fixed in P6 (U-C; fallback also for ENOSYS, EOPNOTSUPP, EPERM via p6_copy_fallback_errno, file_posix.rs [p6-fix]; regression test file_posix::p6_uc_tests::uc_copy_fallback_errno_predicate)
```
Also change `translated-as:` of each to `P6 fix (deviation ids above)`.

G3 for the integrator: `scripts/disk-compat.sh`, `scripts/swarm.sh` (seeding scenarios), `scripts/miri.sh file_posix`.
