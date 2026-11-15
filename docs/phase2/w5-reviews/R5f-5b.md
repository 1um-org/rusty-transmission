# R5f-5b review: api_compat_test.rs (completes R5f-5)

Scope: crates/libtransmission/src/tests/api_compat_test.rs against upstream/tests/libtransmission/api-compat-test.cc. rpcimpl.rs not in scope.

Verdict: SIGN-OFF for api_compat_test.rs (no findings).

## Range read
- Rust rs 1-60 read directly (header, fixtures, first constants); rs 1725-2353 read line by line (end of constants, namespace close, three TEST_F). rs 60-1725: constant declarations and names read via grep/listing; bodies verified by script (below).
- Upstream 903-1364 read line by line (benc constants, three TEST tables and bodies).

## String constants (script-verified)
- Script: scratchpad/r5f5b/cmp.py (48 `R"json(...)json"` constants, body compared exactly) and scratchpad/r5f5b/benc.py (LegacyResumeBenc, ResumeBenc: adjacent C literals concatenated and hex-escape-decoded, compared as bytes with Rust `b"..."`).
- Result: 48/48 identical (names, no missing/extra); 2/2 benc identical, 2149 bytes each. Total 50 constants, all byte-identical.
- Declaration order identical to upstream (50 names, diff empty).

## Test tables and bodies
- Script scratchpad/r5f5b/rows.py: upstream 98 table rows (74 RPC, 20 JSON, 4 benc) vs Rust code rows: 74/20/4 identical in name, source, style, expected; mirror `//|` rows also identical.
- canConvertRpc, canConvertJsonDataFiles, canConvertBencDataFiles: fixtures (serde json/benc, inplace() where upstream has it), loop form, ASSERT_TRUE (3, with the upstream `<< name` / `<< serde.error_` messages carried as shim::B / args), EXPECT_EQ (3, same operands, same name message), convert call (path rewritten to crate::api_compat). TODO(ckerr) comment preserved.
- Upstream `using Style` / `using TestCase` replaced by `// [no-equivalent: already imported]` and a Rust `type TestCase` alias; no assertion or operand changed.

## Findings
None.

## Notes (not findings)
- TestCase tuple element type changes from std::string_view to &'static [u8] (sv! literals); no `[deviation: test]` tag and no DEVIATIONS.md row exists for it. Not checked against a RULEBOOK rule; reviewer to confirm that the sv!/byte-literal mapping is covered by the existing string rules.
- The `let mut parsed` / `as_mut().unwrap()` after ASSERT_TRUE! relies on the assert returning early when parsed is None; this matches upstream ordering.

## Severity counts
wrong-behaviour 0, rule-violation 0, cosmetic 0.
