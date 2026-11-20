# PORT-02d libpsl, 1:1 form (B81, worker 81-3)

Base: `port` 18ad6163 (code 4c4da3c4). Branch `B81-P02d`. Files: `crates/libtransmission/src/web_utils.rs`, `crates/libtransmission/src/tests/p02d_psl_regress.rs` (new), `crates/libtransmission/src/tests/mod.rs` (one line). Logs: `ci-logs/B81-P02d-*.log`.

## What changed
- `mod psl_port` and the wrappers `psl_ace`, `psl_to_lower`, `psl_registrable_domain` moved (whole items, byte-identical) from the middle of web_utils.rs to the end of the file, because a `//@ upstream:` section ends only at the next marker and the rest of the `web-utils.cc` section follows the old place. Line-check allows one section per upstream file, so the two libpsl sections sit inside `mod psl_port { ... }` (marker comments are free) after the `web-utils.cc` text.
- Two new sections: `//@ upstream: third-party/libpsl/src/lookup_string_in_fixed_set.c` (273 lines) and `//@ upstream: third-party/libpsl/src/psl.c` (2048 lines), every C line as `//|`, 2321 `//|` lines added, 0 removed (the existing `//|` lines of web_utils.rs are untouched). line-check rc 0, 4 sections, 2911 lines (`B81-P02d-linecheck.log`).
- Production tokens unchanged. `B81-P02d-codediff.log` is not empty, because items moved: 176 non-comment lines added at the new place, 176 removed at the old place. Sorted added vs sorted removed (`B81-P02d-codediff-sorted.log`) is 0 bytes: the same lines, blank lines included.
- Reordering inside `mod psl_port` (whole items): `LIST` (under `#include "suffixes_dafsa.h"`, psl.c:159), `EXCEPTION` and `WILDCARD` (under their `#define`s) and `table()` (after `LookupStringInFixedSet`) moved ahead of `punycode_label`/`to_ace`, because they sit in the other C section or earlier in C order. The mod closes after `registrable_offset` (psl.c:1147); `psl_registrable_domain` (wrapper) follows, `psl_to_lower` under `psl_str_to_utf8lower` (psl.c:1793), `psl_ace` last.
- Pairing: `punycode_label` under `punycode_encode` (psl.c:409-510, constants, `encode_digit`, `adapt` nested in the same order as C, statement by statement); `to_ace` is not a port of `domain_to_punycode` (psl.c:562, loaded files only, psl.c:796, no lowercasing): it follows psl-make-dafsa's `encode('idna')` (psl-make-dafsa:591) and lowercases, tagged `[gap: Rust-only]`; `is_public_suffix` and `registrable_offset` statement by statement. Two swaps keep `// [gap: Rust-only] psl.c:N` references (the `n, delta, bias` initialisation after the basic code points, psl.c:429-433; the `nlabels == 255` check after the count, psl.c:848-849).
- C lines with no Rust counterpart carry `// [no-equivalent: ...]` (DAFSA walk, vector/suffix_init/psl_strdup, libidn/libicu wrappers, type filters ICANN/PRIVATE/NO_STAR_RULE, file/context API, version/metadata API, cookie API). Rust with no C counterpart carries `// [gap: Rust-only]`: `table()` (stands in for the compiled fixed set, built like psl-make-dafsa), the NUL cut of the wrappers, the `rest.is_empty() || rest == b"m"` shortcut in `is_public_suffix`, `to_ace`, `psl_ace` (oracle test hook).

