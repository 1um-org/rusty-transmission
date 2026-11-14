# format-files.md

Rule IDs detailed here: §1.1 §1.2 §1.3 §1.4 §1.5. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### 1.1 Markers (D-005, fixed contract)

A `.rs` file holds one **section** per upstream file it translates: the header section first, then the source section (PLAN §3 rule 2). Markers are comments whose first non-whitespace characters are exactly `//|` or `//@`. Nothing else is a marker.

- **Section start:** `//@ upstream: <path relative to upstream/>`, for example `//@ upstream: libtransmission/bitfield.h`.
- **Original line:** `//| <exact original text>`. An empty original line is `//|`. Leading whitespace before `//|` is ignored (rustfmt re-indents comments). Everything after `//| ` is the original text verbatim, including its own indentation and its own comment markers. An upstream comment `    // foo` becomes `//|     // foo`.
- **No-equivalent tag:** an original line that carries content but has no Rust is immediately followed by `// [no-equivalent: <reason>]`. No tag is needed on: blank lines, comment-only lines, the `{` and `};` lines of an enum or anonymous enum (D-047a), the `{` and `}` of an `extern "C" {` block, and head, continuation or structural lines of a statement or construct whose Rust §1.2 places at a later line (function head lines, `if (` / condition lines, `else`, the `}` that precedes `else`, `do`, `case X:` labels, `template<…>` head lines, intermediate lines of a multi-line statement).
- **Block form for inactive preprocessor branches (optional):** the directive line that opens an inactive branch (`#ifdef _WIN32`, `#elif …`, or an `#else` whose branch is inactive) may carry `// [no-equivalent-block: out-of-scope platform]` or `// [no-equivalent-block: inactive configuration (<macro>)]`. It covers every line up to the next directive line of the same nesting level; those lines need no tags. Per-line tags on the lines of an inactive branch remain valid instead. A directive line that opens an inactive branch carries only the block tag (or only the per-line directive tag, R4.27), never both.
- **Line checker:** per section, compares the `//|` lines in order against the upstream file at the pinned commit. Trailing whitespace is stripped on both sides and the final newline is ignored. Nothing else is compared. You may not alter, drop, add or reorder `//|` lines. Run the checker before handing over.

Never put a translated comment, `// SAFETY:` note, `// [deviation: …]` tag or any other note on a line that starts with `//|` or `//@`. Notes are separate `//` lines.

Whole-file facts:

- Copy upstream's copyright header lines as `//|` lines like any other line.
- Reasons used in `[no-equivalent: …]` are free text, but use these standard phrases so tooling can count them:

