# A78-P02a: wildmat to the 1:1 form (D-695, D-697; D-8440)

Branch A78-P02a (base `port` e245bc16). Only `crates/libtransmission/src/utils.rs` changed (comments plus one move).

## What was annotated
- Two new `//@ upstream:` sections at the end of `utils.rs` (before `p6_ud_tests`): `third-party/wildmat/wildmat.h` (12 lines) and `third-party/wildmat/wildmat.c` (109 lines): 121 `//|` lines, all accepted by line-check (`ci-logs/A78P-P02a-linecheck.log`, rc 0, 4 sections).
- Why a move: line-check requires each upstream file in one section that holds the whole file in order. The wildmat.c lines cannot sit inside the existing `utils.cc` section, so `wildmat_do_match` moved, unchanged, from before `tr_wildmat` to the end of the file. The wrapper `tr_wildmat` and `cstr_view` stay where they were (utils.cc section).
- Each Rust line sits under its C line. Where the Rust shape differs, a `// [C: ...]` or `// [no-equivalent: ...]` comment says so.

## C lines with no Rust counterpart (wildmat.c)
- 1-39 header and algorithm comment; 40-41 `#include`; 44-50 macros NEGATE_CLASS, OPTIMIZE_JUST_STAR (the `*` shortcut lives in `tr_wildmat`), MATCH_TAR_PATTERN (`#undef`); 59-61 `register int last/matched/reverse` (declared at first use in Rust); 104-107 `#ifdef MATCH_TAR_PATTERN` block (compiled out in C). wildmat.h: all 12 lines (declaration, `extern "C"` guards); the Rust fn is the definition.
- C line 43 `#define ABORT -1` maps to the local `const ABORT` inside the fn.
- C lines 67-74 (`case '\\'`, `default`) come first in C but the Rust arm is the catch-all `c =>` after the `[` arm (a catch-all must be last); a comment at both places says so.

## Rust lines with no C counterpart
- Closures `at` (NUL past the end, replaces `*text`/`*p` reads) and `ci` (char signedness), the `t`/`i` index parameters instead of pointers, `let lit` in the catch-all arm, the `loop` form of the C `for` in the `[` arm (the `last = *p` step is the last body line).

## Tests: mapping
| Library test | Rust test | Note |
|---|---|---|
| none: `upstream/third-party/wildmat/` holds only `wildmat.c`, `wildmat.h`, `CMakeLists.txt`; no `#ifdef TEST` driver | n/a | nothing to migrate; no new test file |
Existing, kept unchanged (0 lines changed, none removed): `tests/uns22_wildmat_oracle.rs` (5 tests, C oracle `tr-wildmat-sys`), `tests/utils_test.rs`.

## Production code unchanged: proof
- The literal command from the brief is not empty: 142 non-comment lines (71 removed + 71 added) because of the move (`ci-logs/A78P-P02a-codediff-literal.log`).
- Order-insensitive proof: sorted added non-comment lines vs sorted removed non-comment lines, `diff` empty (`ci-logs/A78P-P02a-codediff.log`). Same lines, same text; only their place in the file changed.

## Tests before/after
`cargo test -p libtransmission --lib -- uns22_wildmat_oracle utils_test utils::`: before 42 passed, after 42 passed (`A78P-P02a-test-before.log`, `-test-after.log`). clippy `-p libtransmission --all-targets -D warnings` rc 0, `cargo fmt --all --check` rc 0.

## Findings
None.
