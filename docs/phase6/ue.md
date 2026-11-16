# Phase 6 unit U-E: torrent creation and tracker names (UB-makemeta-001, UB-makemeta-002, UB-web_utils-001)

Branch `p6-ue`, worktree `target/wt/p6-ue`. Modules: `crates/libtransmission/src/makemeta.rs`, `web_utils.rs`. Source triage: `docs/phase6/U0-ub-triage.md` unit U-E.

Result: 2 bugs fixed (UB-makemeta-001, UB-makemeta-002), 1 left (UB-web_utils-001, triage premise wrong: not reachable). `web_utils.rs` is unchanged.

## 1. UB-makemeta-001 (fixed)

`blocking_make_checksums` ignored the result of `tr_sys_file_read`. When a file is shorter on disk than when the builder scanned it (or the read fails), `n_read` stays 0, `off` and `left_in_piece` never advance and the loop repeats forever.

Fix (`makemeta.rs`, tagged `// [p6-fix: UB-makemeta-001]`, 10 added Rust lines directly after the read call, before the `//| bufptr += n_read;` line): if `n_this_pass > 0 && n_read == 0`, set an `EIO` error ("unexpected end of file or read error while hashing") unless the read already set one, close the fd and return false. The `n_this_pass > 0` guard keeps legitimate zero-length files (they read 0 bytes and advance via the `off == file_size` branch) working. No `unsafe` added.

Regression test: `tests::p6_ue_regress::makemeta_checksums_of_truncated_file_report_error_instead_of_hanging` (builds a 100000-byte file, truncates it to 10 bytes after the scan, runs `make_checksums().get()` on a detached thread, 20 s deadline).
- Before the fix: FAILED, `left: Err(Timeout) right: Ok(true)` (the worker spins; test needs 20 s to fail).
- After the fix: ok (0.01 s).

## 2. UB-makemeta-002 (fixed)

`TorrentFile` ordered by the lowercase name only, so `a.txt` and `A.txt` in one folder compared equal and the `BTreeSet` kept only the first.

Fix (`makemeta.rs`, tagged `// [p6-fix: UB-makemeta-002]`, in the `Ord::cmp` glue, not in a line-mapped upstream line): when `cmp` found neither side less (equal lowercase names), compare the exact `subpath_` bytes as tie-breaker. `operator_lt` (the translated upstream line) is unchanged, so the order of names that do not collide is unchanged; colliding names are now both kept, upper case first (`A.txt` before `a.txt`, byte order). No `unsafe` added.

Regression test: `tests::p6_ue_regress::makemeta_keeps_files_whose_names_differ_only_by_case` (dir with `a.txt`, `A.txt`, `b.txt`; builder must list 3 files; returns early on a case-insensitive file system, so it is a real check on Linux/Docker only).
- Before the fix: FAILED, `left: 2 right: 3`.
- After the fix: ok.

## 3. UB-web_utils-001 (left, premise wrong)

The triage asked to confirm that `getSiteName` panics or misnames today and otherwise demote to LEAVE. It does neither through any reachable path:
- `getSiteName` has exactly one caller, `tr_urlParse` (`web_utils.rs` l.877). `tr_urlParse` first checks `urlCharsAreValid`, whose alphabet is ASCII only; a URL with raw non-ASCII bytes in the host returns `None` before the host is looked at (probe: `http://İ.EXAMPLE.CO.UK/` and `http://\u{212a}.EXAMPLE.CO.UK/` do not parse).
- The `else if` branch (host has an uppercase ASCII letter) calls `psl_str_to_utf8lower`. Its ASCII shortcut (`upstream/third-party/libpsl/src/psl.c`, `str_is_ascii` branch) copies the string and lowercases in place with `tolower`, so the length never changes. The ICU / libidn2 conversion that can change the length is only reached for non-ASCII input, which the caller has already rejected.
- Probes with mixed-case hosts and punycode labels before the registrable domain (`XN--MNCHEN-3YA.EXAMPLE.CO.UK`, three `XN--80AO21A` labels, `Xn--Fiqs8s.Example.COM`) give the correct site name (`EXAMPLE`, `Example`), no panic.

So the offset taken in the lowercased copy is always valid in the original `host`; the code only misbehaves for input that cannot arrive. Not fixed; the C++ behaviour is the same, and a fix would only matter if a future caller passes non-ASCII hosts. The anchor `// [upstream-bug: UB-web_utils-001]` stays.

A characterization test pins the premise (passes before and after, no code change): `tests::p6_ue_regress::web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host` (site names of mixed-case/punycode hosts; non-ASCII hosts refused).

## 4. Unsafe count (`scripts/count-unsafe.sh /w`)