| Original line | Standard tag |
|---|---|
| `#pragma once`, include guards (`#ifndef X_H`, `#define X_H`, `#endif` of the guard) | `[no-equivalent: include guard]` |
| `#include <std header>` | `[no-equivalent: #include of C++ standard library]` |
| `#include "gtest/gtest.h"` | `[no-equivalent: replaced library googletest]` |
| `#include <fmt/…>`, `<small/…>`, `<rapidjson/…>`, `<fast_float/…>`, `<utf8…>`, `<math/wide_integer/…>`, `<sigslot…>` | `[no-equivalent: replaced library <name>]` |
| `#include "<own header>"` in the `.cc` (the header section is in the same `.rs`) | `[no-equivalent: header of this module is in the same file]` |
| `#ifndef __TRANSMISSION__` / `#error only libtransmission should #include this header.` / its `#endif` | `[no-equivalent: include restriction]` |
| forward declaration (`class X;`, `struct X;`, `struct event;`) | `[no-equivalent: forward declaration]` |
| member function declaration in a class, or free-function declaration in a header, whose definition is in the `.cc` | `[no-equivalent: declaration; definition in source section]` |
| `public:` / `private:` / `protected:` | `[no-equivalent: access specifier]` |
| data member declaration (struct is emitted at the class end, R4.2) | `[no-equivalent: field; see struct <name> below]` |
| `friend …;` | `[no-equivalent: friend]` (visibility: §2.3) |
| `= delete` copy/move constructor or assignment | `[no-equivalent: deleted special member]` |
| `~X() = default;`, `virtual ~X() = default;` | `[no-equivalent: destructor is implicit]` |
| `static_assert` that Rust cannot express | `[no-equivalent: static_assert]` (otherwise see R4.20) |
| `using namespace …;` | `[no-equivalent: using-directive]` |
| inactive `#ifdef` branch | block form above; see R4.27 |
| `namespace X {` / `} // namespace X`, and the `{` / `}` lines of a flattened namespace | `[no-equivalent: namespace flattened]` |
| value-less `#define NAME` | `[no-equivalent: preprocessor directive]` |
| `extern "C"` / `extern "C++"` linkage line | `[no-equivalent: linkage specification]` |
| C/C++ standard header (`<stddef.h>`, `<stdint.h>`, `<time.h>`, `<stdbool.h>`, `<cstdio>`, `<cmath>`, `<cstdlib>` …) | `[no-equivalent: #include of C/C++ standard library]`, except the first such header in a file whose names are used through `libc`: it is followed by `use libc;` (R4.26, D-047e) |
| `#cmakedefine`, `#undef`, `@VAR@` lines of a CMake template (`version.h.in`) | the value the reference build substituted (`docs/config-macros.md`), no tag; a line with no value: `[no-equivalent: preprocessor directive]` |
| trailing `break;` that ends a `case` | `[no-equivalent: trailing break; the match arm ends the case]` (D-043) |

### 1.2 Where the Rust lines go

Rust text follows the original line that it translates. The rules are positional and exact:

1. **A simple statement or declaration** (ends in `;`) gets its Rust immediately after the last `//|` line of that statement.
2. **A construct that opens a block** (function, `if`, `for`, `while`, `switch`, class, namespace, lambda): the Rust that introduces the block (signature plus the opening `{`) goes immediately after the `//|` line that holds the C++ `{`. Upstream uses Allman braces, so `{` is normally on its own `//| {` line. Head lines before the `{` (return type, parameters, constructor initialiser list, `if (` condition lines) get no Rust of their own. All of their content is translated in the Rust that follows `//| {`.
   A **`for`** loop (R4.10 `init; while cond {`): the Rust `init` and `while cond {` go after the `//| {` of the loop body; the increment statement and the closing `} }` go after the `//| }` that closes the body.
3. **A closing brace:** the Rust `}` goes immediately after the `//| }` line (with its `;`, `)` or `while (…)` tail if the C++ line has one).
4. **Constructs that C++ expresses in one place but Rust in several** are emitted at the position given in §4 for that construct (struct at class end, R4.2; out-of-line member definitions in the source section, R4.3).
5. When a statement spans several `//|` lines (a call across five lines), the Rust goes after the last of them. You may split the Rust over several lines. Do not scatter it.
6. Several Rust items per original line are fine. A `//|` line may be followed by no Rust only if it is tagged (§1.1), is blank, or is a comment-only line.

A `{ … }` block that C++ opens with a bare `{` on its own line inside a function maps to a Rust `{ … }` block.

### 1.3 File mapping (PLAN §3 rule 2, D-012)

| Upstream | Rust |
|---|---|
| `libtransmission/<stem>.{h,cc}` | `crates/libtransmission/src/<stem_with_underscores>.rs` (header section, then source section) |
| `libtransmission/<stem>.h` only (header-only) | same path, header section only |
| `libtransmission/<stem>.cc` only | same path, source section only |
| `libtransmission/<stem>-<variant>.cc` (e.g. `file-posix.cc`, `timer-ev.cc`, `crypto-utils-openssl.cc`) | its own module `<stem>_<variant>.rs`; it is an independent module with its own file |
| `daemon/<x>.{h,cc}` | `crates/daemon/src/<x_with_underscores>.rs` |
| `utils/<x>.cc` | `crates/utils/src/<x>.rs`; each of `remote`, `create`, `edit`, `show` has a `fn main` translated from upstream's `main`, wired as the binaries `transmission-remote|create|edit|show` in `crates/utils/Cargo.toml` |
| `tests/libtransmission/<stem>.{h,cc}` | `crates/libtransmission/src/tests/<stem_with_underscores>.rs` (`-` becomes `_`; `serializer-tests.cc` becomes `serializer_tests.rs`; `test-fixtures.h` becomes `test_fixtures.rs`) |
| `tests/utils/*` | `crates/utils/src/tests/…` |
| `tests/libtransmission/assets/*` | not copied (§9.8) |

