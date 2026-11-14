# RULEBOOK: C++ to Rust translation rules

**Version 1.1 (Phase 2 Wave 1).** Expanded from PLAN §3. 1.0 was the Phase 1 exit version; 1.1 is its Phase 2 Wave 1 amendment. Later changes follow §13 (only the orchestrator changes it).

**Audience:** translator agents, test-translator agents, build-fix agents and reviewers. Follow it mechanically. Where a rule says "exactly one mapping", do not choose another, even if it is nicer Rust. If no rule covers a construct, translate it as closely as you can, tag the place `// [gap: <what is missing>]`, and carry on. The orchestrator collects `[gap:` tags for the next revision. A gap is not a deviation.

**Baseline:** upstream Transmission `4.1.4` (`a6d907d9ea2313143af714d7830feb6c1b60b84c`), read from `upstream/` (read-only). "C++ example" citations below are `file:line` relative to `upstream/` at that commit. Rust snippets are normative for shape and naming. They show the rules, not finished code.

**Contents**

1. Line format, file mapping, split files
2. Names
3. Design rule and `UPSTREAM_BUGS.md`
4. Construct mappings
5. Replaced C++ libraries
6. FFI
7. `unsafe` policy
8. `DEVIATIONS.md`
9. Tests (gtest)
10. Worked example (`error.h` / `error.cc` / `error-test.cc`)
11. Shim contract (hand-written support code that translated code calls)
12. Resolved questions (Phase 1) and open items for Phase 2
13. Change control

---

## 1. Line format, file mapping, split files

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

---

## 2. Names

### 2.1 Identifiers are kept exactly

Types, functions, methods, fields, constants, enumerators, macros and parameters keep their C++ spelling, including trailing underscores (`flags_`), `tr_` prefixes, `camelCase`, `SCREAMING_CASE`, and the C-style names (`tr_torrentStart`). Never convert case. Never rename for "Rust style".

Naming lints are disabled crate-wide (§1.3). Local variables and parameters also keep their names.

Exception for locals only: a Rust-forbidden shadowing or keyword problem (R2.4), and `this` (R4.4).

### 2.2 Overloads (exactly one scheme)

An **overload set** is every function, method, constructor or operator with the same name in the same scope (namespace, class or trait), across the header and source sections of one module.

- Order the set by **first declaration** in file order (header section first). A definition in the `.cc` belongs to the declaration with the same signature. It never creates a new member.
- The first member keeps the plain name. The second becomes `name__2`, the third `name__3`, and so on (two underscores, then the ordinal).
- A `const`/non-`const` pair (`begin()` / `begin() const`) is two members of one set (`begin`, `begin__2`).
- Functions in an anonymous namespace of the `.cc` share the module scope with the header's free functions. "Module" is the `.rs` file stem.
- Template and non-template overloads of the same name are one set, in declaration order.
- **Constructors** (every constructor of a class, including `= default` ones and constructor templates): name `new`, `new__2`, `new__3`… in declaration order. Copy and move constructors are not members of the set (R4.8). `= delete` constructors are not either.
- **Implicit default constructor:** a class with no user-declared constructor that upstream default-constructs (`Filter{}`, `tr_salt_shaker{}`) gets `pub fn new() -> Self` plus the `Default` glue (R4.8), emitted at the class's `};` after the struct.
- **Template overloads selected by an explicit template argument** (`get_if<Index>`) are members of the set in declaration order (`get_if__3`, `get_if__4`); `OVERLOADS.tsv` is regenerated to include them.
- **Operators** use the names in R4.21 and then the same ordinal scheme: `operator_assign`, `operator_assign__2`, …
- The call site resolves the overload by C++ overload resolution on the argument types, and writes the resulting Rust name. If you cannot decide which overload C++ would pick, tag `// [gap: ambiguous overload <name>]`.
- Default arguments do not create overloads. See R4.12.
- Overloads that exist only in an inactive `#ifdef` branch are not in the set.

Real sets:

| C++ | Rust |
|---|---|
| `tr_strv_sep(std::string_view* sv, std::string_view delim)` `utils.h:164` | `tr_strv_sep` |
| `tr_strv_sep(std::string_view* sv, std::string_view* token, std::string_view delim)` `utils.h:172` | `tr_strv_sep__2` |
| `tr_strv_sep(std::string_view* sv, char delim)` `utils.h:183` | `tr_strv_sep__3` |
| `tr_strv_sep(std::string_view* sv, std::string_view* token, char delim)` `utils.h:188` | `tr_strv_sep__4` |
| `tr_logGetTimeStr(time_point now, char* buf, size_t buflen)` `log.h:114` | `tr_logGetTimeStr` |
| `tr_logGetTimeStr(char* buf, size_t buflen)` `log.h:115` | `tr_logGetTimeStr__2` |
| `tr_error::set(int, std::string&&)` / `(int, std::string_view)` / `(int, char const*)` `error.h:46,52,58` | `set`, `set__2`, `set__3` |
| `Timer::start()` (virtual, `timer.h:31`) / `Timer::start(std::chrono::milliseconds)` `timer.h:36` | `start`, `start__2` |
| `tr_interned_string::operator=(tr_quark)` / `(std::string_view)` / `(char const*)` `interned-string.h:38,45,50` | `operator_assign`, `operator_assign__2`, `operator_assign__3` |
| `tr_variantDictFindRaw(…, uint8_t const**, size_t*)` / `(…, std::byte const**, size_t*)` `variant.h:483,484` | `tr_variantDictFindRaw`, `tr_variantDictFindRaw__2` |

Call example: `while (tr_strv_sep(&str, &token, ',') && …)` (`utils.cc:526`): arguments are `(string_view*, string_view*, char)`, so `tr_strv_sep__4(&mut str, &mut token, b',')`.

Tooling: `OVERLOADS.tsv` (`module<TAB>scope<TAB>name<TAB>ordinal<TAB>signature`) is generated from upstream declarations by exactly this rule with `python3 -I tools/overloads/overloads.py`. It is authoritative for ordinals. A translated function's Rust signature, once written, is authoritative for its callers.

### 2.3 Namespaces and visibility

| C++ | Rust |
|---|---|
| every top-level namespace (`libtransmission`, `transmission`, `tr_message_stream_encryption`, `libtransmission::test`; `observable.h:20`, `timer.h`, `utils-ev.h:19`…) | **flattened** into the file module. The opening and closing lines are tagged `[no-equivalent: namespace flattened]`. A qualifier `libtransmission::X` is written `X`. |
| `namespace libtransmission::test` (`test-fixtures.h` and test files) | flattened like `libtransmission`. `using VariantTest = ::libtransmission::test::TransmissionTest;` is `pub type VariantTest = TransmissionTest;`. |
| nested named namespace, e.g. `libtransmission::evhelpers` (`utils-ev.h:19`), `libtransmission::detail` | `pub mod <last_component> { … }` inline in the file module (`pub mod evhelpers { … }`); keyword names are raw (`r#impl`). Qualified uses are `evhelpers::X`, and from another module `crate::utils_ev::evhelpers::X`. |
| nested namespace split across files (`transmission::benc::impl` in `benc.h` and `variant-benc.cc`) | a `pub mod` in each file; callers name the module that defines the item |
| namespace reopened in the same file | the k-th reopening is `pub mod N__k { use super::*; … }` and the first `mod N` gets the glue `pub use super::N__k::*;` |
| named namespace nested in an anonymous namespace | a private `mod` whose items are `pub` |
| anonymous namespace (`bitfield.cc:17`) | the items are module-level with **no `pub`** (private). The `namespace {` / `}` lines are tagged `[no-equivalent: anonymous namespace; items are private]`. |
| `static` at file scope in a `.cc` (functions, variables) | module-level, no `pub` |
| `static` / `static inline` free function or constant declared in a header | `pub` (visible to every includer) |
| `inline`, `[[maybe_unused]]`, `[[nodiscard]]`, `noexcept`, `explicit`, `override`, `final`, `[[noreturn]]` | dropped (`[[noreturn]]` function returns `-> !`); `[[nodiscard]]` has no Rust and no behaviour |
| `public` member / non-member declared in a header | `pub` |
| `private` member | no modifier |
| `protected` member | `pub(crate)` |
| member that is named in a `friend` declaration of its class, any member the tests touch through `friend class …Test`, or any private member that another `.rs` file names (a class whose member functions are defined in another module) | `pub(crate)` |
| nested types `A::B` (class, struct, enum, alias) | module-level item named `A__B` (`tr_port_forwarding::Mediator` becomes `tr_port_forwarding__Mediator`). Deeper nesting is `A__B__C`. Qualified uses `A::B` are written `A__B`. |
| `using Alias = Type;` / `typedef` | `pub type Alias = Type;` (nested: `A__Alias`) |

When a file module and a nested namespace share a name (`benc.rs` containing `pub mod benc`), callers write `use crate::benc::benc;` (rule-mandated, like the same-name struct rule).

Using `A::member` (static member, enumerator, nested static function) is written `A::member`, resolved by the `impl A` block or enum of that name.

### 2.4 Rust keywords and reserved words

If a C++ identifier is a Rust keyword, use a raw identifier everywhere it appears (declaration and use): `r#type`, `r#move`, `r#ref`, `r#match`, `r#use`, `r#mod`, `r#in`, `r#fn`, `r#impl`, `r#trait`, `r#loop`, `r#as`, `r#where`, `r#dyn`, `r#async`, `r#await`, `r#let`, `r#mut`, `r#pub`, `r#box`, `r#abstract`, `r#become`, `r#macro`, `r#priv`, `r#typeof`, `r#unsized`, `r#yield`, `r#gen`, `r#unsafe`, `r#extern`, `r#const`, `r#crate`… but see below.

`self`, `Self`, `super` and `crate` cannot be raw identifiers. Append two underscores: `self__`, `Self__`, `super__`, `crate__`.

Example: `Type type = Type::Error;` in `tr_peer_event` (`peer-common.h:68`) is the field `r#type`. Struct literals and field accesses write `r#type` too.

Do not import translated enums with a glob (`use E::*`). That keeps enumerators like `Type::None` (`peer-socket.h`) from shadowing `Option::None`.

---

## 3. Design rule and `UPSTREAM_BUGS.md`

### 3.1 Rule

Same types, same functions, same order, same control flow. Specifically:

- No reordering of statements, members or functions within a file (R4.2, R4.3 and R4.5 are the only structural relocations, and they are mandatory).
- No merging of functions, no splitting, no extraction of helpers, no inlining.
- No "while I'm here" fixes: not for bugs, not for UB, not for missing checks, not for typos in messages or comments.
- No changed algorithms, even where Rust has a better library call, unless a rule in this book maps it (e.g. `std::sort`).
- No added logging, no removed logging, no changed log text.
- An upstream bug or undefined-behaviour site is translated to the behaviour a typical Linux x86_64/arm64 build gives, as far as Rust allows, and logged (§3.2). Where the typical behaviour cannot be reproduced (an out-of-bounds read), translate to the Rust operation that panics and log it as an upstream bug with `status: panics`. An upstream buffer overflow (writing past a fixed buffer, e.g. `variant-benc.cc` `write_real`) is translated so Rust panics at the overflow; an explicit `assert!` on the length before the copy is allowed as the panicking form (`translated-as: panics`).

### 3.2 `UPSTREAM_BUGS.md`

Append-only file at the repo root. One entry per bug, format (one block per entry, blocks separated by a blank line):

```
## UB-<module>-<NNN>
- upstream: <path relative to upstream/>:<line>
- rust: <path of .rs file>   (anchor: `// [upstream-bug: UB-<module>-<NNN>]`)
- kind: <logic | ub-integer | ub-memory | race | leak | assertion-vacuous | other>
- what: <one or two sentences: what the code does>
- why-bug: <one or two sentences: why it is wrong or suspicious>
- translated-as: <faithful behaviour | panics>
- status: <open | confirmed-upstream | fixed-upstream>
```

`<module>` is the module stem (`bitfield`), `NNN` a three-digit counter per module. In the Rust file, put `// [upstream-bug: UB-<module>-<NNN>]` on its own line directly above the translated code. Anyone who finds a suspected bug while translating records it. It is never fixed in the translation.

---

## 4. Construct mappings

Every rule has one mapping and at least one upstream example. The Rust code uses the §11 shim types where named.

### R4.1 Fundamental types

| C++ | Rust |
|---|---|
| `bool` | `bool` |
| `int8_t` `uint8_t` `int16_t` `uint16_t` `int32_t` `uint32_t` `int64_t` `uint64_t` | `i8` `u8` `i16` `u16` `i32` `u32` `i64` `u64` |
| `short` `unsigned short` `int` `unsigned` / `unsigned int` | `i16` `u16` `i32` `u32` |
| `long` `unsigned long` `long long` `unsigned long long` (LP64) | `i64` `u64` `i64` `u64` |
| `size_t` `uintptr_t` / `ssize_t` `ptrdiff_t` `intptr_t` | `usize` / `isize` |
| `time_t` `off_t` `pid_t`-width system types | `i64` (`time_t`, `off_t`); `i32` (`pid_t`) |
| `float` `double` `long double` | `f32` `f64` `f64` (`long double` is `f64` and tagged `// [gap: long double]`) |
| `char` | `u8` (always; deliberate, see below) |
| `signed char` `unsigned char` | `i8` `u8` |
| `std::byte` | `u8` |
| `char const*` / `char*` (a C string) | `*const c_char` / `*mut c_char` (`std::ffi::c_char`) |
| `void*` `void const*` | `*mut c_void` `*const c_void` |
| `std::nullptr_t`, `nullptr` | `()` marker type is never needed; `nullptr` is written `std::ptr::null_mut()` or `std::ptr::null()` per pointer type, or `None` for `Option` types |

`char` is `u8` because it is used as a byte (`tr_peer_id_t = std::array<char, 20>`, `tr-macros.h:66`) and is unsigned on arm64 Linux. At the FFI boundary only, spell the C type `c_char`.

`char const*` / `char*` in C-string positions is `std::ffi::c_char`, never `i8`/`u8`. `std::os::raw::c_char` is the same type; write `std::ffi`. A `char*` or `char const*` that is a byte buffer passed with a length (not NUL-terminated) is `*mut u8` / `*const u8`.

Type aliases keep their names: `using tr_sha1_digest_t = std::array<std::byte, 20>;` (`tr-macros.h:68`) is `pub type tr_sha1_digest_t = [u8; 20];`.

### R4.2 Classes and structs: data and layout

There is no difference between `class` and `struct` except default access (§2.3).

1. **A class or struct becomes `#[repr(C)] pub struct <Name> { <fields> }`**, emitted immediately after the `//| };` line that closes the class (after the line holding the final `}` and `;`). Fields appear in declaration order. Field types follow R4.1 and the rules of this section. Visibility follows §2.3.
2. Each data member's `//|` lines (declaration and its comments) are tagged `[no-equivalent: field; see struct <Name> below]`.
3. Derives: `#[derive(Clone)]` iff the class is copyable in C++ (no deleted copy constructor, no `unique_ptr`, mutex, `std::function` or atomic member). Add `Copy` iff additionally every field is `Copy`. Add `Debug` iff every field type implements `Debug` (raw pointers do; `dyn`, closures and `Box<dyn …>` do not). `PartialEq`/`Eq`/`PartialOrd`/`Hash` are never derived implicitly. They come only from translated C++ operators (R4.21).
4. **Default member initialisers** and constructor mem-init lists are used by constructors (R4.8). The struct itself has no initialisers.
5. **Fields with reference type** (`Mediator& mediator_;` `ip-cache.h:118`, `tr_session& session_`, `session.h:134`) are raw pointers: `mediator_: *mut (dyn Mediator + 'static)` for abstract classes (R4.5), `session_: *mut tr_session` otherwise. Using such a field is `unsafe { (*self.session_).foo() }` with a `// SAFETY:` note (§7).
6. **Empty structs** (`struct X {};`) become `pub struct X;`.
7. **Struct with a nested type** (§2.3): nested types are emitted at their own closing line, before the outer struct. Nesting does not affect layout.
8. **Inheritance without virtual functions** (`struct tr_torrent_metainfo : public tr_magnet_metainfo`, `torrent-metainfo.h:23`; `struct FoundFile : public tr_sys_path_info`, `torrent-files.h:123`): the base is the **first field**, named `base`. `pub base: tr_magnet_metainfo`. With `repr(C)` a pointer to the derived object is also a pointer to the base. Access to an inherited member through the derived type is written through the field: `self.base.field`, `self.base.method()`. `static_cast<Derived*>(base_ptr)` is `base_ptr as *mut Derived`, with a SAFETY note.
9. **Inheritance with virtual functions** is R4.5.
10. **Unions** are `#[repr(C)] pub union`. Uses are `unsafe`.
11. **Bitfields** (`int x : 3;`) are tagged `// [gap: bitfield]`. (None found in 4.1.4 libtransmission.)

Example (`bitfield.h:150-158`, written at the `};` of `tr_bitfield`):

```rust
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_bitfield {
    flags_: Vec<u8>,
    bit_count_: usize,
    true_count_: usize,
    have_all_hint_: bool,
    have_none_hint_: bool,
}
```

### R4.3 Member functions

**Every member function becomes a separate `impl` block holding exactly that function.** The `impl` block opens and closes at the lines given by §1.2: `impl <Name> {` plus the signature after the `//| {` line, and `} }` after `//| }`. Templates use `impl<T> <Name><T>`.

- Function declarations in a class that are defined in the `.cc` produce no Rust in the header section (tag `[no-equivalent: declaration; definition in source section]`). The definition in the `.cc` (`size_t tr_bitfield::count_flags() const noexcept`, `bitfield.cc:76`) produces the `impl` block in the source section. `Class::` qualifiers on definitions are dropped.
- Receiver: non-`const` member: `&mut self`; `const` member: `&self`; `static` member: no receiver. `this` is `self` (R4.4).
- Parameters and return types follow the rules of this section. Return type `auto` is written explicitly (deduce it from the `return` expressions). `void` returns nothing.
- Members of the class named without qualification (`code_`, `set(…)`) are written `self.code_`, `self.set(…)`.
- Virtual functions in a class that has a trait: see R4.5.
- A function that Rust cannot define as a method because its class is an interface trait (provided methods) is written inside the `trait` (R4.5).

Static data members are R4.17, not R4.3.

Example (`error.h:25`): `[[nodiscard]] constexpr auto code() const noexcept { return code_; }` becomes `pub fn code(&self) -> i32 { self.code_ }` inside its own `impl tr_error { … }` (see §10 for the exact placement).

### R4.4 `this`, `*this`, `self`

