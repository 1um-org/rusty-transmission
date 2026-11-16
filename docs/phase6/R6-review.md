# Phase 6 review R6: p6-u16 (Result pilot and own crc32c, D-605)

Reviewed with `git diff $(git merge-base port p6-u16)..p6-u16` (base 064457c, branch commit 4421cae); worktree `target/wt/p6-u16`. Files read in full diff: subprocess_posix.rs, file_capacity.rs, crypto_utils.rs, torrent.rs, rpcimpl.rs (call sites), tests/subprocess_test.rs, `docs/phase6/u16.md`; also consulted: file_posix.rs `tr_sys_path_get_info`, `upstream/third-party/madler-crcany/crc32iscsi.c`, `tools/devcheck/devcheck.py`, `scripts/count-unsafe.sh`, `DEVIATIONS.md` header and rows. Tests were not re-run; `ci-logs/ci-p6-u16.log` ends with CI PASSED (summed `test result` lines: 794 passed / 0 failed / 14 ignored). `scripts/count-unsafe.sh` run on the worktree: crypto_utils.rs 18 → 20, file_capacity.rs 16, subprocess_posix.rs 22, TOTAL 4149 → 4151, 0 MISSING. The CRC-32C constants were re-derived with an independent bitwise Python implementation.

Totals: 0 HIGH / 2 MEDIUM / 3 LOW. Verdict: no correctness defect found; fix the two MEDIUMs (mechanical) before integration.

## What was checked and found fine

- Error paths, `tr_sys_path_get_capacity` (file_capacity.rs:745-790): the old `local_error` workaround is replaced by one fresh `tr_error`. Every path (`tr_sys_path_get_info` failure, ENOTDIR, EINVAL) still sets the same code via `set_from_errno`, and the info-failure path still gets its error from `tr_sys_path_get_info`, which sets it only when `!ok` (file_posix.rs:257-260). Success never wrote to the error before, so dropping the caller's error object changes nothing.
- Error paths, `tr_spawn_async` (subprocess_posix.rs:216-321): the signal, pipe, fcntl, fork failures each call the same `set_system_error(..., errno, msg)` with the same message, then `Err(error)`. The child-error path in `tr_spawn_async_in_parent` (`set_system_error(child_errno, "Child process setup")`) is unchanged. The `n_read == 0` and "read failed" paths still return Ok, as the old `true`. `tr_spawn_async_in_child` stays `bool`.
- RPC `free-space` (rpcimpl.rs:4920-4945): on `Err(e)` the code sets `error = e` and `capacity = None`, so `size-bytes` and `total_size` are -1, `path` is echoed, and `error.operator_bool()` gives SYSTEM_ERROR with `tr_strerror(code)`, as before. The getter at rpcimpl.rs:4020 uses `Result::unwrap_or(default)`, which discards the error exactly as the old `Option` did. `errno` save/restore unchanged.
- torrent.rs:3722: only the call line and one added `error = e;` line changed; the `//|` lines and the warning that uses `error` are untouched. No other caller exists: grep shows `file.rs:259` and `subprocess.rs:24` are plain re-exports (the brief listed file.rs as a caller; it needs no edit), and `peer_mgr.rs` calls only `tr_crc32c`, whose signature is unchanged.
- Line mapping: in all of the changed files the `//|` and `// <upstream>` lines are kept in order (only Rust lines were replaced or added; `// [deviation]` and `// [no-equivalent]` marker lines were added or retagged). The `use tr_crcany_sys::*;` line (mapped to `#include <crc32iscsi.h>`, crypto_utils.rs:586) is replaced by a `[no-equivalent]` comment, not dropped.
- CRC-32C correctness (crypto_utils.rs:986-1016): table built in const with `0x82F6_3B78`, 8 reflected steps per entry; `crc = !fold(!0, |c, b| (c >> 8) ^ T[(c ^ b) & 0xff])` is the standard init/xorout 0xFFFFFFFF. Python bitwise check: 32 zeros 0x8A9136AA, 32 0xFF 0x62A8AB43, ascending 0x46DD794E, descending 0x113FDB5C, "123456789" 0xE3069283, empty 0, iSCSI 48-byte PDU 0xD9963A56, all equal to the test constants.
- C oracle semantics: `crc32iscsi_byte` (upstream/third-party/madler-crcany/crc32iscsi.c:378-387) returns 0 for a NULL pointer and for len 0 returns `crc` (0 here). The Rust null check (crypto_utils.rs:1012) therefore matches the C function for the only input the code passes (crc 0). `from_raw_parts` precondition (non-null, aligned for u8, len <= isize::MAX) holds; the C byte loop has the same contract.
- Tests: none weakened. `subprocess_test.rs` changes are only the call expression (`match` giving the same `ret` and `error`); every assertion is unchanged. No test added `#[ignore]`; ignored count unchanged at 14. Added tests: 4 crc32c (crypto_utils.rs:1069-1140) and 3 capacity (file_capacity.rs:795-825). The vectors are RFC 3720 B.4 plus "123456789", empty/null, unaligned offsets 0..8 for len 0..=64, and four 1 MiB random buffers. Each test compares Rust to the C oracle as well as to a constant.
- Unsafe per module: subprocess_posix.rs 22 → 22, file_capacity.rs 16 → 16; crypto_utils.rs production code unchanged (one FFI `unsafe` became one `from_raw_parts` `unsafe`, both with SAFETY). Each `unsafe` has a SAFETY note directly above (crypto_utils.rs:1015, and the oracle notes at 1074 and 1109). rpcimpl.rs and torrent.rs gained no `unsafe`.
- Test-module wiring: `p6_u16_tests` modules are `#[cfg(test)]` inside the source files; `lib.rs` and `tests/mod.rs` are untouched.

