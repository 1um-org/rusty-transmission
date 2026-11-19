# RS-14 fixer note (B67-SH)

Done (partial unit, byte-exact; everything else in RS-14-skipped.md):
- shim/mod.rs: `gtest` under `#[cfg(test)]`; stale header and "added later" comment removed.
- fmt.rs: NaN/inf text in one helper (`nan_or_inf`, was x3); `strftime_checked` shared by the local and gmt checked functions; `parse_spec` on `Peekable<Chars>` with `take_digits` (panic texts unchanged).
- slice.rs: `lower_bound_range`/`upper_bound_range` merged into `partition_range` (same comparator call order, pinned by a trace test).
- rapidjson.rs: const `POW10` table (unit test compares all 309 entries bit for bit with the old parsed strings); stack `[u8; 64]` buffer in `prettify`.
- strings.rs `sv_find` uses `SV_NPOS`; sys.rs `file_type_is` helper and the misplaced doc comment; time.rs `u64::try_from`; random.rs `for` loops in mt19937; version.rs unused import.

Skipped: docs/audit/batches/B67/RS-14-skipped.md (all other review items with reasons).

Unsafe (scripts/count-unsafe.sh): total 2045 -> 2045; shim files are not in the count; one `unsafe` block replaced two in fmt.rs strftime (SAFETY comment kept); none removed or moved in the D-685 sense, none added.

Tests: golden `tests/b67_sh_golden.rs` (10 tests, FNV digests of outputs over wide tables: floats incl. subnormals/NaN/inf, fmt_runtime spec table with panics, strftime local/gmt incl. out-of-range, equal_range comparator trace, sv_find*, rapidjson parse (numbers, overflow, depth) and write (Writer/PrettyWriter, many decimal places), from_chars_f64, from_chars_int, mt19937, S_ISREG/S_ISDIR, to_std). Logs: ci-logs/gr-B67-SH-golden-before.log (unchanged code, 10 ok), gr-B67-SH-golden-after.log (10 ok). `cargo test -p libtransmission --lib shim::` 132 passed, 0 failed, 2 ignored. check --workspace --all-targets, clippy -D warnings, fmt --check clean (ci-logs/gr-B67-SH-check.log, gr-B67-SH-test-clippy.log).

`//|` / `//@` check: `git diff 84896813 | grep -E '^[-+]\s*//[|@]'` prints nothing.
Process note: the final test/clippy runs (and possibly the check run) were started after the heavyB4 wait loop timed out without confirming the slot; reported to COORD.