- Inside methods (non-constructors): `this` is `self`; `*this` is `self` or `*self` as the context needs; `this->x` is `self.x`; `return *this;` in a method returning `X&` is `return self;` for `&mut self` receivers.
- Inside constructors the object under construction is named `this` (a local, `let mut this = Self {…};`, R4.8). `this->x` there is `this.x`.
- A `this` pointer stored or passed on (`&EvTimer::onTimer, this` `timer-ev.cc:165`; `BoundSocket::onCanRead, this` `session.cc:414`) is `self as *mut Self as *mut c_void`, or `this as *mut Self …` inside a constructor (see R4.8 for objects that pass `this` while being built).

### R4.5 Interfaces, inheritance, virtual functions, Mediators

**Abstract interface classes** (no data members, all non-static members virtual or inline helpers, even when other classes derive from them, which then implement the trait per parts 1 and 2 below; e.g. every `Mediator`, `Timer`, `TimerMaker`, `tr_port_forwarding`, `tr_announcer_udp`, `benc::Handler`) become a **trait** with the class's own name (nested: `A__B`, §2.3).

| C++ member | Rust trait item |
|---|---|
| pure virtual (`= 0`) | required method, no body |
| virtual with a body (`ip-cache.h:44` `virtual void fetch(…) {}`) | provided method with that body |
| non-virtual inline member (`Timer::start(std::chrono::milliseconds)`, `timer.h:36`) | provided method with its body (R4.3 rules for the receiver) |
| `const` member | `&self`; non-`const`: `&mut self` |
| `static` member (`static std::unique_ptr<Foo> create(Mediator&)`, `port-forwarding.h:38`) | not in the trait. `impl dyn Foo { pub fn create(…) { … } }`. Call sites write `<dyn Foo>::create(…)`. |
| virtual destructor | nothing; tag `[no-equivalent: destructor is implicit]`. Dropping a `Box<dyn Trait>` runs the implementor's `Drop`. |
| `enum`, alias, nested class | module-level `Name__X` (§2.3), not in the trait |

A reference or pointer to an interface class is a trait object: parameter `Mediator& m` is `m: &mut dyn tr_port_forwarding__Mediator` (or `&dyn …` for `const&`); a stored reference is `*mut (dyn … + 'static)` (R4.2.5); `std::unique_ptr<Mediator>` is `Option<Box<dyn …>>`; `std::shared_ptr<I>` is `SharedPtr<dyn I>` (R4.14).

**Concrete implementations** (`class tr_port_forwarding_impl final : public tr_port_forwarding`, `port-forwarding.cc:28`; `class AltSpeedMediator final : public tr_session_alt_speeds::Mediator`, `session.h:119`; `MockMediator`, `session-alt-speeds-test.cc:22`) are structs (R4.2). Rust allows only one `impl Trait for Struct` block, but the C++ overrides are spread over the class body and over the `.cc`. So the override mapping has two parts, and both are mandatory:

1. **Every override is translated as an ordinary inherent method** of the struct (R4.3), under the **same name as the interface method** and at the position of its own lines: inline in the class body, or out of line in the `.cc` (`tr_session::AltSpeedMediator::is_active_changed`, `session.cc:1206`). Inherent methods take precedence in `Struct::name(…)` paths, so there is no clash with the trait method.
2. At the class's closing `};` (right after the struct, R4.2) emit **one** `impl <Trait> for <Struct> { … }` containing, for each override declared in the class, a forwarding method `fn name(&mut self, args…) -> R { <Struct>::name(self, args…) }` (receiver `&self` for `const` members). If the class has several interface bases, one forwarding block per base trait. Forwarding blocks carry no `//|` lines and are not deviations.

Non-overriding members of the concrete class follow R4.3. The override name for an overloaded interface method is the interface's ordinal name (§2.2), which is also the trait method name.

**Mediator example.** C++ (`port-forwarding.h:25-36`):

```cpp
    class Mediator
    {
    public:
        virtual ~Mediator() = default;

        [[nodiscard]] virtual tr_port advertised_peer_port() const = 0;
        [[nodiscard]] virtual tr_port local_peer_port() const = 0;
        [[nodiscard]] virtual tr_address incoming_peer_address() const = 0;
        [[nodiscard]] virtual libtransmission::TimerMaker& timer_maker() = 0;
        virtual void on_port_forwarded(tr_port advertised_port) = 0;
    };
```

Rust (the trait, emitted after the `//| };` line of the nested class; `//|` lines omitted for brevity, they follow §1.2):

```rust
pub trait tr_port_forwarding__Mediator {
    fn advertised_peer_port(&self) -> tr_port;
    fn local_peer_port(&self) -> tr_port;
    fn incoming_peer_address(&self) -> tr_address;
    fn timer_maker(&mut self) -> &mut dyn TimerMaker;
    fn on_port_forwarded(&mut self, advertised_port: tr_port);
}
```

How a test injects through it (`session-alt-speeds-test.cc:22`, `class MockMediator final : public tr_session_alt_speeds::Mediator`, nested in the fixture `SessionAltSpeedsTest`):

```rust
pub struct SessionAltSpeedsTest__MockMediator {
    pub current_time_: i64,
    pub changelog_: Vec<SessionAltSpeedsTest__MockMediator__Change>,
}
impl SessionAltSpeedsTest__MockMediator {            // R4.5 part 1: the override, as an inherent method
    pub fn is_active_changed(&mut self, is_active: bool, reason: SessionAltSpeedsTest__ChangeReason) {
        self.changelog_.push(SessionAltSpeedsTest__MockMediator__Change::new__2(is_active, reason, self.time()));
    }
}
impl SessionAltSpeedsTest__MockMediator {
    pub fn time(&mut self) -> i64 { self.current_time_ }
}
impl tr_session_alt_speeds__Mediator for SessionAltSpeedsTest__MockMediator {   // R4.5 part 2, at the class's `};`
    fn is_active_changed(&mut self, is_active: bool, reason: SessionAltSpeedsTest__ChangeReason) {
        SessionAltSpeedsTest__MockMediator::is_active_changed(self, is_active, reason)
    }
    fn time(&mut self) -> i64 { SessionAltSpeedsTest__MockMediator::time(self) }
}
// in the test body (auto mediator = MockMediator{}; … tr_session_alt_speeds alt_speeds{ mediator };)
let mut mediator = SessionAltSpeedsTest__MockMediator::new();
let mut alt_speeds = tr_session_alt_speeds::new(&mut mediator);   // ctor takes `&mut dyn tr_session_alt_speeds__Mediator`
```

(The nested struct `Change` is `SessionAltSpeedsTest__MockMediator__Change` with its own constructors `new`, `new__2`.)

The test then reads `mediator.changelog_` while `alt_speeds` holds `*mut dyn Mediator` to it. This is faithful (and aliasing-sensitive), so the holder keeps a raw pointer (R4.2.5). Each use of the pointer is `unsafe { (*self.mediator_).time() }` with a SAFETY note ("the mediator outlives the object, as in upstream").

Other Mediators: `tr_announcer_udp::Mediator` (`announcer.h:138`), `tr_handshake::Mediator` (`handshake.h:58`), `tr_ip_cache::Mediator` (`ip-cache.h:40`), `Wishlist::Mediator` (`peer-mgr-wishlist.h:31`), `tr_dht::Mediator` (`tr-dht.h:89`), `tr_session_alt_speeds::Mediator` (`session-alt-speeds.h:84`), `tr_verify_worker::Mediator` (`verify.h:30`), `tr_web::Mediator` (`web.h:121`), `tr_torrent_queue::Mediator`, `tr_lpd::Mediator`. Test mocks: `announcer-udp-test.cc:62` `MockMediator`, `dht-test.cc:333`, `handshake-test.cc:55` `MediatorMock`. Pass-by-pointer variants (`Mediator* mediator`, `handshake.h:85`) are `*mut dyn …`.

A type alias or nested type referenced as `Mediator::TorrentInfo` (`handshake-test.cc:150`) is `tr_handshake__Mediator__TorrentInfo` (nested in a nested type).

**Concrete (data-bearing) polymorphic base classes** (the `X__virtual` + `base` field pattern is only for classes with data members; `struct tr_peer` with virtual functions and data, `peer-common.h:204`; `tr_peerMsgs`, `tr_webseed`, `BaseWatchdir`):

- Data and non-virtual members: a struct `tr_peer` (R4.2, R4.3).
- Virtual members: a trait named `tr_peer__virtual`, with a required `fn base(&self) -> &tr_peer;` and `fn base_mut(&mut self) -> &mut tr_peer;`, then the virtual functions (pure: required; with body: provided).
- A derived class `D : public tr_peer` is a struct whose **first field is `base: tr_peer`** (R4.2.8) with `impl tr_peer__virtual for D`.
- Pointers and references to `tr_peer` are `*mut dyn tr_peer__virtual` / `&mut dyn tr_peer__virtual`. Non-virtual members called through such a pointer go through `base()`/`base_mut()` (`p->has_piece(i)` is `(*p).base().has_piece(i)`); virtual members are called directly on the trait object.
- `static_cast<Derived*>(basep)` on a `*mut dyn X__virtual` is `basep as *mut Derived` (fat-to-thin cast keeps the data pointer; SAFETY note: the object is a `Derived`, as upstream assumes). `dynamic_cast` is a trait method `fn as_any(&self) -> &dyn Any` (plus `as_any_mut`) added to the `X__virtual` trait only where upstream uses `dynamic_cast` (§12 Q6).

### R4.6 Templates

- `template<typename T>` is `<T>` on the item. `template<size_t N>` / `template<std::size_t MaxDepth>` (`benc.h:79`) is a const generic `<const MaxDepth: usize>`. `template<typename SizeType, std::size_t Seconds = 60>` (`history.h:23`) is `<SizeType, const Seconds: usize = 60>` for a class template (Rust allows const-generic defaults on types). Function templates cannot have defaults in Rust: spell the default value at each use site that relied on it.
- Class templates: `impl<T> Name<T>` per member function (R4.3). Struct fields keep generics.
- A template member declared in a header and used only with a closed set of types is still generic. Do not instantiate it per type.
- **Constraints.** Add only the trait bounds the Rust compiler requires. Numeric templates (`tr_popcnt<T>`, `tr_num_parse<T>` `utils.h:211`, `history<SizeType,…>`) use the `shim::CInt` bound (§11), so that casts and wrapping arithmetic are spelled by method (R4.18): `x.cast::<u32>()` replaces `as` and `a.wrapping_add(b)` works generically.
- `typename std::make_unsigned_t<T>` (`tr-popcount.h:36`) is `<T as shim::CInt>::Unsigned`.
- **`template<…> operator()`/functor classes** (`tr_salt_shaker<T, N>`, `crypto-utils.h:205`) are generic structs with `operator_call` (R4.21).
- **SFINAE and `enable_if`** (`file.h:173`, `utils.h:210`): drop the constraint; keep the plain generic with the bound that rustc requires. `decltype(&T::c_str)` constraints (`file.h:173,205,259`) become a trait bound `T: shim::HasCStr` (§11).
- **`if constexpr`** becomes a plain `if` when the condition does not depend on a template parameter. When it does, the template becomes a trait with one `impl` per instantiation actually used (search the repo for the call sites), and each `impl` holds the corresponding branch. Add the tag `// [gap: if constexpr on type]` when the instantiation set is open.
- **Variadic function/constructor templates that do not just forward** (`tr_strbuf` constructors and `append`, `tr-strbuf.h`) take one tuple parameter `args: Args` with `Args: <Class>__Args`, a glue trait implemented for the tuple arities used, plus an element glue trait `<Class>__Arg` for the accepted argument types. Call site: `tr_pathbuf::new__2((&a, &b'/', &c))`. These glue traits are rule-mandated, not deviations. Callers of any variadic function use the tuple form too (`tr_sha1::digest((a, b))`); test translators as well.
- **Reference or pointer non-type template parameters** (`Config::Units<E> const& units_`, `values.h`; pointer-to-member `&T::field`, `serializer.h`) become a marker type per instantiation implementing a glue trait that returns the referenced object or member (rule-mandated).
- **`if constexpr` on a type:** one glue trait with one impl per instantiation (impls may sit inside fn bodies).
- **Variable templates** (`template<class T> constexpr bool X_v`) are a glue trait with an associated const.
- **`std::apply`** over a tuple is a glue trait implemented for the tuple arities used (up to 16).
- **Generic static data members** (one per instantiation) use `shim::TypeMap` keyed by `TypeId` (not a hand-rolled map; R4.17, §11).
- **Other variadic templates** (`template<typename... Args>`, `observable.h:69`, `peer-mgr.h:282`) become a `macro_rules!` with the same name when they forward arguments, or a generic over a tuple type `Args` when they store them (`SimpleObservable<Args...>` is `SimpleObservable<Args>` where `Args` is the tuple of the pack, and the callback type is `Box<dyn FnMut(Args)>`).
- **Explicit specialisation** `template<> struct fmt::formatter<tr_interned_string>` (`interned-string.h:171`) is `impl fmt::Display for tr_interned_string` (§5.1).
- `static_assert(std::is_integral_v<T> …)` in a template: R4.20.
- A base class from a replaced C++ library (`rapidjson::BaseReaderHandler<>`) becomes the shim's trait (a `replaced-library` deviation).
- A `static_assert(std::is_base_of_v<…>)` that guards an unsafe cast becomes a trait bound when Rust can express it; otherwise the cast site's SAFETY note names the `static_assert` it relies on.

### R4.7 Destructors and RAII

- A user-defined destructor `~X() { body }` becomes `impl Drop for X { fn drop(&mut self) { body } }`, opening after the destructor's `//| {` and closing after its `//| }` (same placement as R4.3). For `~X() = default;` / `virtual ~X() = default;`: no Rust, tag `[no-equivalent: destructor is implicit]`.
- **Drop order.** C++ destroys members in reverse declaration order after the destructor body. Rust drops fields in declaration order. Therefore: if a class has any member whose destruction order matters (a member that other members use in their destructors, or the `event_unique_ptr`/mutex/`unique_ptr` members of a class that registers `this` anywhere), declare the **struct fields in reverse of the C++ order** only when upstream's destructor, or a member destructor, reads another member. Tag it `// [gap: drop order]` on the struct and ask the orchestrator. Otherwise use declaration order.
- **RAII locals** (`auto const lock = std::unique_lock{…}`, R4.19; `tr_sys_file_t` guards) become guard values whose `Drop` releases. A guard local's lifetime ends at the end of its Rust block, which equals the C++ scope.
- `std::unique_ptr<T, Deleter>` with a custom deleter (`evbase_unique_ptr`, `utils-ev.h:26`; `libdeflate_compressor` with function-pointer deleter, `rpc-server.h:182`): a struct holding the raw pointer, with `impl Drop` calling the translated deleter (`EventBaseDeleter::operator_call`, `utils-ev.cc:14`).
- `std::unique_ptr<T>` is `Option<Box<T>>` (R4.14). Dropping the `Option` runs `T`'s destructor, equal to C++.
- Do not add `Drop` for types that C++ leaves with a trivial destructor.

### R4.8 Constructors, initialisation

A constructor is `pub fn new…(…) -> Self` (names §2.2), as the sole function in its own `impl` block (R4.3). It is built exactly like this:

1. After the `//| {` of the constructor: `let mut this = Self { <every field> };` listing **all fields in declaration order**. Each value is, in order of priority: the constructor's mem-initialiser; the field's default member initialiser (translated in place; copy the expression); value-initialisation (`0`, `false`, `Vec::new()`, `Default::default()`, `std::ptr::null_mut()`).
2. The constructor body's statements follow, using `this.field`.
3. At the closing `}`: `this` is the last expression.

Delegating constructors (`: tr_interned_string{ std::string_view{…} }`, `interned-string.h:33`) call the other `new…` and bind it: `let mut this = Self::new__N(…);` and the body continues.

- **`= default` default constructor** (`tr_error() = default;`, `error.h:17`) and the **implicit default constructor** of a class that upstream default-constructs (§2.2): `pub fn new() -> Self { Self {…defaults…} }` (`new()` holds the struct literal), plus a glue `impl Default for X { fn default() -> Self { Self::new() } }` (`Default` delegates to `new()`, never the reverse); the implicit one is emitted at the class's `};` after the struct. Glue impls have no `//|` line of their own and are not deviations.
- **Constructors with no body and no mem-inits** are still emitted.
- **Aggregate/brace initialisation** `auto x = Foo{ a, b };` of a struct without `new()` (no explicit or implicit default constructor, D-047c) is a struct literal `Foo { first_field: a, second_field: b }` in declaration order. Omitted trailing members take their default member initialiser or zero. `Foo{}` or `Foo x = {};` is the all-defaults literal when `Foo` has no `new()`; when it has one, `Foo{}` is `Foo::new()` (D-047c). "Upstream default-constructs" (§2.2) means that some in-scope upstream file writes `Foo{}`, `Foo x;`, `Foo x{}`, `std::vector<Foo>(n)` or `resize`, or a container default-inserts `Foo`. `auto x = size_t{};` is `0usize`; `auto x = std::string{};` is `Vec::new()`; `auto x = std::vector<T>{};` is `Vec::new()`.
- **Copy and move constructors** without a body (`= default`) are not translated as functions: a copyable class derives `Clone` (R4.2.3); copy is `.clone()` (R4.9). `= delete` ones are tagged and ignored. A user-defined copy constructor with a body is `impl Clone for X { fn clone(&self) -> Self { … } }` holding the translated body, at the constructor's position (R4.9 for assignment and move).
- An empty class template whose parameter is unused gets the field `_phantom: std::marker::PhantomData<T>` (glue).
- **`explicit`/converting constructors** are plain `new…`. The implicit conversion at use sites is written as an explicit call. A C++ call that implicitly converts through a converting constructor spells out `X::new…(arg)`.
- **Objects whose `this` is handed out during construction** (`event_new(…, this)` in the member initialiser `timer-ev.cc:165`, `BoundSocket` `session.cc:414`): every constructor of such a class returns `Box<Self>`, built as `let this_ptr: *mut Self = Box::into_raw(Box::new(Self { … }));` (D-046). The field(s) whose initialiser mentions `this` are set to a null/empty placeholder in that literal. Every placeholder assignment and every constructor-body statement goes through `this_ptr` (`(*this_ptr).field`, in one `unsafe` block with one SAFETY note), and the constructor ends with `unsafe { Box::from_raw(this_ptr) }`. No `[gap: this escapes in constructor]` tag is written (§12 Q3).
- `std::make_unique<X>(…)` of such a class is `X::new…(…)` (already a `Box`), never `Box::new(X::new…(…))`.
- **A default member initialiser that refers to another member** (`queue_tail_ = &queue_`, `log.cc`): a placeholder (null) in the struct literal, then the assignment as the first statement after construction (`this.queue_tail_ = &mut this.queue_`), with `Box<Self>` if the object must not move (escape rule above). A mem-initialiser that reads an earlier member reads `this.<member>` after the literal in the same way.
- A member initialiser that throws is not translatable (no exceptions, R4.24).