Module name = file name with `-` replaced by `_` and the extension removed.

Not translated, and not given a `.rs` file (the ledger marks them "skipped: out of scope"): `*-win32.cc`, `*.mm`, `watchdir-kqueue.cc`, `crypto-utils-{ccrypto,mbedtls,wolfssl}.cc`, `utils.mm`. (Per PLAN §1 and D-002.) `watchdir-generic.cc`, `watchdir-inotify.cc` and `crypto-utils-fallback.cc` are translated; the last has every line inactive (`TR_CRYPTO_X509_FALLBACK` undefined, R4.27).

**Module declarations and crate attributes.** Translators do not edit `lib.rs` (or any `mod.rs`). The orchestrator generates the following from `LEDGER.csv`:

- `crates/<crate>/src/lib.rs` (or `main.rs` for binaries) holds the crate-level attributes below, one declaration per translated module in ledger order, `pub mod shim;` (§11), and `#[cfg(test)] mod tests;`. `lib.rs` and `tests/mod.rs` are generated by `python3 -I tools/gen-mods/gen_mods.py` (environment `GEN_MODS_ONLY`, `GEN_MODS_EXCLUDE`, `STUBBED_TESTS`). Each module is emitted `#[cfg_attr(rustfmt, rustfmt::skip)] #[macro_use] pub mod x;` (translated files are not reformatted by rustfmt).
- `crates/<crate>/src/tests/mod.rs` holds the same declaration for every test module.
- **Forward stubs (D-022, amended by D-030).** An item of a not-yet-translated module that translated code names is provided by a forward stub in `crates/<crate>/src/stubs/<module>.rs` (never at the real module path; no `//@` marker; first line `// FORWARD-STUB (D-022): <upstream files>; replaced by the translation in wave <N>`; bodies `unimplemented!("forward stub: <name>")`; written by the build-fix role). `gen_mods.py` emits `#[path = "stubs/<module>.rs"] pub mod <module>;` for a module that is not in the current build layer but has a stub, so callers' `use crate::<module>::*;` never changes. `scripts/count-stubs.sh` counts stub files and `forward stub:` items. Phase 3 requires `src/stubs/` to be empty.
- Crate attributes live only in `lib.rs`/`main.rs`, never in translated modules:

```rust
#![allow(nonstandard_style)]          // non_snake_case, non_camel_case_types, non_upper_case_globals
#![allow(dead_code, unused_variables, unused_assignments, unused_mut, unused_imports)]
#![allow(unused_parens, unused_braces, unused_unsafe, unused_macros, unused_comparisons)]
#![allow(unreachable_code, unreachable_patterns, irrefutable_let_patterns)]
#![allow(static_mut_refs, private_interfaces, private_bounds, mismatched_lifetime_syntaxes, non_local_definitions, unused_must_use)]
#![allow(clippy::all, clippy::pedantic, clippy::nursery)]
#![allow(unsafe_op_in_unsafe_fn)]
#![recursion_limit = "1024"]   // the 712-enumerator chain in quark.h needs more than 512
```