No `unsafe` added in `makemeta.rs` or `web_utils.rs`. The test file `tests/p6_ue_regress.rs` has 2 `unsafe` blocks, each with a `// SAFETY:` line. `makemeta.rs` 5 unsafe / 5 SAFETY before and after; `web_utils.rs` 27 / 27 before and after; workspace 4274 → 4276 (the 2 test blocks), SAFETY 4258 → 4260, 0 MISSING.

## 5. Differential suites

- `scripts/difftest-lib.sh` (whole-program `transmission-create` runs, `tools/difftest/lib-programs.sh`): outputs are NOT expected to differ. The cases create torrents from single files and ordinary directories; none contains two names differing only by case (UB-makemeta-002), and none truncates a file while hashing (UB-makemeta-001). The fixed behaviours differ from the C++ reference only for those two inputs: C++ drops the second case-colliding file (Rust now keeps both) and C++ never returns on a truncated file (Rust returns an error, `transmission-create` exits non-zero).
- `scripts/difftest-parsers.sh`: `web_utils.rs` is unchanged, so outputs are expected identical to before.

## 6. Tests and CI

- New tests: 3 (`tests/p6_ue_regress.rs`, registered in `tests/mod.rs`, no line format, no ledger row). Existing tests untouched, none weakened or ignored.
- CI log: `ci-logs/ci-p6-ue.log` (main tree). Result: `CI PASSED`: 765 passed (baseline 762 + 3 new), 0 failed, 14 ignored (unchanged); fmt, clippy -D warnings and line-check pass; count-unsafe TOTAL unsafe=4276 / SAFETY=4260, 0 MISSING (baseline 4274 / 4258; the +2 are the two SAFETY-noted blocks in the new test file).

## 7. Rows for the integrator

DEVIATIONS.md (append; category `p6-fix`). Anchors are `// [p6-fix: ...]` comments in the code, not `// [deviation: ...]`:

```
DEV makemeta.300 | crates/libtransmission/src/makemeta.rs | 818 | p6-fix | libtransmission/makemeta.cc:205 | [p6-fix: UB-makemeta-001] added a no-progress check after the ignored tr_sys_file_read in blocking_make_checksums: n_this_pass > 0 && n_read == 0 sets an EIO error (if the read set none), closes the fd and returns false (a read that failed with EINTR is retried instead, review R2 UE-1); upstream spins forever on a truncated or unreadable file.
DEV makemeta.301 | crates/libtransmission/src/makemeta.rs | 537 | p6-fix | libtransmission/makemeta.cc:53 | [p6-fix: UB-makemeta-002] the Ord glue of TorrentFile breaks a lowercase-name tie with the exact subpath_, so files whose names differ only by case are both kept (upstream std::set drops the later one); operator_lt and the order of non-colliding names are unchanged.
```

UPSTREAM_BUGS.md (append, same style as the existing CORRECTION lines at the end of the entry block):

```
FIXED-IN-P6 UB-makemeta-001 | fixed in Phase 6 unit U-E (branch p6-ue): blocking_make_checksums now reports an error and returns false when a non-empty read makes no progress; regression test tests::p6_ue_regress::makemeta_checksums_of_truncated_file_report_error_instead_of_hanging (hangs before, passes after). status: fixed in P6.
FIXED-IN-P6 UB-makemeta-002 | fixed in Phase 6 unit U-E (branch p6-ue): TorrentFile ordering uses the exact subpath as tie-breaker, both case-colliding files are kept; regression test tests::p6_ue_regress::makemeta_keeps_files_whose_names_differ_only_by_case (2 files before, 3 after). status: fixed in P6.
CORRECTION UB-web_utils-001 | triage premise checked in Phase 6 unit U-E: not reachable. getSiteName's only caller tr_urlParse rejects non-ASCII hosts (urlCharsAreValid), and libpsl's ASCII path of psl_str_to_utf8lower lowercases in place without changing the length, so the offset is valid in host; neither the mis-cut nor the panic can happen. status: open, left as upstream (LEAVE); pinned by tests::p6_ue_regress::web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host.
```

LEDGER.csv: no line moved or added in the mapped part of `makemeta.rs` / `web_utils.rs`; added Rust lines sit between existing `//|` comments (line-check passes, see CI log). No ledger note needed beyond the tagged anchors.

## Review R2 follow-up (UE-1, UE-2)

- UE-1: `tr_sys_file_read` does not retry on EINTR; the no-progress check now clears the error and retries when it holds EINTR, so only a real EOF or read error aborts hashing (as the unfixed loop effectively retried EINTR).
- UE-2: the stale comment above the `TorrentFile` Ord glue now says ordering is operator_lt with the exact `subpath_` tie-break and equality is `cmp() == Equal`.
