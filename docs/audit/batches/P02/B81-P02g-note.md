# PORT-02g utfcpp `replace_invalid`, 1:1 form (B81, worker 81-7)

Base `port` 18ad6163. File `crates/libtransmission/src/shim/utf8.rs`. Logs `ci-logs/B81-P02g-*.log`.

## What changed
- Two line-check sections: `third-party/utfcpp/source/utf8/core.h` (whole file, 492 lines) and `third-party/utfcpp/source/utf8/unchecked.h` (whole file, 287 lines); `line-check` rc 0, 2 sections, 779 lines. Every ported Rust line stands under its C++ line; C++ with no Rust counterpart carries `// [no-equivalent: ...]`, Rust with no counterpart `// [gap: Rust-only] ...`.
- `checked.h` is not a section: the shim ports `utf8::unchecked::replace_invalid` (doc comment, caller `utils.rs`); checked.h `replace_invalid` differs only by calling `utf8::append`, which has the same body as `internal::append`.
- Production tokens unchanged. Moves (whole items, byte-identical, forced by C++ order): `enum UtfError` (now under core.h:160) and `pub const REPLACEMENT_MARKER` (now under unchecked.h:85). Proof: `-codediff.log` holds exactly those moved lines (11 removed, the same 11 added); `-codediff-sorted.log` sorted added == sorted removed; the sorted non-comment lines of the whole file are equal before/after (md5 identical).
- In-function orders that differ and carry a `[gap]` note: `decode_sequence` merges `get_sequence_1..4` (placed under 244); `validate_next` tests surrogate/range before overlong with the overlong branch inverted (core.h:283-294).
- New `src/tests/p02g_utf8_regress.rs` (5 tests), `src/tests/fixtures/utfcpp_utf8_invalid.txt` (byte-identical copy of `utfcpp/tests/test_data/utf8_invalid.txt`), one line in `src/tests/mod.rs`. The 3 shim tests and `tests/utils_test.rs` are unchanged.

## Test mapping: utfcpp test -> Rust test, or reason
| utfcpp | Rust |
|---|---|
| `test_checked_api.h:188-198` CheckedAPITests.test_replace_invalid | `checked_api_test_replace_invalid` |
| `test_unchecked_api.h:186-196` UnCheckedAPITests.test_replace_invalid | `unchecked_api_test_replace_invalid` |
| `test_cpp11.cpp:103-111`, `test_cpp17.cpp:59-67`, `test_cpp20.cpp:59-67` test_replace_invalid (string, string_view, u8string) | `cpp11_17_20_api_test_replace_invalid` |
| `unchecked.h:85` default marker `mask16(0xfffd)` (two-argument overloads used by negative.cpp:48) | `default_replacement_marker_is_fffd` |
| `negative.cpp:17-58` over `test_data/utf8_invalid.txt` (INVALID_LINES at :8) | `negative_test_data_lines` (268 pieces incl. the empty one after the last `\n`; 68 invalid lines; validity via "replace_invalid returns the line unchanged", result checked with `str::from_utf8`) |
| `apitests.cpp` | includes the four test headers only; no case of its own |
| `validate_next` / `sequence_length` / `is_overlong_sequence` cases | no direct test in utfcpp; the functions are private to `shim::utf8` and the library reaches them only through `replace_invalid`, as the cases above do |
| `test_find_invalid`, `test_is_valid`, `test_starts_with_bom`, `test_append*`, `test_next/peek_next/prior/advance/distance`, `test_utf8to16/utf16to8/utf8to32/utf32to8`, `test_*_iterator.h`, `test_cpp*` non-replace cases | not applicable: functions not ported (no `find_invalid`, `is_valid`, UTF-16/32, iterators, BOM in the shim; no caller) |
| `noexceptionstests.cpp` | not applicable: tests the exception-free `checked` API paths (`next`, `append`, `utf8to*`); no `replace_invalid` case |
| exceptions of `checked.h` | not applicable: the shim has no checked API |
Expected values come from the cited lines, not from our output. All 5 new tests pass on the unchanged production code: no finding.

## Tests before / after
`cargo test -p libtransmission --lib -- shim::utf8 utils_test p02g_utf8` (`-test-after.log`): 41 passed. Before: 36 (3 shim tests + 33 utils_test, same run minus the 5 new). No existing test changed, none removed; changed existing test lines: none.
clippy `-p libtransmission --all-targets -D warnings` rc 0, `cargo fmt --all --check` rc 0 (utf8.rs and the new test were rustfmt-formatted, which indents the `//|` lines inside function bodies; line-check ignores indentation), devcheck rc 0.
`tests/mod.rs` is hand-ordered (the generator output is stale against the ledger), so the one line was added by hand before `rw10_webseed_golden`.

## Unsafe
`utf8.rs`: production 0 / 0, test 0 / 0 (before / after); new test file 0.