- The workspace uses Rust edition 2021 and keeps the default `overflow-checks` (on in dev/test, off in release). C++ unsigned wraparound is made explicit in code (R4.18), so overflow checks only ever catch signed overflow, which is undefined behaviour upstream.
- **Every translated and test `.rs` file starts with the line `use crate::*;`, before its first `//@` line.** It is a crate-root glob: every `#[macro_export]` macro, `shim`, and under `cfg(test)` the gtest names. After it, each section starts with its `//@ upstream:` line, followed by the `//|` lines of the file. `use` statements go immediately after the `//|` line of the `#include` that causes them (R4.26).
- **Imports of C types and shim items (D-044, D-039).** A module that names `c_char`, `c_void`, `c_int`, … writes `use std::ffi::{…};` directly after its `use crate::*;` line; these types are not reached through the glob. Shim items are imported with `use crate::shim::*;` (and `use crate::shim::sys::*;` for D-039 items) after the `#include` line that needs them (`<fmt/…>` gives `use crate::shim::*;`). `errno` and `set_errno` are the shim functions `errno()` and `set_errno(e)`.
- A `#[macro_export]` macro defined in a `cfg(test)` module is not reachable as `crate::NAME!`: test-only macros are used unqualified within their file.

### 1.4 Split files (logic files over about 800 lines; tables and declaration headers over about 1,500; D-036)

A split task translates one contiguous range of one section. The orchestrator hands out the ranges, cut only at a blank original line that sits between two top-level items, or between two member definitions inside a class body. The ranges are never cut inside a function.

- Each task writes `crates/<crate>/parts/<module>.<h|cc>.<NN>.rs.part` (`NN` = two-digit task number). `parts/` is not a Cargo source directory.
- Part 01 begins with the `//@ upstream:` line. Later parts of the same section have no section line. A part contains only `//|` lines of its own range and the Rust that follows them under §1.2.
- Every part is self-contained at function granularity. Because every member function is its own `impl` block (R4.3), a cut between two member functions leaves each part syntactically balanced. The part that contains a class's closing `};` emits the struct (R4.2). Earlier parts only tag the field lines.
- Cross-part names are resolved by name. Do not add `use` for names in other parts of the same file.
- The orchestrator reassembles parts with `cat` in `NN` order to `src/<module>.rs` and runs the line checker on the result. The checker sees one file. Never edit the reassembled file by hand. Fix the part and reassemble.
- Parts that were reassembled and compile are never split again. Later fixes edit the single `.rs`.
- **Verification (D-036).** A part translator verifies its part by assembling it with the `line-check scaffold` lines of the other ranges, in its scratch directory, and running the checker.

### 1.5 Blank lines, comments, doc comments

Upstream comments (`//`, `/* */`, `/** */`) are original lines: copy them as `//|`. Do not convert them into Rust doc comments. You may add `///` or `//` explanatory comments of your own, but never on or between a `//|` run in a way that changes it.

## 1.4 additions (D-064)

**Item 7 (§1.1): three tag rows.** `[no-equivalent: trait member; body in trait <Name> at class end]` only where the line has no Rust; `[no-equivalent: pure virtual; implemented in <Type>]` for a pure virtual declaration; `[no-equivalent: interface has no constructor]` for an interface constructor.

**Item 8 (R4.26): member defined in another module's `.cc`.** The member's `impl <Class> { … }` is emitted in the defining module at its `.cc` position. The header declaration is tagged `[no-equivalent: member; definition in <file>]`. There is no `pub use`.
```rust
// header line in peer_common.rs:
// [no-equivalent: member; definition in peer-mgr.cc]
//@ upstream: libtransmission/peer-mgr.cc
impl TrPeer { pub fn new(args: Args) -> Self { /* ... */ } }
```

**Item 16 (§1.3): test-tree `int main`.** Its Rust form is in tests-gtest.md (section "1.4 additions").

**Item 37 (§1.1): multi-line declarations.** The tag goes after the last line of the declaration. `namespace {` and `} // namespace` are tagged per names.md:59.
```rust
//| bool verify_torrent(
//|     tr_torrent const* tor,
//|     int64_t* missing)
// [no-equivalent: declaration; definition in source section]
```