## Findings

### R6-1 MEDIUM: test-oracle `unsafe` raises crypto_utils.rs from 18 to 20 (Z2 says no module grows)
`crates/libtransmission/src/crypto_utils.rs:1075` and `:1110` (both inside `mod p6_u16_tests`, starting at :1069)

`scripts/count-unsafe.sh` counts every `unsafe` in `src/`, test code included, so `crypto_utils.rs` grows 18 → 20 while its production code is unchanged. The two unsafe are the C oracle calls (`tr_crcany_sys::crc32iscsi_byte`); an FFI call cannot be made without `unsafe`. The script excludes only `shim/` and `tr-*-sys` crates, so the count cannot be kept at 0 growth by moving the oracle elsewhere in `src/` without the file itself counting.
Fix: move `mod p6_u16_tests` out of crypto_utils.rs into a new `crates/libtransmission/src/tests/crc32c_test.rs` (it uses `crate::crypto_utils::tr_crc32c` and `tr_crcany_sys` directly). Register it through the generator, not by hand: `tests/mod.rs` is `@generated` by `tools/gen-mods/gen_mods.py` from LEDGER.csv (check that script for the row it needs). Then crypto_utils.rs is back to 18. The TOTAL still reads 4151 because the oracle stays in `src/`; COORD decides whether test-only `unsafe` in a new non-worklist file is acceptable under Z2, and records it as such. Do not move the oracle into `shim/` or a `tr-*-sys` crate to hide the count.

### R6-2 MEDIUM: the DEVIATIONS rows in `docs/phase6/u16.md` would fail `devcheck.py` as written
`docs/phase6/u16.md` "Rows for the integrator"; the tags they must anchor are at `crates/libtransmission/src/crypto_utils.rs:1011`, `file_capacity.rs:744`, `subprocess_posix.rs:155` and `:215`

