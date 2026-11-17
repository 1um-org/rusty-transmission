# UNS-22: wildmat to a safe Rust port

Change: `tr_wildmat` (utils.rs) no longer calls the C `DoMatch`. It now takes `(text: &[u8], pattern: &[u8])`, applies the C string view (cut at the first NUL) and the `*` shortcut, and calls `wildmat_do_match`, a line-for-line port of wildmat.c `DoMatch` (ABORT = -1 kept, consecutive stars, `\` escape, `[...]` classes with `^` negation and `a-z` ranges, `]` first in a class). Reads past the end of a slice yield NUL, as the C string would, so malformed patterns (`foo[a-`, trailing `\`) end the scan instead of reading out of bounds. `char` signedness follows `c_char` for range compares. Callers in rpc_server.rs (address and host whitelists) pass `&addr` / `hostname_sz.sv()` and the whitelist entry directly; the NUL-terminated copies of the entries are gone. `tr-wildmat-sys` moved to `[dev-dependencies]` as the oracle.

Crate choice: no crate (plan step 3). No crate keeps wildmat's `[^...]` / `\` semantics (base/strings/pattern.cc upstream differs; glob crates differ on classes and escapes); the port is ~80 lines. Cargo.lock and vendor/ are unchanged.

Tests (src/tests/uns22_wildmat_oracle.rs, registered in tests/mod.rs): `wildmat_known_forms_match_c`, `wildmat_random_patterns_match_c` (400k random patterns over `*?[]^\-abc.` and high bytes, seed 0x5eed2022), `wildmat_random_with_nuls_match_c` (100k with embedded NULs), `wildmat_texts_derived_from_patterns_match_c` (200k, texts built from the pattern so matches are common), `wildmat_exhaustive_short_matches_c` (all patterns up to 4 chars x all texts up to 3 chars). The C oracle gets NUL-padded buffers truncated at the first NUL. All 5 pass. Module tests `-- utils rpc whitelist`: 56 passed, 0 failed, 2 ignored (pre-existing).

Unsafe (scripts/count-unsafe.sh): utils.rs 34 unsafe / 31 SAFETY before, 31 / 30 after (3 unsafe on the tr_wildmat line removed; the port has none). rpc_server.rs unchanged.

Records: no DEV row (behaviour unchanged; only the API shape and the removed C-string temp buffers; row rpc_server.153 keeps its other anchors). Decision D-2203.

Evidence: ci-logs/gu-C16-UNS-22-test.log (oracle), gu-C16-UNS-22-mod.log (module tests), gu-C16-UNS-22-lint.log (fmt, clippy -D warnings, line-check OK on utils.rs and rpc_server.rs, devcheck 0 findings).
