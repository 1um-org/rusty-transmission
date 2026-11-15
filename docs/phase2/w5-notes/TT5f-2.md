# TT5f-2: api-compat-test parts .02 and .03 (upstream tests/libtransmission/api-compat-test.cc 448-1364)

Outputs: crates/libtransmission/parts/api_compat_test.cc.02.rs.part (455 `//|` lines, constants 448-902) and crates/libtransmission/parts/api_compat_test.cc.03.rs.part (462 `//|` lines, 903-1364: remaining constants, namespace close, three TEST_F). Full assembly (.01 + .02 + .03) passes `line-check --upstream upstream`: OK, 1 section, 1364 lines.

## Counts (upstream 448-1364 vs Rust .02+.03)
- constexpr string constants: 38 upstream (.02: 30 raw-JSON constants; .03: 2 adjacent-literal constants and the rest), 38 Rust.
- TEST_F: 3 upstream (canConvertRpc, canConvertJsonDataFiles, canConvertBencDataFiles), 3 Rust.
- EXPECT_EQ: 3 upstream, 3 Rust. ASSERT_TRUE: 3 upstream, 3 Rust. EXPECT_TRUE / EXPECT_FALSE: 0 in range.
- Table rows: 74 (canConvertRpc) + 20 (canConvertJsonDataFiles) + 4 (canConvertBencDataFiles) = 98 entries, all translated (the script asserts the declared array sizes 74/20/4).

## Forms
- .02 raw-JSON constants: same form as .01 (`//|` block, then one `const NAME: &[u8] = sv!(r#"{` ... `}"#);`).
- .03 constants written as C adjacent string literals (`constexpr std::string_view X =` then `"d" "13:..." ...` pieces, `"e";`): per RULEBOOK 1.1 item 9 / strings-containers.md item 9, one literal on the statement's Rust line: `const X: &[u8] = b"...";`. Pieces are concatenated verbatim (no escapes other than `\xNN`, all < 0x80 or ASCII; checked). Each such constant is one long Rust line.
- `// clang-format off` / `// clang-format on` and the upstream `// TODO(ckerr): torrent-get with 'table'` comment: pipe-only lines (comments, no Rust line).
- `} // namespace`: `//| } // namespace` plus `// [no-equivalent: anonymous namespace; items are private]` (as .01's opening).
- `using Style = libtransmission::api_compat::Style;` (inside each TEST_F): `// [no-equivalent: already imported]`; Style comes from `use crate::api_compat::*` in part .01.
- `using TestCase = std::tuple<std::string_view, std::string_view, Style, std::string_view>;` -> `type TestCase = (&'static [u8], &'static [u8], Style, &'static [u8]);`.
- `static auto constexpr TestCases = std::array<TestCase, N>{ {...} };` -> `const TestCases: [TestCase; N] = [...];` (one Rust statement after the last `//|` line of the statement, as in .01). Each row `{ "name", Src, Style::TrX, Expected }` -> `(sv!("name"), Src, Style::TrX, Expected),`.
- `for (auto const& [name, src, tgt_style, expected] : TestCases)` -> `for &(name, src, tgt_style, expected) in TestCases.iter()` (Style is Copy, api_compat.rs:31-33).
- `auto serde = tr_variant_serde::json();` / `benc()`, `serde.inplace();` -> `let mut serde = ...; serde.inplace();`.
- `ASSERT_TRUE(parsed.has_value()) << name << ": " << serde.error_;` -> `ASSERT_TRUE!(parsed.is_some(); B(name), ": ", serde.error_);` (messages via `B(...)` as in crypto_test.rs; tr_error is Debug, error.rs:148-149).
- `libtransmission::api_compat::convert(*parsed, tgt_style);` -> `crate::api_compat::convert(parsed.as_mut().unwrap(), tgt_style);`.
- `EXPECT_EQ(expected, serde.to_string(*parsed)) << name;` -> `EXPECT_EQ!(expected, serde.to_string(parsed.as_ref().unwrap()); B(name));`.
- Non-rule forms: none. No `[deviation: test]` tag needed in this range.

## Signatures used (Rust definitions)
- `Style` struct: crates/libtransmission/src/api_compat.rs:31-33 (`pub struct Style(pub u8)`, derives Copy); `Style::Tr4`/`Style::Tr5`: api_compat.rs:24, 28.
- `convert(var: &mut tr_variant, tgt_style: Style)`: crates/libtransmission/src/api_compat.rs:1948.
- `tr_variant_serde::json()` / `benc()`: crates/libtransmission/src/variant.rs:1191 / 1181; `inplace(&mut self) -> &mut Self`: variant.rs:1218; `parse(&mut self, input: &[u8]) -> Option<tr_variant>`: variant.rs:2374; `to_string(&self, var: &tr_variant) -> Vec<u8>`: variant.rs:2412; `pub error_: tr_error`: variant.rs:1333.
- `sv!` macro: crates/libtransmission/src/shim/strings.rs:9 (`$s.as_bytes()`, const-evaluable).
- `TransmissionTest` fixture: crates/libtransmission/src/tests/test_fixtures.rs:234 (used by part .01's `ApiCompatTest` alias; no fixture member is used by these three tests).

## For the build-fix
- Constants in .02/.03 are private items in the anonymous-namespace equivalent, used by name within the same module (RULEBOOK 1.4). Nothing is `pub`.
- `TestCases` rows reference the constants from .01/.02/.03 by name; if the build-fix wants them `pub(crate)`, that is outside this task.
- Long single-line `b"..."` constants in .03 (ResumeBenc, LegacyResumeBenc) are intentionally one line; rustfmt may reflow them (no semantic change).
- The `using Style` tag assumes `use crate::api_compat::*;` from part .01 is kept.
