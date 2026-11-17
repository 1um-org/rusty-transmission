# BUG-45 crypto and clients (C10)

## Changed
- crypto_utils.rs: `tr_rand_obj` and `tr_salt_shaker`/`tr_urbg` take a sealed `RandBytes` bound (ints, byte arrays) instead of `Copy`; no `mem::zeroed` (A12-B4). Call sites unchanged.
- crypto_utils.rs: `tr_ssha1_matches` compares in constant time (`ct_eq`) (A12-B8).
- crypto_utils.rs: `tr_rand_int(0) == 0` (UB-crypto_utils-001).
- crypto_utils_openssl.rs: EVP_MD_CTX_new null assert; digest-finish failure asserts; RAND_bytes in i32::MAX chunks (A12-B9).
- clients.rs: longest matching prefix wins (A12-B10); version bytes are u8 on every target (A12-B11); BitComet decoder guard for views under 10 bytes (UB-clients-003).
- UB-clients-001/004: unchanged (panic translation already in place).

## Rows added
- DEVIATIONS.md: crypto_utils.bug45-rand, crypto_utils.bug45-ssha1, crypto_utils_openssl.bug45-null, clients.bug45-prefix, clients.bug45-u8.
- UPSTREAM_BUGS.md: "Fixed in audit (BUG-45)" section (UB-crypto_utils-001, UB-clients-003, status note for 001/004).
- DECISIONS.md: D-1660..D-1664.

## Tests
- GR (regression, fail before / pass after): `Client.bug45_longest_prefix_wins`, `Crypto.bug45_rand_int_zero_is_zero`. Logs: ci-logs/gr-C10-BUG-45-before.log (2 failed), ci-logs/gr-C10-BUG-45-after.log (4 passed).
- `Client.bug45_blizzard_is_unsigned` passes before and after on this arm64 docker image (char is unsigned there, so it cannot show the x86 difference).
- `Crypto.bug45_ssha1_matches_equal_and_unequal`: equal and unequal results unchanged.
- Existing `Client.phase4_clientForId_equal_range_prefix_pairs` (sic) asserts the expected names for "-WT1386", "Mi'Y" and a no-match id; the first version of the fix broke it, so the fix selects the longest entry of the range that is an actual prefix of the key. Test kept unchanged.
- Module runs: `cargo test --lib crypto` and `--lib client`, clippy `-D warnings`, `cargo fmt --check`: see ci-logs/gr-C10-BUG-45-modules.log.

## Evidence
- unsafe count: crypto_utils.rs 18 -> 17; crypto_utils_openssl.rs 17 -> 17; clients.rs 3 -> 3.