### R4.9 Copy and move semantics

- **Copy** of a class object: `.clone()` (the type derives `Clone`, R4.2.3). Copy of a `Copy` type is plain assignment. Copy of a `std::string`/`std::vector`: `.clone()`.
- **Pass by value** of a class type is a by-value Rust parameter. A caller that keeps using its variable passes `x.clone()`.
- **`std::move(x)`** on a field or through a reference/pointer (anything Rust cannot move out of): `std::mem::take(&mut x)` (the type has a default value; every class with a default constructor has `Default` glue, R4.8). **`std::move(x)`** on a local variable or by-value parameter: plain `x`. `std::move` on a temporary: drop `std::move`. If rustc reports use-after-move after plain `x`, switch to `std::mem::take(&mut x)` and log a `compile` deviation. `std::forward<T>(x)` is `x`.
- **User-defined copy assignment** with a body is `fn clone_from(&mut self, source: &Self)` in the class's `impl Clone`.
- **User-defined move constructor / move assignment** with a body are inherent methods `new_move(other: &mut Self) -> Self` / `operator_move_assign(&mut self, other: &mut Self)`, called explicitly at the C++ sites that invoke them (`std::move` of an lvalue into a new object or an assignment). Where the invocation is implicit and cannot be spotted, tag `// [gap: implicit move]`.
- **Move-only** classes (`ObserverTag`, `observable.h:26`; `tr_variant`, `variant.h:216`) derive nothing; Rust move is the default.
- `std::swap(a, b)` is `std::mem::swap(&mut a, &mut b)`; `std::exchange(a, v)` is `std::mem::replace(&mut a, v)`.
- **A moved-from C++ object stays usable. A Rust one stays usable only via `take`.** Upstream relies on this in places (`move-assign to ensure the reserve memory is cleared`, `bitfield.h:138`: `flags_ = std::vector<uint8_t>{};` is `self.flags_ = Vec::new();`).
- `const` has no mapping: it is dropped, and `const` locals are non-`mut` `let` bindings.

### R4.10 `auto`, locals, control flow

- `auto const x = e;` and `T const x = e;` are `let x = e;` (add `: T` when `T` is written or the literal type needs fixing). `auto x = e;` / `T x = e;` is `let mut x = e;` (omit `mut` only for variables never assigned and never passed `&mut`, which rustc warns about anyway).
- Uninitialised locals `T x;`: `let mut x: T = <zero>;` where `<zero>` is the value the C++ zero-initialisation or indeterminate contents most plausibly give (`0`, `false`, `null`, `Default::default()`). For arrays and structs `std::mem::zeroed()` with a SAFETY note. Prefer typed zero.
- `auto const [a, b] = f();` (`announcer.cc:170`) is `let (a, b) = f();`.
- `if (init; cond)` (`peer-mgr.cc:936`, `if (auto it = …; it != end)`) is `{ let it = …; if cond { … } }` with the optional `else` inside the same block. For `if (init; cond)` the extra outer `{` opens with the `if`, and its `}` is written after the `//| }` that ends the whole `if`/`else` chain (`} }`).
- **`for (init; cond; inc)`** is always: `{ init; while cond { body; inc } }`. If the loop body contains `continue`, wrap the body: `while cond { 'cont: { body… (continue → break 'cont) } inc }` (labels unique per function).
- **range-for:** `for (auto const& x : c)` is `for x in c.iter()`; `for (auto& x : c)` is `for x in c.iter_mut()`; `for (auto x : c)` (by value, `Copy` elements) is `for x in c.iter().copied()` (clone otherwise); `for (auto const [k, v] : m)` is `for (k, v) in m.iter()`. A translated container class used in a range-for (`for (auto const& [k, v] : map)` over `tr_variant::Map`) gets glue `iter()`/`iter_mut()` on the class, emitted after the struct (rule-mandated); callers never reach into private storage. Containers that are `Vec`, array, `BTreeMap`, `BTreeSet`, `HashMap`, `VecDeque` as per R4.15.
- **`while`**, **`do { } while (c);`** is `loop { body; if !(c) { break; } }`, with `continue` handled as in `for`.
- **`for (;;)`** is `loop {`, with `break` and `continue` as for `while`.
- **`(void)expr;`** is `let _ = expr;` (D-047d).
- **Assignment in a loop condition** `while ((c = f()) != X)` is `while { c = f(); c != X } { … }`, so the assignment keeps upstream's evaluation order (D-042). The `if` form above is unchanged.
- **`switch`**:
  - No fallthrough: `match v { A => {…} B | C => {…} _ => {…} }` where each `case X:` label is a pattern (enumerators and constants are `const`s), empty-body label groups are joined with `|`, a trailing `break;` is dropped, `default:` is `_ =>`. A mid-body `break;` is `break 'sw;` and the `match` is wrapped in `'sw: { … }`.
  - With any non-empty fallthrough (`[[fallthrough]]`, `bandwidth.cc:230-247`): use the flag form. Compute the entry index, then run each case body in order as `if __c <= k { … }`:

```rust
let __c: i32 = match io.priority() { TR_PRI_HIGH => 0, TR_PRI_NORMAL => 1, TR_PRI_LOW => 2, _ => 3 /* default */ };
'sw: {
    if __c <= 0 { high.push(io.get()); /* [[fallthrough]] */ }
    if __c <= 1 { normal.push(io.get()); /* [[fallthrough]] */ }
    if __c <= 2 { low.push(io.get()); break 'sw; }
    if __c <= 3 { TR_ASSERT_MSG!(false, "invalid priority"); break 'sw; }
}
```

    The default case's index is its position in the case list (position of `default:`). `break` becomes `break 'sw`.
- **`goto L;`** (`peer-mgr.cc:947`, `goto EXIT;`): forward `goto` to a label in the same function is `break 'L;` out of a labelled block `'L: { … }` that starts at the first statement of the innermost block that contains both the `goto` and the label, and ends immediately before the label. The labelled statements after the label follow the closing of that block. Backward `goto` is `// [gap: backward goto]`.
- **Ternary** `c ? a : b` is `if c { a } else { b }`. **Comma operator**: split into statements. **Conditional with assignment** `if ((x = f()) != 0)` is `{ x = f(); if x != 0 { … } }` when `x` is not otherwise used in an `else` chain; otherwise `// [gap: assignment in condition]`.
- **`!x`** on an integer/pointer is `x == 0` / `x.is_null()`; `if (ptr)` is `if !ptr.is_null()`; `if (opt)` is `if opt.is_some()`; `if (error)` on `tr_error` is `if error.operator_bool()` (R4.21); `if (n)` on an integer is `if n != 0`.
- `&&`, `||`, `!` between booleans are the same. Bitwise `&`, `|`, `^`, `~` are `&`, `|`, `^`, `!` (R4.18).
- **Local macros** are R4.22.
- **Lambdas** are R4.16.
- `ASSERT_NE(p, nullptr)`/`EXPECT_NE` on an accessor that returns `Option` (R4.13) is `ASSERT_TRUE!(p.is_some())` (rule-mandated, same strength).
- **`return;` inside `void` functions** is `return;`.
- **`[[maybe_unused]] auto const val = …;`** is `let val = …;`.

### R4.11 `std::optional`, `std::pair`, `std::tuple`, `std::variant`

| C++ | Rust |
|---|---|
| `std::optional<T>` | `Option<T>` |
| `std::nullopt`, `return {};` (optional return), `= {}` | `None` |
| `return value;` | `Some(value)` |
| `opt.has_value()`, `if (opt)`, `opt != std::nullopt` | `opt.is_some()` |
| `*opt`, `opt.value()` (read) | `opt.unwrap()` (Copy/clone) or `opt.as_ref().unwrap()` (by reference); `opt.as_mut().unwrap()` for `*opt` as an lvalue |
| `opt->member` | `opt.as_ref().unwrap().member` (mutating: `as_mut()`) |
| `opt.value_or(x)` | `opt.unwrap_or(x)` |
| `opt.emplace(args)`, `opt = v` | `opt = Some(T::new…(args))`, `opt = Some(v)` |
| `opt.reset()` | `opt = None` |
| `std::optional<T>` where `T` is `T&`-like | not used in 4.1.4 |
| `std::pair<A, B>`, `std::make_pair`, `std::tuple<…>`, `std::make_tuple` | `(A, B)`, `(a, b)`, `(…)` |
| `p.first` `p.second` / `std::get<N>(t)` | `p.0` `p.1` / `t.N` |
| `std::tie(a, b) = f();` (`variant.h`-style, `net.h:503`) | `(a, b) = f();` |
| `std::monostate` | `()` |
| `std::nullptr_t` value or alternative | `shim::nullptr_t` (unit struct) |
| `std::variant<A, B, …>` | a `pub enum` (see below) |

**`std::variant`:** one enum per distinct `std::variant<…>` type. If it has a `using` alias, the enum has the alias's name. Otherwise it is named `<Owner>__<field>` (the variant stored in the field `val_` of `tr_variant`, `variant.h:397`, is `tr_variant__val_`). Alternatives are named by index: `Alt0(T0)`, `Alt1(T1)`… (`std::monostate` is `Alt0(())`). The enum has no derives except those R4.2.3 allows. Generate the helper `impl <enum> { fn index(&self) -> usize }`.

| C++ | Rust |
|---|---|
| `val_.emplace<T>(…)` / `val_ = x` | `self.val_ = V::AltI(x)` where `I` is the index of `T` in the variant's list |
| `std::get_if<T>(&val_)` (`variant.h:315`) | `match &self.val_ { V::AltI(x) => Some(x), _ => None }` (`&mut` for mutation) |
| `std::get_if<Index>(&val_)` (`variant.h:330`) | same with the literal index |
| `std::holds_alternative<T>(val_)` (`variant.h:361,365`) | `matches!(self.val_, V::AltI(_))` |
| `std::visit(visitor, val_)` (`variant.h:377`) with a visitor of N `operator()` overloads | a visitor glue trait defined by the variant's owner (`tr_variant`: `tr_variant__Visitor` / `__VisitorMut`, by reference); visitors implement it |
| `val_.index()` | `val_.index()` |

The `tr_variant` itself is a template-constructor type (`tr_variant(Val&& value)`, `variant.h:226`) with many `operator=` overloads. Each used `Val` becomes one overload `new__N`/`operator_assign__N` (§2.2). Choose the set of overloads from the `operator=` declarations in `variant.h`, not by inventing a trait.

### R4.12 Default arguments

Rust has none. The declaration keeps its parameter (the `= default` is in the `//|` text). **Every call site passes the argument explicitly, copying the default expression.** Example: `void set(size_t nth, bool value = true);` (`bitfield.h:48`) is `pub fn set(&mut self, nth: usize, value: bool)`; `bf.set(idx)` becomes `bf.set(idx, true)`; `tr_error* error = nullptr` (`file.h:134`) at a call that omits it becomes `None` (R4.13). For defaults in templates and constructors the same applies.

### R4.13 Pointers, references, `const`

Decide by this ordered list. The first matching row wins.

| C++ | Rust |
|---|---|
| `T&` / `T const&` (parameter, local alias, return) | `&mut T` / `&T` |
| `T&&` (rvalue reference parameter) | `T` (by value) |
| **parameter** `T*` / `T const*` that is compared to `nullptr` anywhere in the function (a comparison inside `TR_ASSERT` / `TR_ASSERT_MSG` does not count), or has a default `= nullptr`, and is used as a single object (not indexed, not advanced) | `Option<&mut T>` / `Option<&T>`; `nullptr` argument is `None`; `&x` argument is `Some(&mut x)`; `if (p)` is `if let Some(p) = p` / `p.is_some()` |
| **parameter** `T*` / `T const*` that is only forwarded to a callee whose parameter is `Option<&…>` | `Option<&mut T>` / `Option<&T>` |
| **parameter** `T*` / `T const*` that the function only dereferences (`*p`, `p->`) or forwards, and never indexes, advances, stores or compares | `&mut T` / `&T`; the `&x` argument is `&mut x` / `&x` |
| `T**` parameter (an output pointer to a pointer, `tr_variant** setme`) | `&mut *mut T` |
| **returned** `T*` from the `tr_variant`-style accessor templates whose callers write `if (auto* x = v.get_if<T>())` (`get_if`, `find_if`, `value_if`) | `Option<&mut T>` / `Option<&T>` (this row wins over "returned" in the last row). Every other returned pointer stays raw. |
| any other pointer: **indexed or advanced** (`p[i]`, `p + n`, `++p`), stored in a field, returned, a local, `T*` in a container, a pointer-and-length pair | `*mut T` / `*const T` (R4.1 for `char`/`void`) |
| `T* const`, `T const* const` | same as `T*`, `T const*` |
| function pointer type (`void (*)(void*)`) | R4.16 |

Notes:

- The Rust signature of an already translated function is authoritative at call sites. Do not re-decide for a callee.
- **Pointer-and-length pairs** (`uint8_t const* raw, size_t byte_count`, `bitfield.h:63`) stay as two parameters `raw: *const u8, byte_count: usize`. They are not converted to slices (§12 Q4); a slice built from such a pair uses `shim::slice_from_raw_parts` (R4.15).
- **`const` overloads that delegate through `const_cast<X*>(this)`:** the Rust `&self` method must not create `&mut` from `&self`. Mark the site `// [gap: const_cast this]` and list it; Phase 4 Miri decides (known sites: `variant.rs` `find__2`, `find_if__2`, `get_if__2`, `get_if__4`, `value_if__2`; §7).
- Operations on raw pointers: `p[i]` is `*p.add(i)` (index via `usize`), `p + n` is `p.add(n)`, `p - q` is `p.offset_from(q)`, `++p` is `p = p.add(1)`, `*p` is `*p`, `p->x` is `(*p).x`, `p == nullptr` is `p.is_null()`. All inside `unsafe { }` with a SAFETY note (§7).
- `reinterpret_cast<T*>(p)`, `const_cast<T*>(p)`, `static_cast<T*>(p)` between pointer types: `p as *mut T` (or `*const T`).
- `sizeof(x)` is `std::mem::size_of::<T>()` (use `size_of_val(&x)` for a value, `std::mem::size_of_val(&*p)` for `sizeof(*p)`); `alignof` is `std::mem::align_of::<T>()`.
- `&x` as an `&`-operator in C++ is `&mut x as *mut T` when a raw pointer is wanted, otherwise `&mut x`/`&x` by the table.
- `T* = nullptr` field: `std::ptr::null_mut()` (R4.8).
- References stored in classes: R4.2.5.
- **Function-pointer types and `std::function` signatures** (R4.16) take their parameters from the table above (D-047f).
- **A `const` member that takes a mutable reference to an element of the object and does not use `this`** (`lru-cache.h:80`, `void erase(Entry& entry) const`) is an associated fn without receiver, logged as a `compile` deviation (D-047b). Its `&self` form would alias the `&mut`.

### R4.14 Smart pointers

| C++ | Rust |
|---|---|
| `std::unique_ptr<T>` | `Option<Box<T>>` (`Option<Box<dyn Trait>>` for interface classes) |
| `std::make_unique<T>(args)` | `Some(Box::new(T::new…(args)))` (interface-typed: `Some(Box::new(impl_struct) as Box<dyn Trait>)`) |
| `up.get()` | `up.as_deref_mut().map_or(std::ptr::null_mut(), \|r\| r as *mut T)` |
| `*up`, `up->x` | `up.as_ref().unwrap()` / `up.as_mut().unwrap()` |
| `up.reset()`, `up = nullptr` | `up = None` |
| `if (up)` | `if up.is_some()` |
| `std::unique_ptr<T, D>` (custom deleter) | R4.7 |
| `std::shared_ptr<T>` | `shim::SharedPtr<T>` (§11): `Arc`-backed, with unsynchronised mutable access via `get()` |
| `std::make_shared<T>(args)` | `shim::make_shared(T::new…(args))`; for an `enable_shared_from_this` class `shim::make_shared_esft(…)` |
| `new T(args)` / `delete p` | `Box::into_raw(Box::new(T::new…(args)))` / `drop(Box::from_raw(p))` (SAFETY note) |
| `std::weak_ptr<T>`; `.lock()`; `.expired()` | `shim::WeakPtr<T>`; `.lock()`; `.expired()` |
| `std::enable_shared_from_this<T>` base (`peer-io.h:62`, `ip-cache.h:37`) | a field `weak_this: shim::WeakPtr<T>` filled by `make_shared`; `shared_from_this()` is `self.weak_this.lock()` |
| `sp.get()` | `sp.get()` (returns `*mut T`) |
| `sp.use_count()` | `sp.use_count()` |

### R4.15 Strings and containers

**Strings are bytes.** Transmission strings may hold non-UTF-8 (see `tests/libtransmission/assets/bad-utf8-path.torrent` and `tr_strv_replace_invalid`, `utils.h:197`).

| C++ | Rust |
|---|---|
| `std::string` | `Vec<u8>` |
| `std::string_view` | `&[u8]` (field: `&'static [u8]` only when upstream stores a view of static or process-lifetime data; otherwise `*const [u8]`, tagged `// [gap: stored string_view]`) |
| `std::string const&`, `std::string_view const&` | `&Vec<u8>` / `&[u8]` |
| `std::span<T>` / `std::span<T const>` | `&mut [T]` / `&[T]` |
| `char const*` (C string) | `*const c_char`; literal `"x"` is `c"x".as_ptr()` |
| `"literal"` (as `char const[]` in an expression) | `b"literal"` (type `&[u8; N]`, which coerces to `&[u8]`) |
| `"literal"sv`, `"literal"s` | `sv!("literal")` (a `&'static [u8]`) / `b"literal".to_vec()`. `sv!` is const-evaluable (it expands to `"…".as_bytes()`), so it is also used in `const`/`static` tables. |
| `std::string_view{ "literal" }` | `b"literal"` (the literal row wins over the C-string row below) |
| `std::string_view{ptr, len}`, `assign(p, p + n)`, any slice from a pointer-and-length pair | `shim::slice_from_raw_parts(ptr, len)` / `slice_from_raw_parts_mut` (null-safe: an empty slice when `len == 0`); never `std::slice::from_raw_parts` directly |
| stored or returned `std::string_view` that points into a caller buffer | `*const [u8]` (no `'static` lies) |
| `std::string_view{c_str}` (not a literal) | `shim::cstr_to_sv(ptr)` (`unsafe`; SAFETY: NUL-terminated) |
| `s.c_str()` / `s.data()` | `shim::c_str(&s)` (copies and appends NUL; the returned guard must outlive the use) / `s.as_ptr()` |
| `s.size()`, `std::size(s)`, `s.empty()`, `std::empty(s)` | `s.len()`, `s.len()`, `s.is_empty()`, `s.is_empty()` |
| `s[i]`, `s.at(i)` | `s[i as usize]` (panics on OOB, §4.24) |
| `s.assign(sv)` / `s = sv` | `s = sv.to_vec()` |
| `s += sv`, `s.append(sv)`, `s.push_back(c)` | `s.extend_from_slice(sv)`, same, `s.push(c)` |
| `s.insert(std::begin(s), std::begin(p), std::end(p))` (`error.h:64`) | `s.splice(0..0, p.iter().copied()).for_each(drop);` |
| `s.substr(pos, n)`, `sv.substr(…)` | `sv[pos..pos + n]` with C++ clamping spelled by the code (`std::min`) |
| `sv.find(x)`, `sv.starts_with`, `sv.ends_with`, `sv.remove_prefix(n)` | `shim::sv_find`, `shim::sv_starts_with`, `shim::sv_ends_with`, `sv = &sv[n..]` |
| `sv == other` | `sv == other` (`[u8]` equality); against a literal `sv == b"x"[..]` |
| `std::string::npos`, `SIZE_MAX` | `usize::MAX` |
| string concatenation `a + b` | `[a, b].concat()` |
| `std::to_string(n)` | `n.to_string().into_bytes()` |
| `std::wstring`, `std::wstring_view`, `wchar_t` | not translated (Windows only); the declarations are inactive-platform lines (R4.27) |

