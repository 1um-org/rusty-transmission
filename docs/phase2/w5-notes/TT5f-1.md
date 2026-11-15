# TT5f-1: api-compat-test part .01 (upstream tests/libtransmission/api-compat-test.cc 1-447)

Output: crates/libtransmission/parts/api_compat_test.cc.01.rs.part (447 `//|` lines, `//@` line, includes, `ApiCompatTest` alias, anonymous namespace opening, 12 constants).

## Counts
- TEST_F: upstream 0 in range (0 in whole file's first 447 lines); Rust 0.
- EXPECT_/ASSERT_: 0 in range; Rust 0.
- Constants (`constexpr std::string_view`, raw `R"json(...)json"`): 12 upstream, 12 Rust, names identical (LegacySessionGetJson ... LegacyPortTestErrorResponse), bodies byte-identical (checked by script over 1-447).

## Form chosen for multi-line raw string constants (binding for parts .02/.03)
- All `//|` lines of the statement come first (from `constexpr ... = R"json({` through `})json";`), with no tag on the head/continuation lines (RULEBOOK 1.2 item 5 and the no-equivalent exception).
- Then ONE Rust statement after the last `//|` line: `const NAME: &[u8] = sv!(r#"{` newline, upstream body lines verbatim (indentation kept), `}"#);`. The opening `{` is on the `sv!(r#"` line and the closing `}` on its own line; the `"#` delimiter is safe because no body line contains `"#`.
- Form precedent: json_test.rs:129-160 (`const In: &[u8] = sv!("...")` after the `//|` block), variant_test.rs:720 (`sv!(r#"..."#)`).
- Items are private (anonymous namespace, RULEBOOK 2.3 row). `namespace {` / `{` carry `// [no-equivalent: anonymous namespace; items are private]`; the closing `} // namespace` belongs to part .03.

## Other forms used
- `using ApiCompatTest = ::libtransmission::test::TransmissionTest;` -> `pub type ApiCompatTest = TransmissionTest;` (RULEBOOK 2.3; test_fixtures.rs:234 `pub struct TransmissionTest`).
- `#include <libtransmission/api-compat.h>` -> `use crate::api_compat::*;`; quark.h -> `use crate::quark::*;`; variant.h -> `use crate::variant::*;`.
- `#include "test-fixtures.h"` -> `use super::test_fixtures::*;` and `use crate::shim::gtest::*;` (torrents-test precedent).
- `#include "gtest/gtest.h"` -> `// [no-equivalent: #include of gtest; see crate::shim::gtest]` (torrent_queue_test precedent).
- `#include <string_view>` -> standard-library no-equivalent tag.
- Non-rule form: none. No `[deviation: test]` tag needed in this range.

## Verification
- `line-check --upstream upstream` on the part with scaffold lines 449..end of the full-file scaffold appended: OK (1 section, 1364 lines).
- Part alone: `//|` line count 447 = range length.

## For the build-fix
- The constants are not `pub`; the tests in parts .02/.03 use them by name within the same module (cross-part names resolved by name, RULEBOOK 1.4).
- Signatures used by the constants: none (data only). Calls to api_compat/variant/serializer appear in parts .02/.03.