Four concrete defects, each a devcheck check:
1. Category `p6-refactor` is not in `CATS` (`tools/devcheck/devcheck.py:7`, check b-category). Use `replaced-library` for crc32c and `compile` for the two Result changes, as the existing rows do.
2. The third field must be a Rust line number (every existing row has one, e.g. `DEV crypto_utils.006 | ... | 301 |`), not function names. Use the tag lines above.
3. `libtransmission/crypto-utils.cc:988` is out of range: the upstream file has 269 lines (check e-locator, `devcheck.py:113-119`). `tr_crc32c` is at `upstream/libtransmission/crypto-utils.cc:244`. The other two locators are in range; `tr_spawn_async` starts at subprocess-posix.cc:115 and `tr_sys_path_get_capacity` at file-capacity.cc:513, so the doc's :155 and :515 are inside the function bodies and acceptable, but function starts are preferred.
4. `file_capacity.001` stays an active row, yet its tag is gone from the code (file_capacity.rs:748 now says "replaces file_capacity.001"). Check c-anchor reports "no anchor". The ledger is append-only (`DEVIATIONS.md:20`), so do not delete the row or write "superseded"; append `WITHDRAWN file_capacity.001 | <reason>` in the WITHDRAWN form used at DEVIATIONS.md:613.
Fix: rewrite the three rows as
`DEV crypto_utils.007 | crates/libtransmission/src/crypto_utils.rs | 1011 | replaced-library | libtransmission/crypto-utils.cc:244 | ...`,
`DEV file_capacity.002 | crates/libtransmission/src/file_capacity.rs | 744 | compile | libtransmission/file-capacity.cc:513 | ...`,
`DEV subprocess_posix.002 | crates/libtransmission/src/subprocess_posix.rs | 155 | compile | libtransmission/subprocess-posix.cc:115 | ...`,
and append the WITHDRAWN line for file_capacity.001. Then run `python3 -I tools/devcheck/devcheck.py <worktree>` and confirm no a-, b-, c-, e- failures for these ids.

### R6-3 LOW: `tr-crcany-sys` is still a normal dependency although only tests use it
`crates/libtransmission/Cargo.toml:15`

After this change the only users of `tr_crcany_sys` are the test oracle lines (crypto_utils.rs:1075, :1110) and the crate's own tests; no production code calls it (grep: no other `tr_crcany_sys` use). So the C crcany is still compiled and linked into release builds for no runtime reason.
Fix: move the line to a `[dev-dependencies]` section of `crates/libtransmission/Cargo.toml`. D-605 keeps the crate as the oracle, which a dev-dependency still satisfies. Re-run `cargo test` and `cargo build --release` to confirm.

### R6-4 LOW: `u16.md` overstates the length coverage of the matches-C test
`docs/phase6/u16.md` section 2 ("lengths 0..=64 at offsets 0..8 and 127..256"); test at `crates/libtransmission/src/crypto_utils.rs:1121-1130`

The test covers `0..=64` at offsets `0..8` (correct), but for lengths 127..256 it checks only `127, 128, 129, 255, 256` (line 1127). The `len.min(299)` on lines 1128-1129 is a no-op since `len <= 256` and the buffer is 300 bytes. The doc says the full range is covered.
Fix: either iterate `for len in 127..=256usize` (cheap, 130 C calls) and drop the `min`, or change the doc to list the five lengths. Prefer the loop: it is the "large inputs" coverage the brief asks for.

### R6-5 LOW: environment-dependent assertions in the capacity test
`crates/libtransmission/src/file_capacity.rs:799-805` (test `get_capacity_ok_on_existing_directory`)

`total > 0` and `free <= total` on `std::env::temp_dir()` assume a filesystem that reports a non-zero total. This holds on macOS and typical Linux tmpfs, but it can fail on some FUSE or container overlay mounts.
Fix: keep `free >= 0` and the Ok assertion; drop `total > 0` and `free <= total`, or assert them only when `total > 0`.

## Not findings (noted for the record)

- The C `crc32iscsi_byte` returns the standard CRC-32C for initial crc 0 (the crate's own `tests/link.rs` checks "123456789"), so the oracle comparisons are against a valid reference, not against itself.
- `tr_crc32c` with a non-null pointer and count 0 returns 0 in both implementations.
- `tr_spawn_async` now allocates a `tr_error` on every call, including the success path. One allocation-free value on each spawn is negligible and no behaviour depends on it.
- Callers in the worklist files (torrent.rs, rpcimpl.rs) have no new `unsafe`; the rpcimpl and torrent counts are unchanged.