**Containers.** Iterators into `Vec`, arrays and `VecDeque` are `usize` positions with `end()` equal to `len()`. Iterators into maps and sets are expressed with the key and the map operations below.

| C++ | Rust |
|---|---|
| `std::vector<T>` | `Vec<T>` |
| `v.push_back(x)`, `v.emplace_back(a, b)` | `v.push(x)`, `v.push(T::new…(a, b))` |
| `v.back()`, `v.front()`, `v.pop_back()` | `v.last().unwrap()` / `v.last_mut().unwrap()`, `v.first().unwrap()`, `v.pop()` |
| `v[i]`, `v.at(i)`, `v.size()`, `v.empty()`, `v.clear()`, `v.reserve(n)`, `v.resize(n)`, `v.resize(n, x)` | `v[i as usize]`, same, `v.len()`, `v.is_empty()`, `v.clear()`, `v.reserve(n)`, `v.resize(n, Default::default())`, `v.resize(n, x)` |
| `std::data(v)` / `v.data()` | `v.as_ptr()` (`as_mut_ptr()` when mutated) |
| `v.erase(it)`, `v.erase(first, last)`, `v.insert(it, x)` | `v.remove(it)`, `v.drain(first..last)`, `v.insert(it, x)` |
| `std::array<T, N>` | `[T; N]` (`std::size(a)` is `a.len()`; `a.fill(x)`; `std::data(a)` is `a.as_ptr()`) |
| `std::deque<T>` | `std::collections::VecDeque<T>` |
| `std::list<T>` | `std::collections::LinkedList<T>` |
| `std::ostringstream`, `std::stringstream` | `Vec<u8>` written with `bwrite!` (§5.1) |
| `std::map<K, V[, Cmp]>` | `BTreeMap<K, V>` (a non-default `Cmp` such as `std::less<>` on transparent keys is the default; `std::greater<>` wraps keys in `std::cmp::Reverse`) |
| `std::set<K[, Cmp]>` | `BTreeSet<K>` |
| `std::unordered_map<K, V>` / `std::unordered_set<K>` | `HashMap<K, V>` / `HashSet<K>` (iteration order is unspecified in both; code relying on it gets `// [gap: unordered iteration order]`) |
| `m.find(k)`, `it != m.end()` | `m.get(&k)` is `Some`; `m.find(k) == m.end()` is `m.get(&k).is_none()`. `it->first`, `it->second` are the tuple parts of `m.get_key_value(&k)`. |
| `m[k]` | `m.entry(k).or_default()` (mutable) / `m[&k]` (read of known key) |
| `m.insert({k, v})`, `m.emplace(k, v)`, `m.try_emplace(k, args)` (`announcer.cc:170`) | `m.insert(k, v)` returning the old value; `try_emplace` is `match m.entry(k) { Vacant(e) => { e.insert(v); true } Occupied(_) => false }` |
| `m.insert_or_assign(k, v)` (`move-test.cc:42`) | `m.insert(k, v);` |
| `m.erase(k)`, `m.size()`, `m.empty()`, `m.clear()`, `m.count(k)`, `m.contains(k)` | `m.remove(&k)`, `m.len()`, `m.is_empty()`, `m.clear()`, `m.contains_key(&k) as usize`, `m.contains_key(&k)` |
| `std::find(b, e, x)` | `v.iter().position(\|e\| *e == x).unwrap_or(v.len())` |
| `std::find_if(b, e, f)` | `v.iter().position(f).unwrap_or(v.len())` |
| `std::remove_if` + `erase` idiom | `v.retain(\|e\| !f(e))` |
| `std::sort(b, e)`, `std::sort(b, e, cmp)` | `v.sort_by(\|a, b\| …)` with `Ordering` built from `cmp` (`cmp(a, b)` true is `Less`, else false-and-reverse-false is `Equal`/`Greater`); C++ `std::sort` is unstable, so Rust uses `sort_unstable_by` |
| `std::stable_sort` | `sort_by` |
| `std::lower_bound` / `std::upper_bound` / `std::binary_search` | `v.partition_point(\|e\| …)` positions; `binary_search` is `partition_point` plus equality check |
| `std::min`, `std::max` | integers: `std::cmp::min`, `std::cmp::max`; floats: `if b < a { b } else { a }` / `if a < b { b } else { a }` (C++ semantics for NaN and ties) |
| `std::fill_n(p, n, x)` (`bitfield.cc:42`) | `unsafe { for i in 0..n { *p.add(i) = x; } }` (the `for` over a range is permitted here, see the note under the table) |
| `std::copy(b, e, out)`, `std::copy_n` | `ptr::copy_nonoverlapping` for pointers, `extend_from_slice`/index loop for `Vec` |
| `std::accumulate`, `std::any_of`, `std::all_of`, `std::count_if`, `std::equal` | `.iter().fold(…)`, `.iter().any(…)`, `.iter().all(…)`, `.iter().filter(…).count()`, slice `==` |
| `std::count(b, e, x)` | `c.iter().filter(\|e\| **e == x).count()` |
| `std::begin(c)`, `std::end(c)` | `0` and `c.len()` for sequence iterators |
| `std::transform(b, e, out, f)` | `for i in b..e { out[i - b] = f(&v[i]); }` (index loop) |
| `std::copy_if(b, e, out, f)` | `out.extend(v[b..e].iter().filter(\|e\| f(e)).cloned())` |
| `std::for_each(b, e, f)` | `v[b..e].iter().for_each(f)` |
| `std::find_first_of(b, e, fb, fe)` | `v[b..e].iter().position(\|e\| s[fb..fe].contains(e)).map_or(e, \|i\| b + i)` |
| `std::find_if_not(b, e, f)` | `v[b..e].iter().position(\|e\| !f(e)).map_or(e, \|i\| b + i)` |
| `std::unique(b, e)` | `v.dedup()` (then the new end is `v.len()`) |
| `sv.rfind(x)` | `sv.iter().rposition(\|c\| *c == x)` (`usize::MAX` when `None`) |
| `memcmp`, `memcpy`, `strlen` | `libc::memcmp`, `libc::memcpy`, `libc::strlen` |
| `std::from_chars` (integers) | `shim::from_chars_int` (replaced std library, deviation) |
| `std::locale` | `shim::locale` |
| `<random>` (`std::mt19937`, `std::random_device`, `std::uniform_int_distribution`) | `shim::random::{mt19937, random_device, uniform_int_distribution}` with libstdc++ algorithms (deviation `replaced-library`) |
| `small::*` | §5.2 |
| `std::iota(b, e, v)` | loop assigning `v`, `v+1`, … (wrapping for unsigned) |
| `std::fill(b, e, x)` / `v.assign(n, x)` | `.fill(x)` / `v.clear(); v.resize(n, x)` |
| `std::min_element` / `std::max_element` | index loop keeping the first minimum / maximum (C++ tie rule: first) |
| `std::distance(a, b)` | index difference `b - a` as `isize` |
| `std::equal_range` / `std::lower_bound` / `std::upper_bound` on sorted ranges | `partition_point` with the C++ comparator: `lower_bound` `\|e\| comp(e, value)`, `upper_bound` `\|e\| !comp(value, e)`; `equal_range` gives both |
| `std::search` | window search returning the first match index, or `len` when none |
| `std::advance(it, n)` | index `+= n` |
| `sv.find_first_of`, `sv.find_first_not_of`, `sv.find_last_of`, `sv.find_last_not_of` | `shim::sv_find_first_of`, `sv_find_first_not_of`, `sv_find_last_of`, `sv_find_last_not_of` (return `usize`, `npos` is `usize::MAX`; §11) |
| `sv.remove_suffix(n)` | `sv = &sv[..sv.len() - n]` |
| `std::string(n, ch)` | `vec![ch; n]` |
| `rbegin()` / `rend()` iteration | `.iter().rev()` |
| `set.reserve(n)` on a `BTreeSet` | no Rust, tagged `[no-equivalent: BTreeSet has no capacity]` |
| initializer-list `insert({a, b})` | one `insert` per element, in order |
| any algorithm or container call not listed | `// [gap: stl <name>]` |

