# C36 UNS-15: core-utils local unsafe removed (records)

Commit 772457b6 "UNS-15: remove local unsafe in core-utils" holds the code, tests, logs and fixer note; this unit doc, the DEVIATIONS rows, the LEDGER notes and the DECISIONS line (D-4210) are in the "UNS-15: records" commit. Fixer note: `docs/audit/batches/C36/UNS-15-fixer-note.md`.

## What changed
- `utils.rs`: `tr_strlower/upper` use `make_ascii_lowercase/uppercase`; `tr_strv_sep__3/__4` use `slice::from_ref`; `tr_strv_strip` whitespace test is a `matches!`; `tr_htonll/ntohll` are `to_be/from_be` (unions deleted); `tr_env_get_string` uses `env::var_os`; `tr_env_key_exists` delegates to `tr_env_key_exists_cstr`; raw `tr_strv_to_buf` delegates to `tr_strv_to_buf_slice`.
- `platform.rs`: `getHomeDir` keeps the HOME check, then `std::env::home_dir()` instead of `getpwuid_r`; `PACKAGE_DATA_DIR` is a `&[u8]` literal.
- `crypto_utils.rs`: `tr_binary_to_hex(&[u8], out)` and `tr_hex_to_binary(&[u8], &mut [u8], n)`; raw `tr_rand_buffer_std` delegates to the slice form.
- `clients.rs`: `format_into` writes through a bounds-checked slice; printable test is a range check.
- `bitfield.rs`: `setAllTrue(&mut [u8])`, `rawCountFlags(&[u8], n)`, range fills via `slice::fill`.
- Kept with reason: `log.rs` raw `tr_logAddMessage` / `tr_logFreeQueue` (DEFERRED callers), `error.rs set__3` (raw form for benc/torrent_metainfo/variant_json), `platform.rs *ToBuf` (DC deletes it), curl init and `strerror_r` in utils.rs, raw wrappers in bitfield.rs, `tests/log_queue.rs` (raw list API).
- DEFERRED: none new beyond the BUG-49 note (callers in other tracks' files keep the raw forms).

## Rows added
- DEVIATIONS `DEV utils.111` (`tr_strlower/upper` ASCII-only, anchors at utils.rs:152, 168). Id 111 chosen because utils.109 and utils.110 are already named in code as no-equivalent tags (BUG-49) without DEV rows.
- DEVIATIONS `DEV platform.010` (`getHomeDir` via `std::env::home_dir`, anchor at platform.rs:166).
- Both anchor comment lines were missing and were added in this commit; no code change.
- LEDGER: notes appended to the `libtransmission/utils.cc` and `libtransmission/platform.cc` rows (core-utils U1, U3, U5, U6, U10-U12, U19 partial, U21).
- DECISIONS: D-4210.

## Tests
- Tests of touched modules, before and after the fix: bitfield 11, utils 38, platform 8, subprocess 7, crypto 21, log 6, clients 11, error 20, bug49 6, sliceApi 1, `--test log_queue` 1; all pass.
- No test removed or weakened. `utils_test`, `crypto_test`, `clients_test` now have 0 unsafe.

## Evidence
- `ci-logs/gr-C36-UNS-15-before.log`, `ci-logs/gr-C36-UNS-15-after.log` (in the worktree, committed in 772457b6).
- `ci-logs/gr-C36-UNS-15-checks.log`: fmt, clippy -D warnings, line-check, devcheck 0 findings (fixer run).
- Unsafe (`sh scripts/count-unsafe.sh`): TOTAL 3604 -> 3554 (-50). No module grew.
- Records-commit devcheck: see the report of this worker (run in docker after the rows were added).

## Plan
- `docs/audit/PLAN-units-unsafe.md` has no status marker convention for units, so UNS-15 is not marked there.
