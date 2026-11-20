# PORT-02e crc32c: C lines of madler-crcany crc32iscsi.{h,c} (B81, branch B81-P02e)

Base `port` 18ad6163. File: `crates/libtransmission/src/crypto_utils.rs`. Logs: `ci-logs/B81-P02e-*.log`.

## What changed
- Two new line-check sections after `tr_rand_buffer_slice`: `//@ upstream: third-party/madler-crcany/crc32iscsi.h` (whole file) and `.../crc32iscsi.c` (whole file, 463 lines), each C line as `//|`. line-check rc 0, 4 sections, 1039 lines (`-linecheck.log`).
- Whole items moved, byte-identical, because one upstream file may have only one section and `crypto-utils.cc` already is one: `CRC32C_TABLE`, `crc32c_table`, `tr_crc32c_slice` moved from inside the crypto-utils.cc section to the crc32iscsi sections. `tr_crc32c` (wrapper, its `//|` lines, `[deviation: crypto_utils.007]`) stays where it was. Production tokens unchanged: the code diff (`-codediff.log`, 48 lines) is only these moved items, and the sorted added vs sorted removed non-comment lines are equal (`-codediff-sorted.log`). The CRC32C_TABLE deviation comment line moved with the table.
- `tr_crc32c_slice` comment changed from `[no-equivalent: BUG-49 ...]` to `[gap: Rust-only] BUG-49 ...` (same text; it is Rust with no C counterpart).

## C lines: mapped / not mapped
| C (crc32iscsi.c / .h) | Rust | Status |
|---|---|---|
| .c:9-11 inner step `crc & 1 ? (crc >> 1) ^ 0x82f63b78 : crc >> 1` (crc32iscsi_bit) | `CRC32C_TABLE` const builder loop | mapped (the bit step builds the entries); rest of `_bit` (3-16, init/xorout, NULL) no-equivalent |
| .c:378-387 `crc32iscsi_byte` | `crc32c_table` (iterator fold) | mapped; NULL check (380-381) lives in `tr_crc32c`; Rust fixes init at 0xFFFFFFFF with `!` xorout, C passes the previous CRC and uses a pre-inverted table |
| .h:26-27 `crc32iscsi_byte` prototype | `crc32c_table` | mapped |
| .c:29-376 `table_byte`, `table_word` (generated tables) | `CRC32C_TABLE` computed at compile time | no-equivalent (values differ: the C tables fold the inversion in); `[gap: Rust-only]` note on the const |
| .c:1-2, 17-27 include, `crc32iscsi_rem`; .c:28 blank | none | no-equivalent (not ported, no caller) |
| .c:391-420 `crc32iscsi_word` | none | no-equivalent |
| .c:422-463 `multmodp`, `table_comb`, `x8nmodp`, `crc32iscsi_comb` | none | no-equivalent |
| .h:1-25, 28-35 comments, guard, includes, `_bit`/`_rem`/`_word`/`_comb` prototypes | none | no-equivalent |
| Rust `tr_crc32c_slice` | none in C | `[gap: Rust-only]` |
## Test mapping
The library ships no tests, and `crc32iscsi.c`/`.h` carry no check value or example (grep for `123456789`, `check`, `example`: only the header's prose). No `tests/p02e_crc32c_regress.rs` added: "no library tests". Existing tests unchanged: `tests/p6_u16_regress.rs` (4 crc32c tests, which include the RFC 3720 vectors and `123456789`), `crypto_utils.rs::bug49_slice_tests::crc32c_slice_matches_the_raw_form`. No test line changed.

## Tests before / after
Code unchanged (comment lines and moved items only, same tokens): `cargo test -p libtransmission --lib -- crc32c p6_u16` after: 8 passed, 0 failed (`-test-after.log`); same set before (8 passed, 0 failed, 1310 filtered out; run on detached 18ad6163, `-test-before.log`).
clippy `-p libtransmission --all-targets -D warnings` rc 0, fmt rc 0, devcheck rc 0 (`-clippy.log`, `-fmt.log`, `-devcheck.log`).
## Unsafe (grep `\bunsafe\b`, crypto_utils.rs)
before 2, after 2 (production 2, test 0 both).