(The `for` loop spelled by the `fill_n` row is the one place where a plain `for i in 0..n` is allowed instead of R4.10's `while`: it is a mapping of a library call, not of a C++ loop.)

### R4.16 Callbacks, `void*` user data, lambdas, `std::function`

- **Function pointer types** (`using CanRead = ReadState (*)(tr_peerIo* io, void* user_data, size_t* setme_piece_byte_count);`, `peer-io.h:66`) are `pub type CanRead = Option<fn(*mut tr_peerIo, *mut c_void, *mut usize) -> ReadState>;` (parameters follow R4.13; `Option` always, so `nullptr` and `if (cb)` work; calls are `(cb.unwrap())(…)`). A function pointer that is handed to C (libevent, curl, libutp, …) is `Option<unsafe extern "C" fn(…)>` instead, and its target is `unsafe extern "C" fn`.
- **`void* user_data`** stays `*mut c_void`. The signature keeps it (`peer-io.h:88`, `session.h:844`, `timer.h:54`). The caller passes `this as *mut c_void` or `&mut x as *mut T as *mut c_void`. The callback casts it back: `static_cast<EvTimer*>(vself)` is `vself as *mut EvTimer`, then `unsafe { (*p).handleTimer() }`. Do not turn user data into closures or generics. That is Phase 6.
- **`std::function<R(A…)>`:** by value or `&&`, or stored in a field: `Box<dyn FnMut(A…) -> R>`; nullable (`if (callback_)`, a default `= {}`): `Option<Box<dyn FnMut(A…) -> R>>`, with the call `callback_()` as `(self.callback_.as_mut().unwrap())()`; by `const&` (only called): `&mut dyn FnMut(A…) -> R`. Examples: `Timer::set_callback(std::function<void()>)` `timer.h:28`; `using tr_announce_response_func = std::function<void(tr_announce_response const&)>;` `announcer.h:133` is `pub type tr_announce_response_func = Box<dyn FnMut(&tr_announce_response)>;`; `std::function<bool(std::string_view name)> const& test` `file.h:554` is `test: &mut dyn FnMut(&[u8]) -> bool`. A `std::function` that C++ copies is `// [gap: std::function copy]`.
- **Lambdas** `[caps](params) { body }` are `|params| { body }`: `[&]`/`[this]`/`[&x]` are non-`move` closures; `[=]`/`[x]`/`[x = std::move(y)]` are `move` closures that capture clones (or the moved value). A lambda in a `constexpr auto` (`session-thread.cc:238`) is `let` with the closure. A lambda that crosses threads wraps its captures in `shim::AssertSend` (R4.19). A captureless lambda handed to C as a function pointer (`session-thread.cc:238`, `ToggleLooping`) is a nested `unsafe extern "C" fn` item.
- **By-reference captures in a stored `std::function`, or in any `[&]` lambda whose captures conflict with the borrow checker** (D-040, D-047h): the lambda becomes a `move` closure over raw pointers to the captured locals, taken just before the lambda (`let called__p: *mut bool = &mut called;`). Each use inside is `unsafe { *called__p }` with the note `// SAFETY: <local> outlives every call of the closure, as in upstream`. Outside the closure the local is used directly. Variable types and the closure's parameter list stay as upstream (no `Rc<Cell>`, no added parameters). Captured `this` follows R4.4 (`self as *mut Self`). Rule-mandated, not a deviation.
- **A `std::function` member called from a `const` member function:** the calling method takes `&mut self`, and a `compile` deviation is logged (as `observable.006`).
- **`std::bind`, `std::mem_fn`**: closure with the same effect.
- **libevent callback trampolines** are in §6.3.

### R4.17 Static and global state

| C++ | Rust |
|---|---|
| namespace-scope `constexpr`/`const` with a literal or const-evaluable initialiser (`inline constexpr auto TrLogMaxQueueLength = 10000U;` `log.h:71`; `auto inline constexpr TrAnnounceTimeoutSec = std::chrono::seconds{ 45 };` `announcer-common.h:180`) | `pub const NAME: T = value;` (`std::chrono::seconds{45}` is `seconds(45)`, a `const fn` of the shim) |
| `static auto constexpr` member (`handshake.h:320` `HandshakeTimeoutSec`) | `pub const NAME: T` as an associated const in `impl Class`, (declared at the member's line, own `impl` block) |
| constants whose initialiser Rust cannot evaluate at compile time | `pub static NAME: shim::Global<T> = shim::Global::new(\|\| init);` accessed `unsafe { NAME.get() }` |
| mutable global, static member, function-local `static` (`static inline auto dh_pool = small::max_size_vector<DH, …>{};` `handshake.h:263`; `static auto* const counts = new small::map<…>{};` `log.cc:278`; `static auto map = …` function-local, `rpcimpl.cc:2058`) | `static NAME: shim::Global<T> = shim::Global::new(\|\| init);` (a generic static data member is a `shim::TypeMap`, R4.6; function-local ones are declared inside the fn; a static data member is a module-level static named `Class__NAME`, and `Class::NAME` is written `Class__NAME`); accessed `unsafe { NAME.get() }` returning `&mut T`; SAFETY: "same discipline as upstream (guarded by <mutex> / single thread)" |
| `static inline auto n_peers = std::atomic<size_t>{};` (`peer-msgs.h:177`) | `static n_peers: std::sync::atomic::AtomicUsize = AtomicUsize::new(0);` (R4.19) |
| `static std::once_flag` + `std::call_once` (`utils.cc:796`) | `static once: std::sync::Once = Once::new();` with `once.call_once(\|\| { … });` |
| `static` member function | associated fn without receiver (R4.3) |
| static data member defined out of line in another module's `.cc` (`Config::memory`, `values.h` / `utils.cc:74`) | emitted at its definition as `pub static Class__name: shim::Global<T>`; the declaration line in the class is tagged `[no-equivalent: static member; definition in <file>]` |
| constant whose type is not const-constructible | `shim::Global<T>` as above |

For static members declared `static auto constexpr Name = …;` inside a class, the Rust is an associated constant: `impl Class { pub const Name: T = value; }` (own `impl` block, emitted at the member's line). References are `Class::Name`.

Note for `Global<T>`: initialisation is lazy on first access, thread-safe (it uses `std::sync::OnceLock` inside); that mirrors C++ function-local statics and is a harmless superset for namespace-scope ones.

### R4.18 Integer conversions and overflow

C++ wraps unsigned arithmetic, truncates on narrowing, converts silently between signed and unsigned, and promotes small types to `int`. Rust panics or refuses. Use exactly these operations. They are mechanical and never depend on whether you think the case can occur.

**Step 1: classify the operand types after C++ promotion.**

- `bool`, `char`, `u8`, `i8`, `u16`, `i16`, enum-with-small-underlying-type values are promoted to `int` (`i32`) before any arithmetic, bit or shift operation. Spell the promotion: `(x as i32)`.
- `u32` stays `u32`. `i32`, `i64`, `u64`, `usize`, `isize` stay.

**Step 2: usual arithmetic conversions** for a binary operation or comparison between two promoted operands of different types: if the types are equal, no change. If both are signed or both unsigned, convert to the wider. If the unsigned type is at least as wide as the signed, convert to the unsigned (this is the dangerous case: `i32` with `u32` is `u32`; `i32` or `i64` with `u64`/`usize` is `u64`/`usize`). Otherwise (signed strictly wider) convert to the signed. Write both operands cast with `as` to that common type, then the operator. A literal adapts to the other operand (R4.19's literal rule) and needs no cast.

**Step 3: pick the operator form by the common type.**

| C++ operation on the common type | Rust |
|---|---|
| `+ - *` on `u32`, `u64`, `usize` | `wrapping_add`, `wrapping_sub`, `wrapping_mul` |
| unary `-x` on unsigned | `x.wrapping_neg()` |
| `++x`, `x++`, `--x`, `x--` on unsigned | `x = x.wrapping_add(1)`, `x = x.wrapping_sub(1)` (for the postfix value used, keep the old value in a temporary) |
| `+= -= *=` on unsigned `x` of type `T` | `x = x.wrapping_add(y as T)`, `wrapping_sub`, `wrapping_mul` (the result modulo 2^bits of `T` equals C++'s compute-in-common-type-then-convert) |
| `+ - *`, unary `-`, `++`, `--` on signed `i32`, `i64`, `isize` | plain `+ - *`, `-x`, `x += 1` (signed overflow is undefined upstream: Rust panics in debug, which is the desired detection) |
| `/` and `%` | plain `/`, `%` (division by zero and `MIN / -1` are undefined upstream: Rust panics) |
| `<<` on a promoted type | `x << n` (n is any integer type; shifting bits out is fine in Rust; shift amount at or above the bit width is undefined upstream and panics in debug) |
| `>>` on an unsigned type | `x >> n` |
| `>>` on a signed type | `x >> n` (arithmetic shift in both) |
| `&`, `\|`, `^` | `&`, `\|`, `^` |
| `~x` | `!x` |
| `== != < > <= >=` | same, after the common-type cast |
| `&&`, `\|\|`, `!` | same on booleans |

**Narrow types** (`u8`, `u16`, `i8`, `i16`): compute in `i32` (Step 1), then convert the result back with `as` on assignment:

- `val <<= i;` where `val: u8` (`bitfield.cc:105`) is `val = ((val as i32) << i) as u8;`
- `val >>= i;` (`bitfield.cc:107`) is `val = ((val as i32) >> i) as u8;`
- `byte ^= 0x80 >> (nth & 7U);` (`bitfield.cc:349`) is `byte = ((byte as i32) ^ (0x80i32 >> (nth & 7))) as u8;`
- `array[n - 1] = Val << shift;` with `uint8_t constexpr Val = 0xFF;` and `uint32_t shift` (`bitfield.cc:48`) is `array[n.wrapping_sub(1)] = ((Val as i32) << shift) as u8;` (here `array` is a `*mut u8`, so the store is `*array.add(n.wrapping_sub(1)) = …` inside `unsafe`).

**Step 4: conversions** (`static_cast<T>(x)`, C-style casts, implicit conversions in assignment, argument passing, initialisation, `return`, and the usual conversion in a condition):

- Integer to integer, `bool`/`char` to integer, enum to integer, integer to enum (underlying value): always `x as T`. Rust's `as` truncates and sign-extends exactly as C++ does for the targets used.
- Integer to `float`/`double`: `x as f32` / `x as f64`.
- `float`/`double` to integer: `x as T` (Rust saturates and maps NaN to 0; C++ is undefined when out of range, so this is a defined subset).
- Between `float` and `double`: `as`.
- **Write the cast at every place where the two types differ, including implicit widening** (`size_t const n = getBytesNeededSafe(bit_count);` needs none because the types match; `uint32_t const shift = ((~bit_count) + 1) & 7U;` at `bitfield.cc:47` is `let shift: u32 = (((!bit_count).wrapping_add(1)) & 7) as u32;`).
- `bool` from integer in a condition: `x != 0`. Integer from `bool`: `b as usize`.
- Arguments: cast to the parameter type when the argument expression's type differs.
- Index expressions `v[i]`: `v[i as usize]` unless `i` is already `usize`.
- `std::size(c)` and similar `size_t` results keep `usize`.
- `std::numeric_limits<T>::max()`/`min()`/`lowest()` are `T::MAX`/`T::MIN`/`f64::MIN`; `::max()` of `tr_priority_t` is `tr_priority_t::MAX`.
- `sizeof` results are `usize`.

**Literals:** a literal takes the type of the other operand or the declared type (Rust infers). Write a suffix only when there is nothing to infer from: `U`/`u` → `u32`, `UL`/`ULL` → `u64`, `L`/`LL` → `i64`, none → `i32`, `f` → `f32`, none with a dot → `f64`. `7U` against a `size_t` operand is plain `7`.

**Examples, line by line** (`bitfield.cc`):

| C++ | Rust |
|---|---|
| `size_t const last_byte = (end - 1) >> 3U;` (line 85) | `let last_byte: usize = (end.wrapping_sub(1)) >> 3;` |
| `i = (begin - end) & 7U;` (line 106; `begin`, `end`, `i` are `size_t`) | `i = (begin.wrapping_sub(end)) & 7;` |
| `return (bit_count >> 3) + ((bit_count & 7) != 0 ? 1 : 0);` (line 24) | `return (bit_count >> 3).wrapping_add(if (bit_count & 7) != 0 { 1 } else { 0 });` |
| `return ((bit_count + 7) >> 3);` (line 31) | `return (bit_count.wrapping_add(7)) >> 3;` |
| `ret += doPopcount(*flags);` with `ret: size_t`, `doPopcount: uint32_t` (line 63) | `ret = ret.wrapping_add(doPopcount(*flags) as usize);` |
| `static_cast<float>(count()) / size()` (`bitfield.h:112`) | `(self.count() as f32) / (self.size() as f32)` |

Wrapping on index arithmetic (`n - 1`) is deliberate: it keeps C++ semantics; an out-of-bounds index afterwards panics.

### R4.19 Mutexes, atomics, threads, chrono

| C++ | Rust |
|---|---|
| `std::mutex m;` | `shim::Mutex` (field); `auto lock = std::unique_lock(m);` / `std::lock_guard{ m }` / `std::scoped_lock{ m }` is `let lock = m.lock();` (a guard; released at the end of the block; poison ignored) |
| `std::recursive_mutex m;` (`session.h:1403`, `log.cc:65`) | `shim::RecursiveMutex`; `std::unique_lock(session_mutex_)` (`session.h:618`) is `self.session_mutex_.lock()`, returning `shim::RecursiveGuard` |
| `std::unique_lock<std::recursive_mutex>` as a return type (`transmission.h:163`, `session.cc:464`) | `shim::RecursiveGuard` |
| `std::shared_mutex` + `std::shared_lock` / `std::scoped_lock` on it (`ip-cache.h:130,164`) | `shim::SharedMutex`; `std::shared_lock{ m }` is `m.lock_shared()`; `std::scoped_lock{ m }` (exclusive) is `m.lock()`; `std::scoped_lock{ m1, m2 }` is `shim::lock_all(&m1, &m2)` |
| `std::condition_variable cv; cv.wait(lock, pred)`, `wait_for`, `notify_one`, `notify_all` | `shim::Condvar` with `cv.wait(&mut lock, pred)`, `cv.wait_for(&mut lock, dur, pred)`, `cv.notify_one()`, `cv.notify_all()` |
| `std::atomic<T>` (`peer-msgs.h:177`, `verify.h:102`) | `AtomicBool`/`AtomicUsize`/`AtomicU64`… with `Ordering::SeqCst` on every operation. `x.load()` is `x.load(SeqCst)`, `x.store(v)`, `x.fetch_add`, `++x` is `x.fetch_add(1, SeqCst)` |
| `std::thread` | `std::thread` (`std::thread::spawn` with the closure; `join()` is `join().unwrap()`) |
| `std::thread::id`, `std::this_thread::get_id()` | `std::thread::ThreadId`, `std::thread::current().id()` |
| `std::this_thread::sleep_for(d)` | `std::thread::sleep(Duration::from_millis(d.count() as u64))` via `shim::sleep_for(d)` |
| `std::promise<void>` / `std::future<void>` (`session.h:1245`) | `shim::Promise<()>` / `shim::Future<()>` (mpsc based) |
| `std::once_flag`, `std::call_once` | R4.17 |
| A lambda or object that crosses to another thread and captures raw pointers | wrap the captures in `shim::AssertSend(…)`; SAFETY: "same as upstream: the pointee outlives the thread / is guarded by <mutex>" |

**chrono.** `std::chrono::duration` types are the shim's `seconds`, `milliseconds`, `microseconds`, `nanoseconds`, `minutes`, `hours` (`#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)] pub struct milliseconds(pub i64)`). `d.count()` is `d.count()`. Literals: `100ms` is `milliseconds(100)`, `1s` is `seconds(1)`, `10ms` in `std::this_thread::sleep_for(10ms)` (`test-fixtures.h:89`) is `milliseconds(10)`. `std::chrono::seconds{ 45 }` (`announcer-common.h:180`) is `seconds(45)`. `duration_cast<To>(d)` is `shim::duration_cast::<To>(d)`. Implicit lossless widening conversions (`seconds` to `milliseconds` argument) are spelled `milliseconds::from(d)`. `std::chrono::system_clock::now()`, `steady_clock::now()` are `shim::system_clock::now()`, `shim::steady_clock::now()` returning `shim::time_point<Clock>` with `time_since_epoch()`, `+`/`-` by durations, comparison. `time_t` is `i64`; `time(nullptr)` is `shim::time_now()`. `std::chrono::duration<double>` and other non-integer periods are `// [gap: chrono duration<double>]`.

### R4.20 `constexpr`, `static_assert`, `TR_CONSTEXPR*`

- `constexpr` on a **variable**: `const` (module level or associated) when the initialiser is a const expression that Rust can evaluate; otherwise `static … Global<T>` (R4.17); local `constexpr` variables are `const` items inside the function, or `let` when the initialiser calls a non-const function.
- `constexpr` on a **function**, member or lambda: plain `fn`/closure, except a function called from a `static_assert` or from a `const` initialiser: that is written `const fn` when Rust accepts it (rule-mandated, no deviation). Otherwise do not write `const fn`; a later `compile` deviation converts a function only when a const context requires it (log it).
- `TR_CONSTEXPR20`, `TR_CONSTEXPR23` (`tr-macros.h:12-24`): dropped. The macro definitions are tagged `[no-equivalent: C++ language-version macro]`. A use as a specifier (`[[nodiscard]] TR_CONSTEXPR20 bool test(size_t bit) const`, `bitfield.h:76`) is simply ignored.
- `static_assert(cond, msg)` / `static_assert(cond)` (`handshake.h:122`, `tr-popcount.h:30`): `const _: () = assert!(cond, msg);` if `cond` is evaluable in Rust const context (arithmetic on constants, `size_of`, calls to a `const fn` as above). Only if `const fn` is impossible (inside templates, non-const callees, type traits), tag `[no-equivalent: static_assert]`.
- `consteval`, `constinit`: treated as `constexpr`.
- Functions used in a `static_assert` must be `const fn` (`quarks_are_sorted`, `quark.h`).

### R4.21 Operators

C++ operator members and free operators are translated as **inherent methods named by this table** (§2.2 ordinals apply), with the receiver per R4.3. Then, only where Rust code needs the trait (a key in `BTreeMap`/`BTreeSet`, `==` in an `assert`, `{}` formatting, `Index`, …), add a glue trait impl that delegates to the method, directly after it. Glue impls are not deviations and carry no `//|` lines.

| C++ operator | Method |
|---|---|
| `==` `!=` `<` `>` `<=` `>=` | `operator_eq` `operator_ne` `operator_lt` `operator_gt` `operator_le` `operator_ge` |
| `()` | `operator_call` |
| `[]` | `operator_index` |
| `=` (non-copy, non-move; copy/move assignments are R4.9) | `operator_assign` |
| `+ - * / %` | `operator_add` `operator_sub` `operator_mul` `operator_div` `operator_rem` |
| `+= -= *= /= %=` | `operator_add_assign` … |
| `\| & ^ ~` | `operator_bitor` `operator_bitand` `operator_bitxor` `operator_bitnot` |
| `\|= &= ^=` | `operator_bitor_assign` `operator_bitand_assign` `operator_bitxor_assign` (`bitfield.h:115`) |
| `<< >>` (non-stream) | `operator_shl` `operator_shr` |
| unary `*`, `->` | `operator_deref`, `operator_arrow` |
| `bool` conversion (`explicit operator bool`, `error.h:40`) | `operator_bool` |
| conversion to another type (`operator std::string_view`, `interned-string.h:161`) | `operator_<type>`: drop `std::`, `basic_` and template args (`operator std::basic_string_view<Char>()` is `operator_string_view`; the Phase 1 name `operator_basic_string_view` in `tr_strbuf.rs` is a violation); `operator auto` is `operator_auto` |
| `ostream << x` (`operator<<(std::ostream&, tr_error const&)`, `test-fixtures.h:34`) | glue only: `impl fmt::Display for tr_error` holding the translated body (writes with `write!`); the `//|` lines attach to that `impl` |

Glue trait choices: `operator_eq` gives `impl PartialEq`; add `Eq` when the type has no float field; `operator_lt` (and `operator_eq`) give `impl PartialOrd` (`partial_cmp` from `operator_lt`, then `operator_lt` reversed, else `Equal`) and `Ord` for types used as map keys; hashed keys derive `Hash` over the same fields the operators compare. When an operator has several overloads (`tr_interned_string::operator==` for `tr_interned_string`, `std::string_view` and `char const*`, `interned-string.h:134,143,151`), each overload gets its own `impl PartialEq<Other>`.

A call `a == b` on class types is `a.operator_eq(&b)` (or `a == b` when glue exists and the types match; both forms are acceptable and equivalent). Operator use in expressions on translated classes is otherwise written as the method call.

### R4.22 Macros

Local and header macros are translated one-for-one to `macro_rules!` with the **same name**, defined at the line where the `#define` (last continuation line) appears. `#[macro_export]` is added for macros defined in headers (so other modules can use them, as `crate::NAME!`, or as `NAME!` through `use crate::*;`, §1.3). Type aliases carry no trait bounds (`type_alias_bounds`). `__FILE__` is `file!()`, `__LINE__` is `line!()`, `#x` is `stringify!($x)`, `__VA_ARGS__` is `$($args:tt)*`.

| C++ | Rust | Example |
|---|---|---|
| `TR_ASSERT(x)` | `TR_ASSERT!(x)` | `tr-assert.h:16`. Active under `cfg(debug_assertions)` (below) |
| `TR_ASSERT_MSG(x, message)` | `TR_ASSERT_MSG!(x, message)` | `tr-assert.h:17`; `bandwidth.cc:250` |
| `assert(x)` (`<cassert>`) | `debug_assert!(x)` (also in tests, §9; never `assert!`) | |
| `std::cerr << a << b;` | `beprint!("{}{}", a, b)` (byte strings through `shim::B`, §5.1) | |
| `std::popcount(x)` | `shim::CInt::count_ones(x) as i32` | |
| `tr_assert_report(file, line, msg)` | translated function: prints `assertion failed: <msg> (<file>:<line>)` and calls `std::process::abort()` | `tr-assert.cc:12` |
| `tr_logAddLevel`, `tr_logAddCritical`…`tr_logAddTrace` | `tr_logAddLevel!`, … same names, expanding to `if tr_logLevelIsActive(level) { tr_logAddMessage(concat!(file!(), "\0").as_ptr() as *const c_char, line!() as i64, level, <msg>, <default module_name>) }` (the default argument is spelled out, R4.12) | `log.h:96-109` |
| `tr_logAddCriticalTor(tor, msg)` … | same names | `torrent.h:1448-1453` |
| `_(a)` (NLS, `utils.h:30-34`) | `__!(a)` (a macro cannot be named `_`): identity returning `a` (the non-NLS branch `#define _(a) (a)`); `tr_ngettext(singular, plural, count)` is `tr_ngettext!(singular, plural, count)` choosing `singular` iff `count == 1` | `blocklist.cc:85` |
| `TR_IF_WIN32(Then, Else)` (`tr-macros.h:29`) | `TR_IF_WIN32!(then, else)` expanding to `else` (Linux) | |
| `TR_BAD_SYS_FILE`, `TR_BAD_SOCKET`, `TR_ERROR_EINVAL`… (object-like macros) | `pub const NAME: T = value;` for the active branch | `file.h:32`, `net.h:58`, `error-types.h:24` |
| `tr_return_val_if_fail(expr, val)`-style `do { … } while (0)` macros | `macro_rules!` with the loop-free block expanding to the same `if`/`return` | `torrent.cc:54-76` |
| `sockerrno`, `set_sockerrno(save)` (`net.h:60-61`) | `macro_rules! sockerrno { () => { shim::errno() } }`, `set_sockerrno!(save)` setting `errno` |
| function-like macro of a system or library header (`evtimer_add`, `S_ISDIR`, `QCMD`, `btodb`) | the underlying call when the library provides a function (`evtimer_add(…)` is `event_add(…)`); otherwise the `shim::sys` function of the same name (`S_ISDIR(mode)` is `shim::sys::S_ISDIR(mode)`), D-039 | |
| include-guard and `#define NAME` flags without a value | no Rust; the line is tagged per §1.1 |
| object-like macro that names a function (`#define tr_main main`) | `pub use main as tr_main;`-style alias, or a `macro_rules!` expanding to the name |

**`NDEBUG` / assertion configuration.** `#if !defined(NDEBUG) || defined(TR_FORCE_ASSERTIONS)` (`tr-assert.h:8`), `#ifdef TR_ENABLE_ASSERTS` (`bitfield.cc:341`) and `#ifdef NDEBUG` (`log.cc:111`) are build-mode conditions, not platform conditions. **Both branches are translated**, the active-with-assertions branch under `#[cfg(debug_assertions)]` and the other under `#[cfg(not(debug_assertions))]`. Statements guarded by `#ifdef TR_ENABLE_ASSERTS` are `#[cfg(debug_assertions)] { … }` (or `#[cfg(debug_assertions)]` on a `let`). Inside a function, when there is no `#else`, each statement under the `#ifdef` gets its own `#[cfg(debug_assertions)]`. `TR_ASSERT!` expands to nothing without `debug_assertions`. The `#else`/`#endif` lines carry no Rust. Tests always run with `debug_assertions`.

### R4.23 Enums (D-029: enums are newtypes)

Every named C++ enum, scoped or not, is a transparent newtype. Type-keyed dispatch (`serializer::Converters::add<T>`) must see distinct types, and `static_cast<E>(n)` of an out-of-range value is legal C++, so no `u8` alias and no `transmute`.

```rust
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct E(pub U);
```

`U` is the underlying type, `i32` if none. Nested: `Outer__E`.

- **Scoped enumerators** are associated consts: `impl E { pub const A: E = E(0); pub const B: E = E(E::A.0 + 1); }`, used as `E::A`. Example (`enum class Type : uint8_t { Benc, Json }`, `variant.h:555`, nested in `tr_variant_serde`):

```rust
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_variant_serde__Type(pub u8);
impl tr_variant_serde__Type {
    pub const Benc: tr_variant_serde__Type = tr_variant_serde__Type(0);
    pub const Json: tr_variant_serde__Type = tr_variant_serde__Type(tr_variant_serde__Type::Benc.0 + 1);
}
```

- **Unscoped enumerators** are module-level consts of type `E`, an enumerator without an explicit value being the previous value plus one, written as an addition so it stays checkable against the C++. Example (`enum tr_log_level : uint8_t { TR_LOG_OFF, TR_LOG_CRITICAL, … }`, `log.h:17`):

```rust
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_log_level(pub u8);
pub const TR_LOG_OFF: tr_log_level = tr_log_level(0);
pub const TR_LOG_CRITICAL: tr_log_level = tr_log_level(TR_LOG_OFF.0 + 1);
```

- `static_cast<int>(e)` and implicit integer use (array index, `|`) is `e.0 as T`; `static_cast<E>(n)` is `E(n as U)`; bit operations are on `.0`. Comparison `e == E::A` is `e == E::A`.
- A `match` over an enum (`switch`, R4.10) gets a glue `_ => {}` arm when the C++ `switch` has no `default:`.
- **Anonymous enums** (`enum : uint8_t { … }` `announcer.h:96`, `peer-mgr.h:42`; `enum { … }` in `quark.h:33`) stay module-level `pub const`s of the underlying type, with no newtype. An anonymous enum without a fixed underlying type whose enumerators upstream uses as values of one integer alias gets that alias as the constants' type (`quark.h:33`: `pub const TR_KEY_NONE: tr_quark = 0;`, since `using tr_quark = size_t;` at `quark.h:18`); otherwise `i32`.
- **Placement:** the newtype `struct` goes after the `//| };` of the enum. Each enumerator's `const` goes after its `//|` line (enumerator lines need no tag).
- `enum` forward declarations are `[no-equivalent: forward declaration]`.

### R4.24 Error handling and exceptions

- **`tr_error`** (`error.h`) is a translated class like any other. A parameter `tr_error* error = nullptr` is `Option<&mut tr_error>` (R4.13): `if (error != nullptr) error->set(…)` is `if let Some(error) = error.as_deref_mut() { error.set(…); }`; passing the parameter on to another function that takes `tr_error*` is `error.as_deref_mut()`. `tr_error*` locals created as `auto error = tr_error{}` are `let mut error = tr_error::new();` and `&error` arguments are `Some(&mut error)`.
- **Functions return `bool`/`std::optional`/sentinel values exactly as upstream.** There is no `Result` translation. Do not introduce `Result` (Phase 6).
- **C++ exceptions.** Upstream never throws. It has two `catch` sites (`utils.cc:96` `std::runtime_error`, `utils.cc:117` `std::exception`) around standard-library calls (`std::locale` construction). Translate the guarded call to the Rust call that reports failure by `Result`/`Option` and keep the `catch` body as the failure branch. Other library calls that throw in C++ (`std::vector::at`, `std::stoi`, allocation) panic in Rust. Do not catch panics.
- `errno` is `shim::errno()` / `shim::set_errno(v)`. `strerror(n)` is `libc::strerror(n)`.
- A function-local or global object whose C++ destructor has an observable effect at exit (e.g. `curl_global_cleanup` via a static `unique_ptr`) and that becomes a `Global` that never drops is a `platform` deviation (§7, §8).
- **Out-of-bounds** access and `.at()` panic. That is the only deliberate behaviour difference besides signed-overflow panics.

### R4.25 Variadics, `printf`-family, `va_list`

`std::snprintf`, `vsnprintf`, `fprintf`, `printf`, `sscanf`: use `libc::` through the `libc` crate with `CString` arguments, or the closest `format!` mapping when the format string is a literal with simple `%s %d %zu` conversions (§5.1 note). Tag `// [gap: printf-family]` if neither is straightforward. `va_list` is not used in libtransmission.

### R4.26 `#include`

For each `#include` line:

| Include | Rust (placed immediately after that `//|` line) |
|---|---|
| `"libtransmission/<x>.h"` (a project header) | `use crate::<x_with_underscores>::*;` |
| `<libtransmission/<x>.h>` in tests | the same, with `crate::` |
| `"test-fixtures.h"` and other test headers | `use super::test_fixtures::*;` (the module in `src/tests/`) |
| a C++ standard-library header | no Rust; tag `[no-equivalent: #include of C++ standard library]` |
| a replaced C++ library header | no Rust; tag per §1.1; the replacement is a `shim` import (§5) written as `use crate::shim::…;` after the line |
| a kept C library header (`<event2/event.h>`, `<curl/curl.h>`, `<openssl/evp.h>`, `<libutp/utp.h>`…) | `use tr_<lib>_sys::*;` (§6.1), once per distinct crate per file (a repeat gets no Rust and the tag `[no-equivalent: already imported]`) |
| a C library header (`<cerrno>`, `<cstring>`, `<cstdlib>`, `<cstdio>`, `<ctime>`, `<cctype>`) or a POSIX/libc header (`<unistd.h>`, `<sys/stat.h>`, `<fcntl.h>`, `<sys/socket.h>`, `<errno.h>`, `<stdlib.h>`…) | `use libc;` once per file (errno through `shim::errno()`); every use of a libc function, type or macro is then written `libc::name` (`mkstemp(…)` is `libc::mkstemp(…)`; `O_RDWR` is `libc::O_RDWR`; `struct stat` is `libc::stat`) |
| any other C standard header with no name used through `libc` (`<stddef.h>`, `<stdint.h>`, `<time.h>`, `<stdbool.h>`, `<cmath>`, …) | `[no-equivalent: #include of C/C++ standard library]`; the first header whose names are used through `libc` is followed by `use libc;` instead, once per file, and later ones carry the tag (D-047e) |
| `<cfloat>`, `<climits>`, `<arpa/inet.h>`, `<netinet/in.h>` | `use libc;` |
| `<windows.h>`, `<io.h>` and other Windows/Apple headers | inactive-platform line (R4.27) |

Wildcard imports are fine. A name that two imported modules both define is resolved with the more specific module path at use.

- A `use` needed by no `#include` goes after the first `#include` line of the section, or after the section's first line if there is none; it is rule-mandated. Names reached through `use crate::*;` (§1.3) need none. `c_char`, `c_void` and the other `std::ffi` types are not among them (§1.3, D-044), and `shim` items are imported as §1.3 says.
- When a header declares a function whose definition is in another module (`crypto-utils.h` declares `tr_rand_buffer_crypto`, defined in `crypto-utils-openssl.cc`), the declaring module re-exports it at the declaration line: `pub use crate::crypto_utils_openssl::tr_rand_buffer_crypto;` (rule-mandated).
- Declarations defined in a later-wave module (D-037): the declaring module re-exports each at the declaration line (`pub use crate::<defining_module>::<name>;`). A declaration whose only definition is in an out-of-scope file is tagged `[no-equivalent: declaration; definition out of scope (<file>)]`; one never defined upstream is tagged `[no-equivalent: declaration never defined upstream]`.
- When a module and a struct share a name (`tr_strbuf`), callers add `use crate::tr_strbuf::tr_strbuf;` after the glob (rule-mandated).

### R4.27 `#ifdef` and platform branches

The target is Linux (glibc) on x86_64/arm64, built with OpenSSL and the vendored C libraries (D-002, D-010).

1. Evaluate each conditional against the table below. Translate **only the active branch**. Keep every line of the inactive branch (and the preprocessor lines themselves) as `//|` lines.
2. The `#if`, `#ifdef`, `#else`, `#elif`, `#endif` lines are `//|` lines tagged `[no-equivalent: preprocessor directive]`.
3. The directive line that opens an inactive branch carries only the optional block tag of §1.1 (or only the per-line tag of point 2): `// [no-equivalent-block: out-of-scope platform]` for `_WIN32`, `__APPLE__`, `__ANDROID__`, BSDs, `__sun`, `__NetBSD__`, or `// [no-equivalent-block: inactive configuration (<macro>)]` for feature macros. The block tag covers the lines up to the next directive line of the same nesting level; those lines need no tags.
4. Exceptions: build-mode macros (`NDEBUG`, `TR_ENABLE_ASSERTS`, `TR_FORCE_ASSERTIONS`) are R4.22 (both branches translated under `cfg`); `__cplusplus` version tests choose the C++20 branch (`TR_CONSTEXPR20` is dropped anyway, R4.20).

Feature macro values: the table is replaced by `docs/config-macros.md` (reference build, D-010). Notable: `USE_COPY_FILE_RANGE`, `USE_SENDFILE64`, `HAVE_HTONLL`, `HAVE_NTOHLL` undefined; tooling macros `__clang__`, `__clang_analyzer__`, `ENABLE_GETTEXT`, `WORKAROUND_CLANG_TIDY_*` undefined; `__has_include` is true for headers that exist. `NDEBUG` is defined in the reference build, so `TR_ASSERT` is inactive in the oracle while Rust tests run with `debug_assertions`: a Rust test failing only on a `TR_ASSERT` is reported, classified `assertion-only`, and investigated (it may be an upstream bug the oracle hides). 

`#if defined(A) && !defined(B)` and the like are evaluated on `docs/config-macros.md`. A macro that is not in it: tag `// [gap: unknown configuration macro <name>]` and treat as undefined.

When an active branch needs a Linux call that is only declared in a header the build uses (`file-posix.cc:35-38`), call it through `libc::`.

### R4.28 Forward declarations, `extern`, `typedef`, namespaces-level misc

- Forward declarations, `extern "C"` blocks in upstream headers that only declare C functions already provided by a `*-sys` crate: `[no-equivalent: forward declaration]`.
- `typedef struct { … } name_t;` is a struct named `name_t` (R4.2).
- `friend` functions/classes: tagged; visibility per §2.3.
- `extern "C"` function **definitions** in upstream that C calls back into: `#[no_mangle] pub extern "C" fn name(…)` (none expected in 4.1.4 outside tests).
- File-scope assembly, `#pragma`: `[no-equivalent: #pragma]` (and `#pragma once` is the include-guard tag).

---

## 5. Replaced C++ libraries

PLAN §2: only C++-only libraries are replaced. Every use of a replacement is recorded in `DEVIATIONS.md` with category `replaced-library` (§8). One entry per use site, not per file. Add `// [deviation: <id>]` on its own line above the Rust.

### 5.1 fmt to Rust formatting

`fmt::format`, `fmt::print`, `fmt::format_to`, `fmt::format_to_n`, `fmt::memory_buffer`, and the `fmt::formatter` specialisations (81 includes). Strings are bytes (R4.15). Byte-string arguments are wrapped in `shim::B(&x)`. `B`'s `Display` is lossless (D-031): valid UTF-8 is written verbatim, and every byte of an invalid sequence (and of a genuine U+10FF00..U+10FFFF character) is escaped as the private-use character U+10FF00+byte. `shim::bformat!(…) -> Vec<u8>`, `shim::bwrite!(vec, …)`, `shim::bprint!` and `shim::beprint!` format with Rust `format_args!` and then decode those escapes back to the original bytes, so output is byte-exact. Plain `format!` / `write!` remain only where the result is known to be text passed to a Rust `&str` API.

**Call mappings:**

| C++ | Rust |
|---|---|
| `fmt::format("…{}…", a, b)` returning `std::string` | `bformat!("…{}…", a, b)` (a `Vec<u8>`) |
| `fmt::format(fmt::runtime(s), fmt::arg("n", v), …)` (`announcer-udp.cc:421`, `blocklist.cc:85`; runtime string, named arguments) | `shim::fmt_runtime(&s, &[("n", &v as &dyn Display), …])` |
| `fmt::print(stderr, "…", …)` (`test-fixtures.h:242`) | `beprint!("…", …)` (stderr) / `bprint!(…)` (stdout, when the first argument is omitted or `stdout`); both write through C stdio `stdout`/`stderr` with `libc::fwrite` (D-045), so ordering with `printf` is as upstream |
| `fmt::format_to(std::back_inserter(buf), "…", …)` (`variant.cc`, `net.h:186`) | `bwrite!(buf, "…", …)` where `buf` is a `Vec<u8>` |
| `*fmt::format_to_n(buf, n, "…", …).out = '\0'` (`announcer.cc:1641,1648,1676`) | `shim::format_to_n(buf, n, format_args!("…", …))` returning `shim::FormatToNResult { out, size }` (`size` is the untruncated length), plus the explicit NUL write line translated as written (`unsafe { *out = 0 }`); `auto const [out, len] = fmt::format_to_n(…)` is `let FormatToNResult { out, size: len } = …` |
| `fmt::formatter<T>` specialisation (`interned-string.h:171`, `tr-strbuf.h:315`) | `impl fmt::Display for T` |
| `fmt::to_string(x)` | `bformat!("{}", x)` |
| string literal `"…"sv` as the format string | the same literal without `sv` |
| `fmt::runtime(_("…"))` / `fmt::runtime(tr_ngettext(…))` | the runtime form above |

**Format spec mapping.** `{}` is positional; `{name}` is named (only with `fmt::runtime`). Replace the spec, keep the argument:

| fmt spec | Rust | Notes |
|---|---|---|
| `{}` | `{}` | integers, strings (`B`), bools equal; floats differ (see below) |
| `{:s}` (353 uses) | `{}` | string types |
| `{:d}` (148) | `{}` | integers; enums must be cast first (R4.23) |
| `{:02d}` | `{:02}` | |
| `{:3d}`, `{:>6d}` | `{:3}`, `{:>6}` | integers right-align by default in both |
| `{:>8s}`, `{:>9s}`, `{:>5s}` | `{:>8}`, … | |
| `{:<5s}`, `{:<40s}`, `{:<s}` | `{:<5}`, `{:<40}`, `{}` | |
| `{:9s}` | `{:<9}` | **strings** left-align by default in fmt and in Rust, so equal |
| `{:c}` | `{}` with `(x as u8 as char)` | |
| `{:02X}`, `{key:08X}` | `{:02X}`, `{:08X}` | |
| `{:#x}`, `{:#08x}` | `{:#x}`, `{:#010x}` | fmt's width includes the `0x` prefix, Rust's `#0N` width includes it too: write the same width; check the first test that prints it |
| `{mode:#o}`, `{:#03o}` | `shim::fmt_alt_octal(mode, width)` | **known difference:** fmt `#o` prefixes `0`, Rust `#o` prefixes `0o` |
| `{:f}` | `{:.6}` | fmt `f` is six decimals |
| `{:.2f}`, `{:.0f}`, `{:.4f}`, `{:8.1f}` | `{:.2}`, `{:.0}`, `{:.4}`, `{:8.1}` | rounding is half-to-even on the exact binary value in both |
| `{}` on `float`/`double` | `shim::fmt_float(x)` | **known difference:** fmt `{}` prints the shortest round-trip form with exponent form for large/small values (`1e+21`), Rust `{}` prints the shortest digits without exponent |
| `{piece_count:L}`, `{file_count:L}`, `{:.2Lf}`, `{:.1Lf}`, `{:.0Lf}` | `shim::fmt_locale_int(x)` / `shim::fmt_locale_float(x, prec)` | locale grouping follows `tr_locale_set_global` (`utils.h:37`); the shim reads the process locale set by that function; **known difference** if the locale is not `C` |
| `{:%a %b %d %T %Y}`, `{:%a %b %d %T %Y%n}` (chrono formats, `variant`-unrelated: `log.cc`, `utils`) | `shim::fmt_strftime("%a %b %d %T %Y", t)` using libc `strftime` in the C locale (`shim::fmt_strftime_gmt` for UTC) |
| other chrono specs (`{:%S}` on a millisecond `time_point` prints `SS.mmm`) | `shim::fmt_chrono` helpers, added by the shim role when first needed; until then a hand-written equivalent is a `replaced-library` deviation with a unit test |
| `{:<12s}` with `std::string_view` etc. | `{:<12}` |

Known differences, to log once per file in the deviation entry reason: float `{}` form, `#o`, locale `L`, `{:s}` applied to non-strings (rejected by fmt at compile time; if you see it, it is a typo upstream: `// [gap: fmt spec]`).

Positional arguments with explicit indices (`{0}`) are the same in Rust. Braces are doubled `{{` `}}` in both.

### 5.2 small to Rust containers

| C++ | Rust |
|---|---|
| `small::vector<T, N, …>` (`peer-mgr.cc:2319`, `variant-benc.cc:285`) | `Vec<T>` (inline capacity `N` is not reproduced) |
| `small::max_size_vector<T, N>` (`handshake.h:263`, `cache.h:31`, `session.h:466`) | `Vec<T>` (the maximum is not enforced; add `debug_assert!(len <= N)` only where upstream asserts it) |
| `small::map<K, V, N>`, `small::max_size_map<K, V, N>` (`peer-mgr.cc:371`, `rpcimpl.cc:2058`) | `BTreeMap<K, V>` (sorted, as upstream) |
| `small::set<T, N, Cmp>`, `small::max_size_set` (`file-piece-map.cc:41`, `peer-mgr-wishlist.cc:92`) | `BTreeSet<T>` (`std::greater<>` wraps in `Reverse`, R4.15) |
| `small::unordered_map<K, V, N>`, `small::unordered_set`, `small::max_size_unordered_set` (`torrent-files.cc:162`, `serializer.cc:355`) | `shim::small::UnorderedMap<K, V>` / `UnorderedSet<T>`, an **insertion-ordered** linear map/set (small's documented behaviour, `serializer.cc:367`) |
| `small::default_inline_storage_v<T>` | not needed |

Each use is a `replaced-library` deviation.

### 5.3 rapidjson to `shim::rapidjson`

Used only in `variant-json.cc`. The SAX parser handler class `json_to_variant_handler` (`variant-json.cc:45`) is translated like any class and keeps its method names (`String`, `Key`, `EndObject`, …).

- **Reader.** `rapidjson::GenericReader<…>::Parse<rapidjson::kParseStopWhenDoneFlag>(stream, handler)` (`variant-json.cc:229-232`) is `shim::rapidjson::Reader::parse(stream, &mut handler, ParseFlags::StopWhenDone)`. The shim API is authoritative: `shim::rapidjson` provides `Reader`, `Handler`, `Writer`, `PrettyWriter`; `Handler::String` and `Handler::Key` take `(&[u8], bool)`. The shim calls the handler's `Null/Bool/Int/Uint/Int64/Uint64/Double/String/Key/StartObject/EndObject/StartArray/EndArray` in order. `reader.GetParseErrorCode()` and `GetParseError_En(code)` map to the shim's `ParseErrorCode` with rapidjson's message strings. `kParseErrorDocumentEmpty`, `kParseErrorTermination` keep their names. Input is the byte range of the stream (`MemoryStream`, `AutoUTFInputStream`: UTF-8 assumed after BOM/UTF-16 detection by the shim).
- **Writers.** `rapidjson::Writer`, `rapidjson::PrettyWriter<FmtOutputStream>` (`variant-json.cc:383,390`) use `shim::rapidjson::Writer` / `PrettyWriter` (hand-written to match rapidjson: 4-space indent, `\uXXXX` escapes for control characters, `/` not escaped, shortest round-trip doubles, integers verbatim). Output must match byte-for-byte where tests demand it (`json-test.cc`).
- Each use is a `replaced-library` deviation; the Phase 4 differential fuzz targets this.

### 5.4 sigslot / observable

`observable.h` is an upstream header (`ObserverTag`, `SimpleObservable<Args…>`) that uses `small::map` and `std::function`. It is translated like any file (`SimpleObservable<Args>` generic over a tuple, R4.6; `ObserverTag` as a `Drop` guard, R4.7; the `small::map<Key, Observer, 4U>` member is a `BTreeMap`, §5.2). There is no separate sigslot replacement beyond that file: `sigslot` is not included anywhere in 4.1.4 libtransmission outside third-party. If a sigslot include is found, replace it by the hand-written `shim::sigslot` observer (same names `signal`, `connect`, `emit`).

### 5.5 fast_float, utfcpp, wide-integer

| Use | Rust |
|---|---|
| `fast_float::from_chars(begin, end, val)` (`utils.cc:921`) | `shim::from_chars_f64(&[u8]) -> FromCharsResult` |
| `utf8::unchecked::replace_invalid(first, last, out, replacement)` (`utils.cc:334`) | `shim::utf8_replace_invalid(&[u8], u32)` |
| `math::wide_integer::uintwide_t<…>`, `powm` (`peer-mse.cc:35,100`) | `shim::wide::UintWide` (Vec-backed); `powm(base, exp, modulus)` is `shim::wide::powm` |

Each use is a `replaced-library` deviation.

### 5.6 googletest

See §9.

---

## 6. FFI

### 6.1 Who declares `extern "C"`

Only the crates `tr-<lib>-sys` (D-008) contain `extern "C" { … }` blocks (foreign declarations). Names (assumed; §12 Q9): `tr-libevent-sys`, `tr-libutp-sys`, `tr-dht-sys`, `tr-libnatpmp-sys`, `tr-miniupnpc-sys`, `tr-libdeflate-sys`, `tr-libpsl-sys`, `tr-libb64-sys`, `tr-wildmat-sys`, `tr-crcany-sys`, `tr-openssl-sys`, `tr-curl-sys`. In Rust code the crate name has underscores (`tr_libevent_sys`).

Defining a Rust function with `extern "C"` ABI so C can call it (callbacks, §6.3) is **not** a declaration and is allowed in translated crates. The external `libc` crate (POSIX/glibc) is allowed in translated crates: using it declares nothing in our code.

### 6.2 How translated code calls C

- A kept C library's header include becomes `use tr_<lib>_sys::*;` (R4.26). C function and type names are unchanged in the `-sys` crate (bindgen keeps them), so `event_new(base, -1, EV_READ, cb, arg)` stays `event_new(…)`.
- Every call into C is inside `unsafe { }` with a SAFETY note (§7). The usual note: `// SAFETY: <pointer> is a live <type> owned by <owner>; <library> contract.`
- `struct event*`, `struct event_base*`, `curl` handles: raw pointers `*mut event`, `*mut event_base`, kept in fields as raw pointers and freed by the C++ deleters translated as `Drop` guards (R4.7: `event_unique_ptr`, `utils-ev.h:33`).
- Strings passed to C: `char const*` arguments are `*const c_char`. For a `std::string`/`std::string_view` that C++ passes via `.c_str()`/`std::data(sv)`, use `shim::c_str(&s).as_ptr()` (copies, appends NUL). Strings received from C (`char const*`) become `shim::cstr_to_sv(p)` (R4.15).
- C structs (`evbuffer*`, `sockaddr`, `sockaddr_storage`, `utp_*`, `curl_slist*`, OpenSSL `EVP_MD_CTX*`): raw pointers and `std::mem::zeroed()`-initialised values (`auto ss = sockaddr_storage{};` `net.cc:483` is `let mut ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };`).
- Errors from C (`errno`, return codes) are tested exactly as upstream.
- Which backend files are translated: OpenSSL only (`crypto-utils-openssl.cc`); calls into OpenSSL use `tr_openssl_sys`.
- Types, constants and function-like macros from system headers that the `libc` crate lacks (`fs_disk_quota`, `Q_XGETQUOTA`, `S_ISDIR`, …) are hand-written in `shim::sys` (`#[repr(C)]` copies of the header, consts with the header's value, `S_ISDIR(mode) -> bool`) and imported with `use crate::shim::sys::*;`. They declare no foreign function, so §6.1 holds (D-039).

### 6.3 libevent callback trampolines

libevent callbacks have the C signature `void (*)(evutil_socket_t, short, void*)`. Upstream registers a static member (`static void onTimer(evutil_socket_t, short, void* vself)` `timer-ev.cc:141`) and passes `this` as `void*`. The Rust form:

1. Translate the static member as an **associated function with C ABI**, in the usual own `impl` block (R4.3):

```rust
impl EvTimer {
    pub unsafe extern "C" fn onTimer(_: evutil_socket_t, _: c_short, vself: *mut c_void) {
        // SAFETY: vself is the `*mut EvTimer` that event_new() was given in the constructor.
        (*(vself as *mut EvTimer)).handleTimer();
    }
}
```

   (`static_cast<EvTimer*>(vself)` is `vself as *mut EvTimer`.) Parameter types are the bindgen types (`evutil_socket_t`, `c_short`).
2. Pass it where upstream takes `&EvTimer::onTimer`: `Some(EvTimer::onTimer)`, and `this` as `self as *mut Self as *mut c_void` (or the constructor's `this_ptr`, R4.8).
3. A lambda used as the callback (`constexpr auto ToggleLooping = [](evutil_socket_t, short, void* vself) {…}`, `session-thread.cc:238`) becomes a nested `unsafe extern "C" fn ToggleLooping(…) {…}` item defined at that point in the function.
4. Callbacks that C++ passes as `std::function` to libevent-wrapping helpers are not special: they are R4.16.

Similar trampolines for curl (`CURLOPT_WRITEFUNCTION`), libutp callbacks, and DHT callbacks follow the same pattern with their own signatures.

---

## 7. `unsafe` policy (PLAN §3 rule 6)

`unsafe` is allowed through Phase 5 wherever a safe form would change the design. These uses are the expected ones:

- calling a `tr-*-sys` or libc function;
- dereferencing, indexing or advancing a raw pointer (R4.13);
- accessing a `shim::Global` (R4.17), a `static mut`, or a union field;
- `std::mem::transmute` / `zeroed` (R4.23, §6.2);
- reaching a stored mediator/session pointer (R4.2.5);
- `unsafe impl Send/Sync` or `AssertSend` (R4.19);
- `unsafe extern "C" fn` trampolines (§6.3).

**Everything else is safe.** Do not use `unsafe` to dodge the borrow checker where a rule above gives a safe mapping. If the borrow checker rejects a faithful safe translation, use raw pointers per R4.13 and log a `compile` deviation.

**SAFETY note format.** Every `unsafe { … }` block, `unsafe fn`, `unsafe impl` and `unsafe extern "C" fn` is preceded by exactly one comment line:

```rust
// SAFETY: <one sentence: why the preconditions hold>
```

For a block that covers several statements, the note covers the whole block. Several adjacent `unsafe` expressions in one statement share one note. Notes must say why, not what ("pointer outlives the object as in upstream", "NUL-terminated string returned by tr_strerror", "bounds checked by `n > 0` above"). They are not placed on a line that starts with `//|` or `//@`.

**Counting.** The Phase 6 metric is counted by the script `scripts/count-unsafe.sh`: number of `unsafe` keyword occurrences in `crates/*/src/**` excluding `shim/` and `*-sys` crates, and the number of `SAFETY:` lines. A mismatch (an `unsafe` without a `SAFETY:`) fails CI. Do not write `unsafe` inside macro definitions meant to be silent: `unsafe` in a macro body counts once per macro definition and the macro carries the SAFETY note.

---

## 8. `DEVIATIONS.md`

Append-only file at the repo root (as is `UPSTREAM_BUGS.md`). A wrong or superseded entry is corrected by appending `CORRECTION <id> | <what changes>`, or `WITHDRAWN <id> | <reason, e.g. rule-mandated in RULEBOOK 0.3>`; when withdrawn, the `// [deviation: <id>]` tag is removed from the code. Line numbers in entries are informational only. Any change that is not a direct translation is recorded: a replacement of a library (§5), a change to make the code compile, a change to make a test pass, and a platform resolution. Not recorded (they are rule-mandated): everything this book prescribes, including glue trait impls, `Default` impls, `shim` calls named in a rule, and the relocation of struct emission.

Entry format, one line per entry:

```
DEV <id> | <path of .rs file> | <line> | <category> | <upstream file>:<line> | <reason>
```

- `<id>` is `<module>.<NNN>` (module stem, three-digit counter per module).
- `<line>` is the line in the `.rs` file at the time of writing (informational; the anchor is the tag below).
- `<category>` is exactly one of `compile`, `test`, `replaced-library`, `platform`.
  - `compile`: a change needed to make rustc accept the code: a lifetime-forced raw pointer, `const fn`, `mem::take` instead of a move, a borrow-checker workaround.
  - `test`: a change needed to make a test pass that is not a rulebook mapping (a test-only hook, a test-environment accommodation). Never a weakened assertion.
  - `replaced-library`: any use of a replacement for a C++ library (§5).
  - `platform`: an active branch of an `#ifdef` that needed a Rust substitute that is not a direct line translation, or a configuration macro decision outside the table in R4.27.
- `<reason>` is one sentence: what differs from a direct translation and why.
- In the Rust file, a line `// [deviation: <id>]` sits directly above the changed code.

Example:

```
DEV variant_json.001 | crates/libtransmission/src/variant_json.rs | 231 | replaced-library | libtransmission/variant-json.cc:229 | rapidjson GenericReader replaced by shim::rapidjson::Reader (serde_json streaming parse)
```

---

## 9. Tests (gtest to Rust)

Tests are translated in the same line format into `crates/<crate>/src/tests/<name>.rs` (§1.3). They are `#[cfg(test)]` modules inside the crate (D-012). A **different agent instance** than the module's translator translates the test file.

### 9.1 Test macros (summary of the §11 contract)

The shim module `crate::shim::gtest` (re-exported in `tests/mod.rs`) provides macros and functions named after gtest. All names are as in gtest.

| gtest | Rust |
|---|---|
| `TEST(Suite, name) { body }` | `TEST!(Suite, name, { body });` expanding to `#[test] fn Suite_name() { shim::gtest::run_test("Suite", "name", \|\| { body }) }` |
| `TEST_F(Fixture, name) { body }` | `TEST_F!(Fixture, name, \|this\| { body });` expanding to `#[test] fn Fixture_name()` that runs `Fixture`'s lifecycle (§9.3) and then the body with `this: &mut Fixture` |
| `TEST_P(Suite, name) { body }` + `INSTANTIATE_TEST_SUITE_P(Prefix, Suite, values…)` | §9.4 |
| `class X : public ::testing::Test` | §9.3 |
| `EXPECT_*`, `ASSERT_*` | §9.2 |
| `GTEST_SKIP()` / `GTEST_SKIP() << msg` | `GTEST_SKIP!()` / `GTEST_SKIP!(; msg)`: prints a skip notice to stderr and `return`s from the body; the test counts as passed |
| `ADD_FAILURE() << msg` | `ADD_FAILURE!(; msg)`: a non-fatal failure |
| `SCOPED_TRACE(name)` (`resume-test.cc:247`) | `let _trace = SCOPED_TRACE!(name);` (adds the message to every failure while alive) |
| `::testing::TempDir()` (`announce-list-test.cc:365`) | `shim::gtest::TempDir()` returning `Vec<u8>` (`/tmp/` with trailing slash, as gtest on Linux) |
| `::testing::UnitTest::GetInstance()->current_test_info()` (`test-fixtures.h:204`) | `shim::gtest::current_test_info()` with `.test_suite_name()` and `.name()`, which return `*const c_char` |

**Disabled tests (D-038).** A gtest `DISABLED_` test is translated in full and marked ignored, as gtest compiles but does not run it: `TEST!(#[ignore] Suite, DISABLED_name, { … });` and `TEST_F!(#[ignore] Fixture, DISABLED_name, |this| { … });`. The `TEST!`/`TEST_F!`/`TEST_P!` shim macros accept leading attributes.

**Mixed-width operands.** In `EXPECT_EQ` the narrower operand is cast to the wider type with `as` (R4.18).

**Soft-guarded raw reads (D-047g).** A raw read in a test that is guarded only by a preceding soft `EXPECT` is translated as upstream, with a SAFETY note saying so. It is logged in `UPSTREAM_BUGS.md` as `kind: ub-memory`, `translated-as: faithful behaviour`.

**Test names.** The Rust function name is `<Suite>_<name>` with the exact gtest spelling. Parameterised: `<Prefix>_<Suite>_<name>_<index>` (index `0` upward in value order). `TEST(Bitfield, count)` (`bitfield-test.cc:18`) is `fn Bitfield_count()`; `TEST_F(AnnouncerTest, parseHttpAnnounceResponseNoPeers)` (`announcer-test.cc:26`) is `fn AnnouncerTest_parseHttpAnnounceResponseNoPeers()`.

A test body is placed after the `//| {` line of the `TEST(…)` and closes after `//| }` with `});`, so the §1.2 positions apply: the macro invocation opens after `//| {` and closes after `//| }`.

### 9.2 Assertions: soft (EXPECT) vs fatal (ASSERT)

gtest `EXPECT_*` records a failure and the test **keeps running**; `ASSERT_*` records a failure and **returns from the current function** (only legal in `void` functions). The shim reproduces this:

- `shim::gtest::run_test` creates a thread-local failure list and runs the body. After the body (and after `TearDown`, which gtest runs even after a failure), if the list is non-empty it panics once with all collected messages (file, line, expression, values). The test fails at the end, not at the first `EXPECT`.
- `EXPECT_*!` macros evaluate their operands once, append a failure record on mismatch, and continue.
- `ASSERT_*!` macros do the same and then `return;` from the enclosing function or closure (`return ()`; in a closure it returns from that closure, as in C++ lambdas).
- A fatal failure in `SetUp` skips the body but still runs `TearDown` (`shim::gtest::HasFatalFailure()` is checked by the runner).

| gtest | Rust macro |
|---|---|
| `EXPECT_TRUE(c)` / `ASSERT_TRUE(c)` | `EXPECT_TRUE!(c)` / `ASSERT_TRUE!(c)` (607 / 169 uses) |
| `EXPECT_FALSE(c)` / `ASSERT_FALSE(c)` | `EXPECT_FALSE!(c)` / `ASSERT_FALSE!(c)` |
| `EXPECT_EQ(expected, actual)` / `ASSERT_EQ` | `EXPECT_EQ!(expected, actual)` using `==`; on failure prints both (Debug if available, else a placeholder) |
| `EXPECT_NE`, `ASSERT_NE` | `EXPECT_NE!(a, b)`, `ASSERT_NE!(a, b)`; on an `Option`-returning accessor compared to `nullptr`: `ASSERT_TRUE!(p.is_some())` (R4.10). A C++ `assert(x)` in test code is `debug_assert!(x)` (R4.22), not `assert!` |
| `EXPECT_LT`, `EXPECT_LE`, `EXPECT_GT`, `EXPECT_GE` | `EXPECT_LT!(a, b)`, … |
| `EXPECT_STREQ(a, b)` (`char const*`, null-safe, content equal) | `EXPECT_STREQ!(a, b)` (operands `*const c_char`) |
| `EXPECT_DOUBLE_EQ(a, b)` | `EXPECT_DOUBLE_EQ!(a, b)` (within 4 ULPs, gtest semantics) |
| `EXPECT_NEAR(a, b, abs)` | `EXPECT_NEAR!(a, b, abs)` (operands cast `as f64`, rule-mandated) |

**Streamed messages.** `EXPECT_TRUE(cond) << a << b;` (`error-test.cc:20`, `crypto-test.cc:84`) is `EXPECT_TRUE!(cond; a, b);` : after a `;`, the comma-separated values are appended to the failure message by `Display` (translated `operator<<` is `impl Display`, R4.21). `EXPECT_EQ(a, b) << m` is `EXPECT_EQ!(a, b; m)`.

Operand types: C++ implicit conversions in `EXPECT_EQ(2, error.code())` are spelled explicitly (R4.18): `EXPECT_EQ!(2, error.code())` is fine because the literal adapts; `EXPECT_EQ!(size_t, int)` needs an `as`.

`EXPECT_THAT`, matchers (`testing::` matchers), `EXPECT_THROW`, `EXPECT_DEATH`, `EXPECT_NO_THROW` and `testing::Mock*`/gmock are **not used** in 4.1.4 (grep: zero uses). If one appears, tag `// [gap: gtest <name>]`.

### 9.3 Fixtures

A fixture class is a struct implementing `shim::gtest::Fixture`:

```rust
pub trait Fixture: Sized {
    fn __new() -> Self;                  // the fixture's default constructor
    fn SetUpTestSuite() {}               // static, once per suite
    fn SetUp(&mut self) {}
    fn TearDown(&mut self) {}
}
```

- **Fixture classes in `test-fixtures.h`:** `TransmissionTest : ::testing::Test` (`test-fixtures.h:121`, `SetUpTestSuite` calls `tr_lib_init()`), `Sandbox` (a plain RAII class, line 130), `SandboxedTest : TransmissionTest` (line 194, helper statics such as `currentTestName`, `buildParentDir`), `SessionTest : SandboxedTest` (line 315, `SetUp`/`TearDown` overrides at 538/545). They are translated as ordinary structs, in the order in the file, by the usual rules. `TransmissionTest` is an empty struct that implements `Fixture` with `SetUpTestSuite() { tr_lib_init(); }`.
- **Fixture inheritance** is composition, first field `base` (R4.2.8): `SandboxedTest { pub base: TransmissionTest, sandbox_: Sandbox }`; `SessionTest { pub base: SandboxedTest, … }`. A `SetUp` override calls the base as `this.base.SetUp()` (C++ `SandboxedTest::SetUp();`, `test-fixtures.h:540`). A fixture that does not override `SetUp`/`TearDown`/`SetUpTestSuite` gets a glue impl that delegates to `self.base`.
- **Inherited members in a test body** are reached through the chain: in `TEST_F(SessionTest, …)` the unqualified `sandboxDir()` is `this.base.sandboxDir()`; `session_` is `this.session_`. The body is a closure over `this: &mut Fixture`.
- **Test-only classes defined in a test file** (`class AnnouncerTest : public SessionTest {};`) are structs with `base`.
- **Order per test:** `SetUpTestSuite` (once per fixture type per process, guarded by a `shim` registry), `Fixture::__new()`, `SetUp`, the body, `TearDown`, drop of the fixture. Panics in the body still run `TearDown` (`catch_unwind`, then resume the panic after collecting failures).
- **`using X = ::testing::TestWithParam<T>;`** is a struct `X { param: T }` implementing `Fixture` and `WithParam<T>` (`GetParam`, `set_param`) (§9.4).
- **`using MoveTest = SessionTest;`** (`move-test.cc:157`) is `pub type MoveTest = SessionTest;`. Then `TEST_F(MoveTest, …)`: the test name uses the alias spelling, the fixture is the aliased type.
- **Nested helper classes** (`MockMediator`, `session-alt-speeds-test.cc:22`): R4.5, nested name `Outer__MockMediator`.

### 9.4 Parameterised tests

`TestWithParam<T>` (`json-test.cc:23`, `crypto-test.cc:239`) and `WithParamInterface<T>` (`move-test.cc:35`, `subprocess-test.cc:45`):

- The fixture struct has a field `param: T` and implements `shim::gtest::WithParam<T>` (`GetParam(&self) -> &T`, `set_param`). `GetParam()` is `this.GetParam()`. The runner sets the parameter before `SetUp`.
- `TEST_P(Suite, name) { body }` is `TEST_P!(Suite, name, |this| { body });`, which defines `fn Suite__name_body(this: &mut Suite)` and nothing else.
- `INSTANTIATE_TEST_SUITE_P(Prefix, Suite, values[, namegen])` is `INSTANTIATE_TEST_SUITE_P!(Prefix, Suite, [name1, name2, …], [value0, value1, …]);` where the first list holds **all `TEST_P` names of that suite in file order** and the second is the translated `::testing::Values(…)`. It expands to one `#[test] fn Prefix_Suite_name_index()` per (name, value) pair. `::testing::PrintToStringParamName{}` and name generators are ignored (names always use the index). `INSTANTIATE_TEST_SUITE_P!` takes at most 128 values. `::testing::Values(32, 100, 1024, 3000)` (`crypto-test.cc:281`) is `[32usize, 100, 1024, 3000]`; element type per the fixture's `T`. `std::make_pair(a, b)` values are tuples. The instantiation line comes where it is in the file, after the tests (`crypto-test.cc:278`, `json-test.cc:301`, `move-test.cc:142`).
- A parameter-fixture with a second base (`class IncompleteDirTest : public SessionTest, public ::testing::WithParamInterface<…>`, `move-test.cc:33-36`) has `base: SessionTest` and `param`.

### 9.5 Locale and environment

Test translators call variadic functions in tuple form (R4.6). A test that reads `*end()` of a string literal expecting `'\0'` uses a NUL-terminated byte literal and trims the view (deviation `test`).

`GTEST_SKIP` for an unavailable locale (`json-test.cc:39`) is translated literally. `tr_locale_set_global` is part of the translated utils. The test machine decides.

### 9.6 Assets

Test assets are never copied. The CMake define `-DLIBTRANSMISSION_TEST_ASSETS_DIR="${CMAKE_CURRENT_SOURCE_DIR}/assets"` (`tests/libtransmission/CMakeLists.txt:73`) becomes, in `shim::gtest` (visible to tests as `LIBTRANSMISSION_TEST_ASSETS_DIR`):

```rust
pub const LIBTRANSMISSION_TEST_ASSETS_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../upstream/tests/libtransmission/assets");
```

and `UTILS_TEST_ASSETS_DIR` pointing at `upstream/tests/utils/assets`. A C++ use `LIBTRANSMISSION_TEST_ASSETS_DIR "/x.torrent"` (string-literal concatenation) is `format!("{}/x.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR)`. Tests that write into the asset directory (none expected) are a `[gap:]`.

### 9.7 Example

See §10.3 for a complete test (`error-test.cc`).

---

## 10. Worked example: `error.h`, `error.cc`, `error-test.cc`

Output file: `crates/libtransmission/src/error.rs` (header section then source section) and `crates/libtransmission/src/tests/error_test.rs`. This is the exact shape the line checker and reviewers expect. Rust that rules require but that is not a translation of a particular line (glue) is marked `// [glue]` in this example only for explanation; translators do not write that tag.

### 10.1 `error.rs`

```rust
use crate::*;
use std::ffi::c_char;
//@ upstream: libtransmission/error.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
use crate::shim::*;
//|
//| /** @brief Structure holding error information. */
//| struct tr_error
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_error() = default;
impl tr_error {
    pub fn new() -> Self {
        Self { message_: Vec::new(), code_: 0 }
    }
}
impl Default for tr_error { // [glue]
    fn default() -> Self { Self::new() }
}
//|
//|     tr_error(int code, std::string message)
//|         : message_{ std::move(message) }
//|         , code_{ code }
//|     {
impl tr_error {
    pub fn new__2(code: i32, message: Vec<u8>) -> Self {
        let mut this = Self { message_: message, code_: code };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto code() const noexcept
//|     {
impl tr_error {
    pub fn code(&self) -> i32 {
//|         return code_;
        return self.code_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto message() const noexcept
//|     {
impl tr_error {
    pub fn message(&self) -> &[u8] {
//|         return std::string_view{ message_ };
        return &self.message_[..];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_value() const noexcept
//|     {
impl tr_error {
    pub fn has_value(&self) -> bool {
//|         return code_ != 0;
        return self.code_ != 0;
//|     }
    }
}
//|
//|     [[nodiscard]] explicit constexpr operator bool() const noexcept
//|     {
impl tr_error {
    pub fn operator_bool(&self) -> bool {
//|         return has_value();
        return self.has_value();
//|     }
    }
}
//|
//|     void set(int code, std::string&& message)
//|     {
impl tr_error {
    pub fn set(&mut self, code: i32, message: Vec<u8>) {
//|         code_ = code;
        self.code_ = code;
//|         message_ = std::move(message);
        self.message_ = message;
//|     }
    }
}
//|
//|     void set(int code, std::string_view message)
//|     {
impl tr_error {
    pub fn set__2(&mut self, code: i32, message: &[u8]) {
//|         code_ = code;
        self.code_ = code;
//|         message_.assign(message);
        self.message_ = message.to_vec();
//|     }
    }
}
//|
//|     void set(int code, char const* const message)
//|     {
impl tr_error {
    pub fn set__3(&mut self, code: i32, message: *const c_char) {
//|         set(code, std::string_view{ message != nullptr ? message : "" });
        // SAFETY: a non-null `message` is a NUL-terminated C string supplied by the caller, as in upstream.
        self.set__2(code, unsafe { cstr_to_sv(if !message.is_null() { message } else { c"".as_ptr() }) });
//|     }
    }
}
//|
//|     void prefix_message(std::string_view prefix)
//|     {
impl tr_error {
    pub fn prefix_message(&mut self, prefix: &[u8]) {
//|         message_.insert(std::begin(message_), std::begin(prefix), std::end(prefix));
        self.message_.splice(0..0, prefix.iter().copied()).for_each(drop);
//|     }
    }
}
//|
//|     // convenience utility for `set(errno, tr_strerror(errno))`
//|     void set_from_errno(int errnum);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     /** @brief Error message */
//|     std::string message_;
// [no-equivalent: field; see struct tr_error below]
//|
//|     /** @brief Error code, platform-specific */
//|     int code_ = 0;
// [no-equivalent: field; see struct tr_error below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_error {
    message_: Vec<u8>,
    code_: i32,
}
//@ upstream: libtransmission/error.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include "libtransmission/error.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| void tr_error::set_from_errno(int errnum)
//| {
impl tr_error {
    pub fn set_from_errno(&mut self, errnum: i32) {
//|     code_ = errnum;
        self.code_ = errnum;
//|
//|     message_ = errnum != 0 ? tr_strerror(errnum) : "";
        // SAFETY: tr_strerror() returns a NUL-terminated string that stays valid for the duration of this call.
        self.message_ = unsafe { cstr_to_sv(if errnum != 0 { tr_strerror(errnum) } else { c"".as_ptr() }) }.to_vec();
//| }
    }
}
```

(The `//|` lines in these three listings are the complete upstream files and were checked against `upstream/` with the D-005 comparison, so they are exact. `cstr_to_sv` is an `unsafe fn` of the shim, hence the `unsafe` blocks and `SAFETY` notes.)

Notes on the example: the constructor placement (`new__2`: `let mut this = Self {…}` after `//| {`, `this` returned after `//| }`, R4.8); `explicit operator bool` is `operator_bool` (R4.21); `set`/`set__2`/`set__3` follow header declaration order (§2.2); `std::move(message)` of a by-value parameter is plain `message` (R4.9); the struct is emitted after `//| };` with the fields tagged earlier (R4.2); the member declaration `set_from_errno` is tagged and its definition is an `impl` block in the source section (R4.3); `constexpr`/`TR_CONSTEXPR20` are dropped (R4.20); `std::string_view` is `&[u8]` (R4.15); the `char const*` overload is `*const c_char` (R4.1); the `//| #include "libtransmission/tr-macros.h"` line is followed by `use crate::tr_macros::*;` (R4.26).

### 10.2 What the line checker sees

Only the `//|` lines (and `//@` section starts), in order, per section. Everything else in the example, including the tags, the Rust and the `use` lines, is ignored by it.

### 10.3 `tests/error_test.rs`

`upstream/tests/libtransmission/error-test.cc` (37 lines), translated by a different agent. Uses §9, R4.15 (`sv!`), R4.21:

```rust
use crate::*;
//@ upstream: tests/libtransmission/error-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST(Error, errorSet)
//| {
TEST!(Error, errorSet, {
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(error.has_value()) << error;
    EXPECT_FALSE!(error.has_value(); error);
//|     error.set(2, "oops"sv);
    error.set__2(2, sv!("oops"));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(error.has_value()) << error;
    EXPECT_TRUE!(error.has_value(); error);
//|     EXPECT_EQ(2, error.code());
    EXPECT_EQ!(2, error.code());
//|     EXPECT_EQ("oops"sv, error.message());
    EXPECT_EQ!(sv!("oops"), error.message());
//|
//|     error.prefix_message("error: ");
    error.prefix_message(sv!("error: "));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(error.has_value()) << error;
    EXPECT_TRUE!(error.has_value(); error);
//|     EXPECT_EQ(2, error.code());
    EXPECT_EQ!(2, error.code());
//|     EXPECT_EQ("error: oops"sv, error.message());
    EXPECT_EQ!(sv!("error: oops"), error.message());
//|
//|     error = {};
    error = tr_error::new();
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(error.has_value()) << error;
    EXPECT_FALSE!(error.has_value(); error);
//| }
});
```

`error.set(2, "oops"sv)`: the second argument is `std::string_view`, so overload 2 (`set__2`). The streamed `error` requires `impl Display for tr_error`, which comes from the translated `operator<<` in `test-fixtures.h:34` (R4.21).

---

## 11. Shim contract

Hand-written support code in `crates/libtransmission/src/shim/` (`pub mod shim;` in `lib.rs`; re-exported to `utils` through the `libtransmission` crate). It is not translated code: it has no line format, no ledger rows, and is written and tested by the Dependencies/FFI session (not translators). Translators only call it. It must provide at least the following names (additions go through the orchestrator, §13):

| Group | Names |
|---|---|
| Numbers | `trait CInt` (implemented for `u8..u64`, `i8..i64`, `usize`, `isize`): `cast::<U>()`, `wrapping_add/sub/mul/neg`, `count_ones`, `leading_zeros`, `trailing_zeros`, `MAX`, `MIN`, `BITS`, `IS_SIGNED`, assoc. type `Unsigned`; `from_chars_int` |
| Strings/bytes | `sv!("lit")`, `B(&[u8])` (Display), `cstr_to_sv(*const c_char) -> &'static [u8]`, `c_str(&[u8]) -> CStrTemp` (`as_ptr()`), `sv_find`, `sv_starts_with`, `sv_ends_with`, `sv_find_first_of`, `sv_find_first_not_of`, `sv_find_last_of`, `sv_find_last_not_of` (`usize` results, `npos = usize::MAX`), `trait HasCStr` (contract: `fn c_str(&self) -> *const c_char`, NUL-terminated, valid while `self` is unchanged), `bescape`, `bdecode`, `slice_from_raw_parts`, `slice_from_raw_parts_mut`, `locale` |
| Formatting | `bformat!`, `bwrite!`, `bprint!`, `beprint!` (C stdio `stdout`/`stderr`, D-045), `FormatToNResult { out, size }`, `fmt_runtime`, `format_to_n`, `fmt_float`, `fmt_alt_octal`, `fmt_locale_int`, `fmt_locale_float`, `fmt_strftime`, `fmt_strftime_gmt`, `fmt_chrono` |
| Globals | `Global<T>` (`new(fn() -> T)`, `unsafe get(&self) -> &mut T`), `TypeMap` (generic static data members, keyed by `TypeId`) |
| Smart pointers | `SharedPtr<T>`, `WeakPtr<T>`, `make_shared`, `make_shared_esft`, `AssertSend<T>`, `nullptr_t` |
| Concurrency | `Mutex`, `RecursiveMutex`/`RecursiveGuard`, `SharedMutex`, `Condvar`, `lock_all`, `Promise<T>`/`Future<T>`, `sleep_for` |
| Time | `seconds`, `milliseconds`, `microseconds`, `nanoseconds`, `minutes`, `hours`, `duration_cast`, `system_clock`, `steady_clock`, `time_point`, `time_now` |
| System | `errno()`, `set_errno(i32)`, `random::{mt19937, random_device, uniform_int_distribution}` |
| `sys` (D-039) | `shim::sys`: types, consts and function-like macros of system headers that the `libc` crate lacks (`fs_disk_quota`, `Q_XGETQUOTA`, `QCMD`, `btodb`, `QIF_DQBLKSIZE_BITS`, `_PATH_MOUNTED`, `S_ISDIR`, `S_ISREG`, …), imported `use crate::shim::sys::*;` |
| Containers | `small::UnorderedMap`, `small::UnorderedSet` |
| Libraries | `rapidjson::{Reader, Handler, Writer, PrettyWriter, ParseErrorCode, ParseFlags, MemoryStream, AutoUTFInputStream, GetParseError_En, OutputStream}`, `from_chars_f64`, `utf8_replace_invalid`, `wide::{UintWide, powm}`, optional `sigslot` |
| Tests | `gtest::{TEST!, TEST_F!, TEST_P!, INSTANTIATE_TEST_SUITE_P!, EXPECT_*!, ASSERT_*!, GTEST_SKIP!, ADD_FAILURE!, SCOPED_TRACE!, Fixture, WithParam, run_test, run_test_f, HasFatalFailure, current_test_info, TempDir, LIBTRANSMISSION_TEST_ASSETS_DIR, UTILS_TEST_ASSETS_DIR}` |

---

## 12. Resolved questions (Phase 1) and open items for Phase 2

### Resolved questions (Phase 1)

1. **Q1 block tags: resolved.** Allowed, optional (D-028; RULEBOOK 0.2/0.3).
2. **Q2 bytes vs `String`: resolved.** Bytes kept; byte-exact formatting through lossless `B` and the `bformat!` family (D-031). Evidence: benc/json round-trip tests pass (variant-test 32/32).
3. **Q3 `this` escaping in constructors: resolved (Wave 1, D-046).** Form in R4.8 (`Box::into_raw`, `this_ptr`); first exercised by `timer_ev`. Whether later moves of the returned `Box` retag the heap allocation is listed below (Phase 4 Miri).
4. **Q4 pointer-and-length pairs: resolved.** Kept raw at signatures (design fidelity). Pilot count: 318 `unsafe` over about 10.7k source lines plus 2.4k test lines, all with SAFETY notes; slices are formed only through the null-safe `shim::slice_from_raw_parts`, which removed the one latent UB found (bitfield `set_raw`). Revisit in Phase 6.
5. **Q5 `std::function` copies and `Send`: resolved.** Not exercised (no threads crossed in pilot modules except test_fixtures' verify callback, handled with raw `this_ptr` and a SAFETY note). Rule kept; open item for waves 3 and 4 (session thread, web).
6. **Q6 downcasts of polymorphic bases: resolved.** R4.5 form (`as *mut Derived`; `as_any` only where upstream uses `dynamic_cast`). Not exercised in the pilot.
7. **Q7 struct emission at class end: resolved.** Confirmed workable on `tr_variant` (`variant.h`, about 580 lines with nested classes) and `tr_strbuf`; no readability complaints from reviewers.
8. **Q8 config macros: resolved.** `docs/config-macros.md` (D-032).
9. **Q9 sys crate names: resolved.** Confirmed, 12 `tr-*-sys` crates; `tr-openssl-sys` extended with libssl/X509 symbols (6de7e28).
10. **Q10 locale formatting: resolved.** Tests run in the C locale (Docker); `shim::fmt_locale_*` follow the process locale set via `tr_locale_set_global` (`shim::locale`). Locale-specific tests (json-test, da_DK etc. installed in the reference image) are Phase 2 wave-2 evidence.
11. **Q11 drop order: resolved.** No pilot class needed reversed fields; rule kept.
12. **Q12 `OVERLOADS.tsv` / `count-unsafe.sh`: resolved.** Both exist (4890a3a); `OVERLOADS.tsv` must be regenerated to include explicit-template-argument overloads (`get_if__3`/`__4`), listed below.
13. **Q13 `const fn`: resolved.** 0 `compile` deviations from the plain-`fn` policy in the pilot; the one const need (`quarks_are_sorted` for a `static_assert`) is rule-mandated by R4.20 (0.2).
14. **Q14 `std::sort` ordering: resolved.** No pilot test depended on it; rule kept.
15. **Q15 `TEST_P` registry: resolved.** Confirmed (crypto-test `CryptoRandBufferTest` x4 pass; names map by count in pass-compare).
16. **Q16 `static mut`: resolved.** 0 occurrences in translated code; `Global<T>` covers all globals (grep evidence).

### Open items for Phase 2

- Q5, Q6 first real cases (session thread, peer classes).
- `const_cast` this sites (R4.13) for Phase 4 Miri.
- `OVERLOADS.tsv` template-argument overloads (tool fix).
- Box retag: whether later moves of a `Box<Self>` returned by a constructor (R4.8, D-046) retag the heap allocation (Phase 4 Miri).
- `TR_ASSERT` is active in Rust tests but compiled out in the oracle (NDEBUG): classify assertion-only failures.

---

## 13. Change control

This is version 1.1 (Phase 2 Wave 1). From 1.0 on **only the orchestrator changes the rulebook**, as a new numbered version with a dated change list at the end of this file and the affected `LEDGER.csv` rows marked for re-translation if a rule that changes output is revised. Workers never edit `RULEBOOK.md`. They tag the gap (`// [gap: …]`), carry on with the closest mapping, and report it. Changes that only add a mapping for an uncovered construct do not invalidate existing translations.

**Change log:** 0.1 (Phase 0, 2026-11-14): initial version from PLAN §3 and D-005, D-008, D-012.
0.2 (Phase 1, 2026-11-14): pilot batch A translator findings. Touched: §1.1, §1.2, §1.3, §2.2, §2.3, R4.6, R4.8, R4.9, R4.15, R4.20, R4.22, R4.23, R4.26, R4.27, §9.2, §10.1.
0.3 (Phase 1, 2026-11-14): batch B translation, build-fix and review findings; D-029, D-030, D-031 folded in
Touched: §1.1, §1.3, §2.2, §2.3, R4.3, R4.5, R4.6, R4.8, R4.11, R4.13, R4.14, R4.15, R4.17, R4.20, R4.21, R4.22, R4.23, R4.24, R4.26, R4.27, §5.1, §5.3, §5.5, §8, §9.1, §9.3, §9.4, §9.5, §10.1, §10.3, §11, §12.
1.0 (Phase 1 exit, 2026-11-14): pilot complete; §12 resolved; rules 1–13 of the 1.0 list
1.1 (Phase 2 W1, 2026-11-14): D-038..D-047 and W1 findings. Touched: §1.1, §1.3, §1.4, R4.1, R4.7, R4.8, R4.10, R4.13, R4.15, R4.16, R4.21, R4.22, R4.23, R4.26, §5.1, §6.2, §9.1, §11, §12.
