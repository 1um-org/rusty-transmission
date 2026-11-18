# UNS-15 fixer note (C36): core-utils local unsafe

Base `port` b48a2efc, branch C36-UNS15. Behaviour unchanged (C locale); no test removed or weakened.

## Changes
- `utils.rs`: `tr_strlower/upper` use `make_ascii_lowercase/uppercase` (U1; same in the C locale); `tr_strv_sep__3/__4` use `slice::from_ref` (U6); `tr_strv_strip` isspace is `matches!(ch, b' ' | b'\t'..=b'\r')` (keeps `\v`); `sv = &sv[..first_null]`; `tr_htonll/ntohll` are `to_be/from_be`, unions deleted (U5); `tr_env_get_string` uses `env::var_os` (key cut at first NUL as getenv saw it) (U3); `tr_env_key_exists` delegates to `tr_env_key_exists_cstr` (1 unsafe, `CStr::from_ptr`); raw `tr_strv_to_buf` delegates to `tr_strv_to_buf_slice` (1 unsafe, was 2); `tr_num_parse`/`__2` unused `begin_ch/end_ch` pointers dropped.
- `platform.rs`: `getHomeDir` HOME check kept, then `std::env::home_dir()` (replaces `getpwuid_r`, 3 unsafe); `PACKAGE_DATA_DIR` is a `&[u8]` literal.
- `crypto_utils.rs`: `tr_binary_to_hex(&[u8], out)`, `tr_hex_to_binary(&[u8], &mut [u8], n)` (`to_ascii_lowercase`, `is_ascii_hexdigit`); raw `tr_rand_buffer_std` delegates to `tr_rand_buffer_std_slice` (one generator now, 1 unsafe instead of 4).
- `clients.rs`: `format_into` writes through a bounds-checked slice (same text as shim `format_to_n`); isprint is `(0x20..=0x7e).contains`.
- `bitfield.rs`: `setAllTrue(&mut [u8])`, `rawCountFlags(&[u8], n)`, range fills via `slice::fill`.
- Tests: `utils_test` (strstr as window search, `c"..".to_bytes()`, `&buf`, empty view), `clients_test` (`tr_clientForId_buf`, NUL-split view), `crypto_test` (NUL-split view, slice compare in place of memcmp).
- Kept as is, with the reason: `log.rs` (raw `tr_logAddMessage` and `tr_logFreeQueue` serve DEFERRED callers; test `tzset` is `unsafe fn` in libc, no safe form); `error.rs set__3` (raw form for benc/torrent_metainfo/variant_json); `platform.rs:349` `*ToBuf` (DC deletes it); `utils.rs` curl init, `strerror_r`; `bitfield.rs set_raw/set_from_bools` raw wrappers; `tests/log_queue.rs` (exercises the raw list API, still public).
- DEFERRED: none new beyond BUG-49 note (callers in other tracks' files keep the raw forms).

## Evidence
- `ci-logs/gr-C36-UNS-15-before.log` / `-after.log`: bitfield 11, utils 38, platform 8, subprocess 7 (needs `cargo build --bin subprocess-test` first), crypto 21, log 6, clients 11, error 20, bug49 6, sliceApi 1, `--test log_queue` 1: all pass before and after.
- `ci-logs/gr-C36-UNS-15-checks.log`: fmt, clippy -D warnings (libtransmission --all-targets), line-check (utils, platform, crypto_utils, clients, bitfield, utils_test, crypto_test, clients_test), devcheck 0 findings.
- Unsafe (`scripts/count-unsafe.sh`): TOTAL 3604 to 3554 (-50). After: utils.rs 6 (was 23), platform.rs 1, crypto_utils.rs 2, clients.rs 1, bitfield.rs 2, error.rs 1, log.rs 4; utils_test/crypto_test/clients_test 0 (were 5/4/3). No module grew.

## Suggested records
- DEV: utils.001 style row for U1 (ctype in 8-bit locales is now ASCII-only) and platform `getHomeDir` via std `home_dir`; LEDGER: core-utils U1, U3, U5, U6, U10-U12, U19 (partial), U21.