## Test mapping: libpsl test -> Rust test, or reason
Expected values are read from the C test sources (file:line in the test comments), not from our output and not from the oracle. `is_public_suffix` is private to `mod psl_port`; the tests use `psl_registrable_domain` (None exactly when the name is a public suffix, at most 8 labels) after dropping one leading '.' as psl.c:841-842 does. No visibility changed.
| C | Rust (`tests/p02d_psl_regress.rs`) |
|---|---|
| test-is-public.c table, first loop (:60-87, :97-106) | `p02d_is_public_suffix_table` |
| test-is-public.c second loop, `psl_is_public_suffix2(... PSL_TYPE_ANY\|PSL_TYPE_NO_STAR_RULE)` (:109-118) | not applicable: `NO_STAR_RULE`, `ICANN`, `PRIVATE` types are not ported (only the any-type lookup the caller uses) |
| test-is-public.c NULL row (:83), `psl_is_public_suffix(NULL, ..)`, `psl_registrable_domain(NULL/psl, NULL)`, `psl_is_public_suffix2(NULL/psl, NULL)` | not applicable: a Rust slice cannot be NULL, no context argument |
| test-is-public.c `psl_load_file(PSL_FILE)`, `psl_suffix_count`, `psl_free`, `psl_load_fp`, `psl_check_version_number`, `psl_get_version`, `psl_dist_filename`, `psl_builtin_*`, `psl_suffix_*_count`, `psl_unregistrable_domain` | not applicable: file/context/metadata API not ported; PSL_FILE is `list/public_suffix_list.dat`, the data the builtin list is generated from, so `psl_builtin()` stands in (header comment of the test file) |
| test-is-public.c `psl_str_to_utf8lower` calls (:144-160) | `p02d_str_to_utf8lower_ascii_and_non_ascii` (the C calls assert nothing; the Rust asserts the psl.c:1804-1816, 1980 behaviour: ASCII lowercased, non-ASCII fails without libicu/libidn) |
| test-is-public.c `psl_registrable_domain(psl, "www.example.com")` (:178, result not checked) | `p02d_registrable_domain_www_example_com` (expected 4 is derived from test_psl.txt:33 and test-is-public.c:60, not from a C assertion) |
| test-is-public.c special rows `.`, `""`, unknown TLD | `p02d_special_cases_are_public` (also in the tables) |
| test-is-public-builtin.c table (:60-93), first loop (:102-111) | `p02d_is_public_suffix_builtin_table` |
| test-is-public-builtin.c second loop (NO_STAR_RULE), `psl_builtin_file_time`, `psl_builtin_sha1sum` | not applicable: type variant and list metadata not ported |
| test-is-public-all.c `test_psl_entry` over every rule of `public_suffix_list.dat`, PSL_TYPE_ANY columns (:111-135, :163-200) | `p02d_is_public_suffix_all_rules` (asserts more than 8000 rules ran) |
| test-is-public-all.c ICANN/PRIVATE/NO_STAR columns (:82-109), contexts from `psl.dafsa`, `psl_ascii.dafsa`, `psl_latest` (:140-160) | not applicable: types not ported; DAFSA files are built at test time by psl-make-dafsa, no runtime list loading in the Rust (the data is the same list) |
| test-registrable-domain.c fixed rows with a context (:112-147: `www.øyer.no`, `whoever.forgot.his.name`, `forgot.his.name`, `his.name`) | `p02d_registrable_domain_fixed_cases` |
| test-registrable-domain.c NULL context / NULL domain rows (:104-109) | not applicable: no NULL, no context |
| test-registrable-domain.c uppercase O-slash (:114-116, WITH_LIBICU) and ISO-8859-15 rows (:121-125, WITH_LIBIDN/LIBIDN2/LIBICU) | not applicable: need a runtime IDN library; the bundled upstream build links none (psl_to_lower fails for non-ASCII, asserted in `p02d_str_to_utf8lower_ascii_and_non_ascii`) |
| test-registrable-domain.c 254..257-byte labels (:128-138) | `p02d_registrable_domain_long_labels` |
| test-registrable-domain.c `PSL_TESTFILE` loop over `list/tests/test_psl.txt` (:149-188), 78 `checkPublicSuffix` rows | `p02d_registrable_domain_test_psl_txt` (the file is `include_str!`, rows parsed like the sscanf formats, exact count 78 asserted) |
| common.c `run_valgrind` | not applicable: harness helper |
| test-is-cookie-domain-acceptable.c | not applicable: tests `psl_is_cookie_domain_acceptable`, the cookie API is not ported |
| `fuzz/`, `list/tests/` JS and python | not applicable: fuzz harnesses and Mozilla JS tests, no Rust counterpart; the `test_psl.txt` data of `list/tests/` is used above |

## Tests before / after
- Before (code as at base; test files unchanged): `--lib psl` 6 (`uns24_psl_oracle`), `--lib web_utils` 6.
- After (`B81-P02d-test-psl-after.log`, `B81-P02d-test-web-utils-after.log`): `--lib psl` 15 passed (6 oracle + 9 new), `--lib web_utils` 6 passed. All 9 new tests pass on the code as it is; no finding.
- Changed lines of existing tests: none (`tests/mod.rs` gets one `pub mod p02d_psl_regress;` line; `uns24_psl_oracle.rs`, `web_utils_test.rs` unchanged).
- clippy `-p libtransmission --all-targets -D warnings` rc 0, `cargo fmt --all --check` rc 0, devcheck rc 0 (logs `B81-P02d-clippy.log`, `-fmt.log`, `-devcheck.log`).

## Unsafe (D-685, grep of `unsafe` outside `//` lines)
web_utils.rs: production 4 before, 4 after; test 0 / 0. p02d_psl_regress.rs: 0 (new). `scripts/count-unsafe.sh`: web_utils.rs 4 unsafe, 4 SAFETY.
