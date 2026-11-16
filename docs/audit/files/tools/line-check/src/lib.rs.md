# tools/line-check/src/lib.rs
lines: 446 | unsafe: 0

## BUG?
- tools/line-check/src/lib.rs:216 — `upstream_dir.join(&section.upstream)` lets an absolute or `..` path escape the upstream directory, although line 28 documents the path as relative to it.
- tools/line-check/src/lib.rs:88 — a malformed `//@` marker pushes no section, so the following `//|` lines (lines 96-102) attach to the previous section and produce misattributed extra-line errors there.

## UNSAFE
- none

## RUSTIFY
- tools/line-check/src/lib.rs:252 — `scaffold` returns `Result<String, String>` with a pre-formatted message (line 257), so callers cannot match on the failure; a small error type or `io::Error` with the path would be idiomatic.
- tools/line-check/src/lib.rs:128 — the `enumerate` plus `expected.get(index)` pairing is a manual index loop; `expected.iter().map(Some).chain(std::iter::repeat(None))` zipped with `found` expresses the three cases directly in std.

## DRY / YAGNI / KISS
- tools/line-check/src/lib.rs:133 — the three `first.get_or_insert_with((line, format!(..)))` blocks at lines 133, 147 and 164 repeat the same shape and could share one helper.
- tools/line-check/src/lib.rs:262 — the empty-line branch duplicates the `//|` prefix push; pushing the prefix once and appending a space only for non-empty lines removes the branch.
- tools/line-check/src/lib.rs:292 — `upstream_dir()` test helper repeats the `../../upstream` resolution also written in tools/line-check/tests/cli.rs:12.
- TEST-ONLY: none (every item has a production caller, e.g. tools/line-check/src/main.rs:6 and :79-80).

## COMPLEXITY
- tools/line-check/src/lib.rs:186 `check_source` — about 10 branch points (three loops/conditions, the duplicate `if let`, the read-error match with its NotFound branch, the mismatch branch, two ternaries), nesting depth 3.
- tools/line-check/src/lib.rs:76 `parse` — about 7 branch points (for, two `if let`, two match expressions), nesting depth 3.
- tools/line-check/src/lib.rs:122 `compare` — about 6 branch points (for, guarded match arms, final length check), nesting depth 3.

## REWRITE?
no — the parser and checker are small, straight-line and covered by unit tests; only the stringly-typed error and the path join need touching.
