# RULEBOOK: C++ to Rust translation rules

**Version 1.4 (2026-11-14).** 1.4 = 1.3 plus 38 amendments from the Wave 3 rulebook candidates (D-064); 1.3 = 1.2 plus 19 amendments (D-056). Both listed in `docs/rulebook/history.md`. Full 1.1 text: `docs/rulebook/RULEBOOK-1.1-full.md`. Change log: `docs/rulebook/history.md`.

**Audience:** translators, test-translators, build-fix agents, reviewers. Follow mechanically; "exactly one mapping" means no alternative. Uncovered construct: translate as closely as possible, tag `// [gap: <what is missing>]`, carry on (a gap is not a deviation). Baseline: upstream Transmission `4.1.4` (`a6d907d9ea2313143af714d7830feb6c1b60b84c`) in read-only `upstream/`; "C++ example" citations are `file:line` relative to `upstream/` at that commit. Rust snippets are normative for shape and naming; they show the rules, not finished code. `→ file` = detail in `docs/rulebook/file` (read it when the rule applies; it is normative).

Contents: 1 Line format/files · 2 Names · 3 Design rule · 4 Construct mappings · 5 Replaced libraries · 6 FFI · 7 unsafe · 8 DEVIATIONS · 9 Tests · 10 Worked example · 11 Shim · 12 Questions · 13 Change control

---

## 1. Line format, file mapping, split files → format-files.md

### 1.1 Markers (D-005, fixed contract)
- A `.rs` file has one section per upstream file translated: header section first, then source section. Markers are comments whose first non-blank chars are exactly `//|` or `//@`; nothing else is a marker.
- Section start: `//@ upstream: <path relative to upstream/>`.
- Original line: `//| <exact original text>`; empty original is `//|`; indentation before `//|` ignored; text after `//| ` verbatim (upstream comment `    // foo` is `//|     // foo`).
- Original line with content but no Rust is followed at once by `// [no-equivalent: <reason>]`. No tag needed on: blank lines, comment-only lines, `{`/`};` of an enum or anonymous enum (D-047a), `{`/`}` of `extern "C" {`, and head/continuation/structural lines of a construct whose Rust §1.2 places later (function heads, `if (`/condition lines, `else`, `}` before `else`, `do`, `case X:`, `template<…>` heads, middle lines of multi-line statements). A tag on a multi-line declaration goes after its last line.
- Optional block form on the directive opening an inactive preprocessor branch: `// [no-equivalent-block: out-of-scope platform]` or `// [no-equivalent-block: inactive configuration (<macro>)]`; covers lines to the next directive at the same nesting; never both block tag and per-line directive tag (R4.27).
- Line checker compares each section's `//|` lines in order to upstream at the pinned commit (trailing whitespace and final newline ignored). Never alter, drop, add or reorder `//|` lines. Run it before handover.
- No note of any kind on a `//|` or `//@` line; notes are separate `//` lines. Copyright header lines are `//|` lines.
- Standard tags (use verbatim, tooling counts them):

| Original line | Tag |
|---|---|
| `#pragma once`, include guards | `[no-equivalent: include guard]` |
| `#include <std header>` | `[no-equivalent: #include of C++ standard library]` |
| `#include "gtest/gtest.h"` | `[no-equivalent: replaced library googletest]` |
| `<fmt/…>` `<small/…>` `<rapidjson/…>` `<fast_float/…>` `<utf8…>` `<math/wide_integer/…>` `<sigslot…>` | `[no-equivalent: replaced library <name>]` |
| own header include in the `.cc` | `[no-equivalent: header of this module is in the same file]` |
| `#ifndef __TRANSMISSION__` / `#error only libtransmission should #include this header.` / its `#endif` | `[no-equivalent: include restriction]` |
| forward declaration | `[no-equivalent: forward declaration]` |
| member/free function declaration defined in the `.cc` | `[no-equivalent: declaration; definition in source section]` |
| `public:` `private:` `protected:` | `[no-equivalent: access specifier]` |
| data member declaration | `[no-equivalent: field; see struct <name> below]` |
| `friend …;` | `[no-equivalent: friend]` |
| `= delete` copy/move ctor or assignment | `[no-equivalent: deleted special member]` |
| `~X() = default;`, `virtual ~X() = default;` | `[no-equivalent: destructor is implicit]` |
| `static_assert` Rust cannot express | `[no-equivalent: static_assert]` |
| `using namespace …;` | `[no-equivalent: using-directive]` |
| inactive `#ifdef` branch | block form; R4.27 |
| `namespace X {`, `} // namespace X`, braces of flattened namespace | `[no-equivalent: namespace flattened]` |
| value-less `#define NAME` | `[no-equivalent: preprocessor directive]` |
| `extern "C"`/`extern "C++"` linkage line | `[no-equivalent: linkage specification]` |
| C/C++ std header (`<stddef.h>` `<stdint.h>` `<time.h>` `<stdbool.h>` `<cstdio>` `<cmath>` `<cstdlib>`…) | `[no-equivalent: #include of C/C++ standard library]`, except first one whose names are used via `libc`: followed by `use libc;` (R4.26, D-047e) |
| `#cmakedefine`/`#undef`/`@VAR@` of a CMake template | substituted value (`docs/config-macros.md`), no tag; no value: `[no-equivalent: preprocessor directive]` |
| trailing `break;` ending a `case` | `[no-equivalent: trailing break; the match arm ends the case]` (D-043) |
| trait member body relocated to the trait (line has no Rust) | `[no-equivalent: trait member; body in trait <Name> at class end]` |
| pure virtual declaration | `[no-equivalent: pure virtual; implemented in <Type>]` |
| interface constructor (default ctor of an interface) | `[no-equivalent: interface has no constructor]` |

### 1.2 Where the Rust lines go
1. Simple statement/declaration: Rust right after its last `//|` line.
2. Block-opening construct (fn, if, for, while, switch, class, namespace, lambda): Rust head plus `{` right after the `//|` line holding the C++ `{`; head lines before it get no Rust. `for`: Rust `init` and `while cond {` after the body's `//| {`; increment and closing `} }` after the `//| }`.
3. Closing brace: Rust `}` right after `//| }` (with its `;`, `)` or `while (…)` tail).
4. Constructs C++ writes in one place and Rust in several go where §4 says (struct at class end R4.2; out-of-line members in source section R4.3).
5. Multi-line statement: Rust after the last `//|` line; may span lines, not scattered.
6. A `//|` line has no Rust only if tagged, blank, or comment-only. Bare `{ … }` block in a function is a Rust block.

### 1.3 File mapping (D-012)
- `libtransmission/<stem>.{h,cc}` → `crates/libtransmission/src/<stem_>.rs` (header then source section); one-sided files keep one section; `<stem>-<variant>.cc` is its own module `<stem>_<variant>.rs`; `daemon/<x>` → `crates/daemon/src/`; `utils/<x>.cc` → `crates/utils/src/<x>.rs` (`remote|create|edit|show` have `fn main`, binaries `transmission-*`); `tests/libtransmission/<stem>` → `crates/libtransmission/src/tests/<stem_>.rs`; `tests/utils/*` → `crates/utils/src/tests/`; test assets not copied (§9.6). Module name = file name with `-` → `_`, extension dropped. `int main(argc, argv)` of a test-tree helper: `pub fn main()` in its `rs_path` reading `std::env::args_os()`, tag `[no-equivalent: program entry point; see fn main]` (tests-gtest.md).
- Not translated (ledger "skipped: out of scope"): `*-win32.cc`, `*.mm`, `watchdir-kqueue.cc`, `crypto-utils-{ccrypto,mbedtls,wolfssl}.cc`, `utils.mm`. `watchdir-generic.cc`, `watchdir-inotify.cc`, `crypto-utils-fallback.cc` (all lines inactive) are translated.
- Translators never edit `lib.rs`/`mod.rs`; the orchestrator generates them (`tools/gen-mods/gen_mods.py`) from `LEDGER.csv`. Crate-level `#![allow(…)]` attributes and `#![recursion_limit = "1024"]` live only in `lib.rs`/`main.rs`. Forward stubs (D-022/D-030): `src/stubs/<module>.rs`, build-fix role only; Phase 3 needs `src/stubs/` empty. Edition 2021, default `overflow-checks`.
- Every translated/test `.rs` starts with `use crate::*;` before the first `//@` line; `use` for an `#include` goes right after that `//|` line (R4.26). C types need `use std::ffi::{…};` after it (D-044); shim items `use crate::shim::*;` / `use crate::shim::sys::*;` (D-039) after the `#include` needing them. `errno`/`set_errno(e)` are shim functions. A `#[macro_export]` macro in a `cfg(test)` module is used unqualified in its file.

### 1.4 Split files (logic > ~800 lines; tables/declaration headers > ~1,500; D-036)
- Orchestrator hands out contiguous ranges cut at blank original lines between top-level items or between member definitions; never inside a function.
- Task writes `crates/<crate>/parts/<module>.<h|cc>.<NN>.rs.part`; part 01 holds the `//@` line; a part has only its own `//|` lines plus Rust; the part with a class's `};` emits the struct, earlier parts only tag fields.
- Cross-part names resolved by name (no `use`). Orchestrator reassembles with `cat` in `NN` order and checks; never hand-edit the reassembled file; reassembled parts are never re-split. Verify a part by assembling it with the `line-check scaffold` lines of the other ranges.

### 1.5 Comments
Upstream comments are `//|` lines, never doc comments. Own `//`/`///` notes allowed if they do not alter a `//|` run.

### 1.6 Recorded forms (former candidates)
Forms ruled during the port that were first logged as "RULEBOOK 1.5 candidates". They add no rule; each line is the form as ruled.
- C-API-shaped getter returning `c_str()` of an owned string: reuse the done-module precedent (`interned_string.rs`, `session_id.rs`, `webseed.rs` `*_c_` caches); otherwise the owner keeps one NUL-terminated copy refreshed where the string changes, no per-call `Box::leak` (D-106(b)).
- Private C++ fields read as places by a parent module: `pub`, accepted; §2.3 has no narrower form (D-106(e)).
- String macro concatenated into a `const`: `concat!(..., NAME!(), ...)` when `NAME` is a literal `macro_rules!` (R4.22 all-literal case, no tag); otherwise the folded literal with a `[deviation: test]` tag and reason (D-130(b)).
- `let x = x.unwrap();` after `ASSERT_TRUE!(x.is_some())` is the R4.10 consequence, accepted as is (D-130(c)).
- Anonymous namespace inside a named namespace whose items are `pub(crate)` for the parent (reverse of R2.3): a `// [gap: ...]` tag with that reason at the module line (D-130(d)C1, D-131).
- `TR_ASSERT` on a reference-typed parameter: `[gap: TR_ASSERT on a reference-typed parameter]` plus a DEV row, body `TR_ASSERT!(true)` (D-102(f), DEV announcer.650).
- Range-for whose body borrows the container again: an index loop over `0..len()` evaluated once, `compile` DEV row and tag (D-102(f), DEV announcer.651).
- Trait method with no Rust provider (`Mediator::dns_lookup` forwarder): kept as a gap (D-102(g)).
- `[no-equivalent: local reference alias ...]` tag: precedent `torrent_magnet.rs` stands (D-102(k)).
- Where a deviation covers a `let` between its tag and its SAFETY line: deviation tag first, then SAFETY (D-102(e), D-097).
- `unsafe` inside macro arguments: hoisted to a `let` line with its own SAFETY line (R5j-3 F1); in a plain `if` condition it is not hoisted (D-133(c), D-130(d)3).
- `Box<Self>` retag and trait-object re-entry (`&mut dyn` outer, raw inherent inner): not rule gaps; Miri list items with SAFETY notes at the call sites (D-102(k), D-106(a); docs/phase4/miri-list.md).
- `if let` / let-else nullable guards (former candidate R5n-4, against R4.10): accepted as written (D-5060).
- Plain `+= 1` loop counters (former candidate R5n-3 K3, against R4.18.3): accepted as written (D-5060).
- Tag, `let`, then SAFETY line order (former candidate R5a-1 C5; only the tag-then-SAFETY part is ruled above): accepted as written (D-5060).
- Rulebook observations T5l-1 and T5l-4 (former candidates, no ruling before D-5060): accepted as written; no rule change (D-5060).

---

## 2. Names → names.md

### 2.1 Identifiers kept exactly
Types, functions, methods, fields, constants, enumerators, macros, parameters and locals keep C++ spelling (`flags_`, `tr_torrentStart`); never convert case. Naming lints off crate-wide. Locals exception: Rust-forbidden shadowing/keyword (§2.4) and `this` (R4.4).

### 2.2 Overloads (one scheme)
Overload set = same name, same scope, across header and source sections of one module (anonymous-namespace functions share module scope; template and non-template together; const/non-const pair is two members).
- Order by first declaration (header first); a `.cc` definition belongs to the declaration with the same signature. First keeps the name; then `name__2`, `name__3`.
- Constructors: `new`, `new__2`, … in declaration order (incl. `= default`, ctor templates); copy/move/`= delete` ctors excluded (R4.8). Implicit default ctor (class default-constructed upstream): `pub fn new() -> Self` + `Default` glue at the class `};`.
- Explicit-template-argument overloads are members (`get_if__3`); operators use R4.21 names plus ordinals (`operator_assign__2`).
- Call sites pick by C++ overload resolution and write the Rust name; undecidable: `// [gap: ambiguous overload <name>]`. Default arguments make no overloads (R4.12). Inactive-`#ifdef` overloads excluded.
- `OVERLOADS.tsv` (`python3 -I tools/overloads/overloads.py`) is authoritative for ordinals; a written Rust signature is authoritative for its callers. Example: `tr_strv_sep(&str,&token,',')` → `tr_strv_sep__4(&mut str, &mut token, b',')`.

### 2.3 Namespaces and visibility
| C++ | Rust |
|---|---|
| any top-level namespace (`libtransmission`, `transmission`, `JsonRpc`, `…::test`) | flattened; qualifier dropped; tag `[no-equivalent: namespace flattened]` |
| nested named namespace (`evhelpers`, `detail`) | `pub mod <last> { … }` inline (keyword names raw); split across files: a `pub mod` per file; reopened: k-th is `pub mod N__k { use super::*; … }` + `pub use super::N__k::*;` in first |
| named in anonymous namespace | private `mod`, items `pub` |
| anonymous namespace / file-scope `static` in `.cc` | module-level, no `pub`; tag `[no-equivalent: anonymous namespace; items are private]` |
| `static`/`static inline` in a header | `pub` |
| `inline [[maybe_unused]] [[nodiscard]] noexcept explicit override final` | dropped (`[[noreturn]]` → `-> !`) |
| public member/non-member in header | `pub` |
| private member | no modifier |
| protected member | `pub(crate)` |
| friend-named member, `friend class …Test` target, private member named by another `.rs` | `pub(crate)` |
| nested type `A::B` | module-level `A__B` (deeper `A__B__C`); uses written `A__B` |
| `using`/`typedef` alias | `pub type Alias = Type;` (nested `A__Alias`) |
File module and nested namespace of the same name: callers `use crate::benc::benc;`. `A::member` stays `A::member`.

### 2.4 Keywords
Rust keyword identifiers are raw (`r#type`, `r#move`, …) at declaration and use. `self Self super crate` take two trailing underscores (`self__`). Never glob-import translated enums (`use E::*`).

---

## 3. Design rule and `UPSTREAM_BUGS.md` → bugs-deviations.md
### 3.1 Rule
Same types, functions, order, control flow. No reordering (except R4.2/R4.3/R4.5), merging, splitting, helper extraction, inlining, "while I'm here" fixes, changed algorithms (unless a rule maps it), or added/removed/changed logging. Upstream bugs/UB are translated to typical Linux x86_64/arm64 behaviour; if not reproducible (OOB read, buffer overflow) translate to a panicking operation (`assert!` on length allowed), logged `status: panics` / `translated-as: panics`.

A `[gap: …]` construct is still translated into working code, as closely as possible. `unimplemented!`/`todo!`/`panic!` placeholders are forbidden in translated code (only forward stubs use `unimplemented!`).
### 3.2 `UPSTREAM_BUGS.md`
Append-only; block per bug `## UB-<module>-<NNN>` with fields upstream, rust (anchor `// [upstream-bug: UB-<module>-<NNN>]` on its own line above the code), kind, what, why-bug, translated-as (`faithful behaviour | panics`), status. Never fix the bug. Format detail → bugs-deviations.md.

---

## 4. Construct mappings
Every rule has one mapping and at least one upstream example. The Rust code uses the §11 shim types where named.

### R4.1 Fundamental types → classes-ctors.md
`bool`→`bool`; `intN_t/uintN_t`→`iN/uN`; `short int unsigned`→`i16 i32 u16 u32`; LP64 `long`/`long long`→`i64`/`u64`; `size_t uintptr_t`→`usize`, `ssize_t ptrdiff_t intptr_t`→`isize`; `time_t off_t`→`i64`, `pid_t`→`i32`; `float double`→`f32 f64`, `long double`→`f64` + `// [gap: long double]`; `char`→`u8` (always; `c_char` only at FFI); `signed/unsigned char`→`i8/u8`; `std::byte`→`u8`; C string `char const*`/`char*`→`*const c_char`/`*mut c_char`; byte buffer with length→`*const u8`/`*mut u8`; `void*`→`*mut c_void`/`*const c_void`; `nullptr`→`null_mut()`/`null()`/`None`. Aliases keep names (`pub type tr_sha1_digest_t = [u8; 20];`).
- `char*` buffer receiving a NUL-terminated C string → `*mut c_char`; a byte buffer that is not a C string → `*mut u8`.

### R4.2 Classes and structs → classes-ctors.md
1. `class`/`struct` → `#[repr(C)] pub struct Name {…}` right after the closing `//| };`, fields in declaration order, visibility §2.3.
2. Field `//|` lines tagged `[no-equivalent: field; see struct <Name> below]`.
3. `#[derive(Clone)]` iff copyable in C++; `Copy` iff also all fields `Copy`; `Debug` iff all fields `Debug`; never implicit `PartialEq/Eq/PartialOrd/Hash` (R4.21).
4. Struct has no initialisers (ctors use them, R4.8).
5. Reference fields → raw pointers (`*mut (dyn Trait + 'static)` for abstract, else `*mut T`); use `unsafe` + SAFETY. `const&` fields too: no const variant.
6. `struct X {};` → `pub struct X;`.
7. Nested types emitted at their own closing line, before the outer struct.
8. Inheritance without virtuals: base is first field `base`; `static_cast<Derived*>` is `as *mut Derived` + SAFETY.
9. Virtual inheritance: R4.5. 10. Unions: `#[repr(C)] pub union`. Anonymous union with a declarator (`union {…} h = {};`): `pub union <Owner>__<name>` plus field `name: <Owner>__<name>`, initialised in the ctor. 11. Bitfields: `// [gap: bitfield]`.
- Class/struct declared inside a function body: local item emitted after its `//| };` inside the function; its members in local `impl` blocks.

### R4.3 Member functions → classes-ctors.md
Each member function is its own `impl <Name> { … }` block (templates `impl<T> Name<T>`), opened/closed per §1.2; `Class::` dropped. Receiver: non-const `&mut self`, const `&self`, static none. `auto` return written explicitly. Members used unqualified become `self.x`. Header declarations are tagged; definitions in the source section. Static data members: R4.17.

### R4.4 `this` → classes-ctors.md
Methods: `this`→`self`, `this->x`→`self.x`, `return *this;`→`return self;`. Constructors: local `this` (R4.8). Stored/passed `this`: `self as *mut Self as *mut c_void`.

### R4.5 Interfaces, inheritance, virtuals, Mediators → classes-ctors.md
- Abstract interface class (no data) → trait of the class's name: pure virtual required; virtual-with-body and non-virtual inline provided; const `&self`/else `&mut self`; static members → `impl dyn Trait { … }` called `<dyn Foo>::create`; virtual dtor tagged `[no-equivalent: destructor is implicit]`; nested types module-level. Generic provided method: `where Self: Sized` (keeps the trait `dyn`-usable).
- Reference/pointer to interface → trait object (`&mut dyn T`, stored `*mut (dyn T + 'static)`); `unique_ptr<I>` → `Option<Box<dyn I>>`; `shared_ptr<I>` → `SharedPtr<dyn I>`. By-value interface member → `Box<dyn I>`, built in the ctor, no gap tag.
- Concrete implementation: (1) each override is an ordinary inherent method, same name, at its own position; (2) at the class `};` one `impl Trait for Struct` of forwarding methods per base trait (no `//|`, not deviations). Overloaded interface method uses the ordinal name. Inherited pure virtual (implemented only in a base): the same forwarding method, calling the base's method.
- Data-bearing polymorphic base: struct `X` + trait `X__virtual` with required `base()`/`base_mut()`; derived has first field `base: X` and `impl X__virtual`; pointers are `*mut dyn X__virtual`; non-virtual members via `base()`; `static_cast` is `as *mut Derived` + SAFETY; `dynamic_cast` is `as_any`/`as_any_mut` only where upstream uses it (Q6). A non-virtual member whose body calls a trait method is `impl dyn X__virtual { … }` at its own position; one that only touches fields uses `base()`.

### R4.6 Templates → classes-ctors.md
- `template<typename T>`→`<T>`; `size_t N`→`<const N: usize>`; const-generic defaults on class templates only (function templates: spell default at call sites). Class template members: `impl<T> Name<T>`. Never instantiate per type.
- Add only bounds rustc needs; numeric templates use `shim::CInt` (`x.cast::<u32>()`, `wrapping_add`); `make_unsigned_t<T>` → `<T as shim::CInt>::Unsigned`.
- Functor templates → generic struct with `operator_call`. SFINAE/`enable_if` dropped; `decltype(&T::c_str)` → `T: shim::HasCStr`.
- `if constexpr`: plain `if` if not template-dependent; else glue trait with one impl per used instantiation (`// [gap: if constexpr on type]` if open set).
- Non-forwarding variadics (`tr_strbuf`): one tuple param `args: Args` with `Args: <Class>__Args` (+ `<Class>__Arg`); callers of any variadic function pass tuples. Reference/pointer non-type params: marker type + glue trait. Enum-typed non-type param: `const P: U` (underlying integer; uses write `E(P)`). Variable templates: trait with assoc const. `std::apply`: trait for tuple arities ≤16. Generic static data members: `shim::TypeMap`.
- Other variadics: `macro_rules!` of same name if forwarding, tuple generic if storing (`Box<dyn FnMut(Args)>`). Explicit specialisation `fmt::formatter<T>` → `impl fmt::Display` (§5.1). Replaced-library base class → shim trait. `static_assert(is_base_of…)` guarding a cast → trait bound if expressible, else SAFETY note names it. `static_assert` in templates: R4.20.
- Explicit specialisation `template<> struct std::hash<T>`: `pub struct std__hash__T;` with `operator_call(&self, x: &T) -> usize` translated line by line, plus glue `impl std::hash::Hash for T` (no `//|`, not a deviation).

### R4.7 Destructors and RAII → classes-ctors.md
`~X(){…}` → `impl Drop for X`, placed per R4.3; `= default` tagged. Drop order: declaration order unless the destructor body reads a field (directly or through a method on `self`), then reverse fields + `// [gap: drop order]`; a destructor that only calls methods of other objects does not. RAII locals → guard values with `Drop`. Custom-deleter `unique_ptr` → struct with raw pointer + `Drop`. `unique_ptr<T>` → `Option<Box<T>>`. No `Drop` for trivially destructible types.
- Local `unique_ptr` with custom deleter → local guard struct with `Drop`, as for members.

### R4.8 Constructors → classes-ctors.md
`pub fn new…(…) -> Self` in its own `impl`: (1) after `//| {`: `let mut this = Self { <all fields in declaration order> };` values by priority mem-init, default member initialiser, value-init; (2) body uses `this.field`; (3) `this` is the last expression. Delegating ctor: `let mut this = Self::new__N(…);`.
- `= default`/implicit default ctor: `new()` holds the literal + `impl Default { default() -> Self::new() }` (glue).
- Body-less ctors still emitted. Aggregate init without `new()` is a struct literal in field order (omitted trailing: default/zero); `Foo{}` is `Foo::new()` when `new()` exists (D-047c); "upstream default-constructs" definition → classes-ctors.md. `size_t{}`→`0usize`, `std::string{}`/`vector{}`→`Vec::new()`.
- Copy/move ctors `= default`: derive `Clone`; with body: `impl Clone`; `= delete` tagged. Unused template param: `_phantom: PhantomData<T>`. Converting ctors are plain `new…`, called explicitly.
- `this` handed out during construction (D-046): ctors return `Box<Self>` via `Box::into_raw(Box::new(Self{…}))` as `this_ptr`, placeholders for this-dependent fields, statements via `(*this_ptr)` in one `unsafe` + SAFETY, end `unsafe { Box::from_raw(this_ptr) }`; no gap tag (Q3). `make_unique<X>(…)` of such class is `X::new…(…)`. Such a class is used only through its `Box<Self>`; a `shared_ptr` is made from the box (`shim::SharedPtr::from_box`), never by dereferencing it; a base or field of such a class is `Box<Base>`.
- Default member initialiser referring to another member: null placeholder, assign first after construction (`Box<Self>` if must not move). Throwing mem-initialiser: not translatable (R4.24).

### R4.9 Copy and move → classes-ctors.md
Copy: `.clone()`. By-value param: caller passes `x.clone()` if it keeps `x`. `std::move(x)` on field/through reference: `std::mem::take(&mut x)`; on local/by-value param: `x`; on temporary: drop it; use-after-move after plain `x`: switch to `take` + `compile` deviation; `forward<T>(x)`→`x`. User copy assignment: `clone_from` in `impl Clone`. User move ctor/assignment: `new_move(other: &mut Self)` / `operator_move_assign`, called explicitly (`// [gap: implicit move]` if hidden). Move-only classes derive nothing. `swap`→`mem::swap`, `exchange`→`mem::replace`. Moved-from reuse only via `take`. `const` is dropped (const locals are non-`mut`).

### R4.10 `auto`, locals, control flow → control-types.md
- `auto const x = e;`→`let x = e;`; non-const→`let mut x = e;`. Uninitialised `T x;`→`let mut x: T = <typed zero>` (`mem::zeroed()` + SAFETY for arrays/structs). Structured binding→`let (a, b) = f();`.
- `if (init; cond)`→`{ let …; if cond {…} }` (outer `}` after the chain's `//| }`). Bare condition declaration `if (T x = e)` → `{ let x = e; if <truth of x> {…} else {…} }`, truth per R4.10.
- `for (init; cond; inc)`→`{ init; while cond { body; inc } }`; with `continue`: body in `'cont: { … }` (`continue`→`break 'cont`), labels unique per function.
- range-for: `iter()`/`iter_mut()`/`iter().copied()`; map `(k, v)`; translated container classes get glue `iter()`/`iter_mut()`.
- `do…while(c)`→`loop { body; if !(c) { break; } }`; `for(;;)`→`loop`; `(void)expr;`→`let _ = expr;` (D-047d); `while ((c = f()) != X)`→`while { c = f(); c != X } {…}` (D-042).
- `switch`: no fallthrough→`match` (labels patterns, empty groups `|`, trailing `break` dropped, `default`→`_`, mid-body `break`→`break 'sw;` inside `'sw: { match … }`). With fallthrough: flag form `let __c = match … {…}; 'sw: { if __c <= k {…} … }` (index = position in case list; `break`→`break 'sw`). → control-types.md for the example. Case labels that are newtype enumerators: `case E::A:` is the pattern `E::A` (associated const), arms in the enum's own form, no integer conversion.
- `goto L` forward: `break 'L;` from a labelled block starting at the first statement of the innermost block holding both and ending before the label; backward: `// [gap: backward goto]`.
- Ternary→`if/else`; comma→statements; `if ((x = f()) != 0)`→`{ x = f(); if x != 0 {…} }` unless used in an `else` chain (`// [gap: assignment in condition]`).
- Truthiness: `!x`→`x == 0`/`x.is_null()`; `if (ptr)`→`!ptr.is_null()`; `if (opt)`→`opt.is_some()`; `tr_error`→`error.operator_bool()`; int→`n != 0`. Bitwise ops same (`~`→`!`). `ASSERT_NE(p, nullptr)` on `Option`→`ASSERT_TRUE!(p.is_some())`. `[[maybe_unused]] auto const v`→`let v`. Macros R4.22, lambdas R4.16.
- Continue-wrap with a plain `break` in the body: the loop gets a label, `'loop_k: while cond { 'cont: { … break 'loop_k; … break 'cont; … } inc }` (labels unique per function).
- `else if (init; cond)` → `else { init; if cond {…} … }`; the extra `}` goes after the chain's last `//| }`.

### R4.11 optional, pair, tuple, variant → control-types.md
`optional<T>`→`Option<T>`; `nullopt`/`return {}`→`None`; `return v`→`Some(v)`; `has_value`/`if (opt)`→`is_some()`; `*opt`→`unwrap()` or `as_ref()/as_mut().unwrap()`; `opt->m`→`opt.as_ref().unwrap().m`; `value_or`→`unwrap_or`; `emplace`/`=`→`Some(…)`; `reset`→`None`. `pair/tuple`→tuples (`.first`→`.0`, `get<N>`→`.N`, `tie(a,b)=f()`→`(a,b)=f()`); `monostate`→`()`; `nullptr_t`→`shim::nullptr_t`.
`std::variant` → one `pub enum` per distinct variant type (alias name, else `<Owner>__<field>`), alternatives `Alt0(T0)`…, `fn index(&self)`; emplace/assign→`V::AltI(x)`; `get_if`→`match`; `holds_alternative`→`matches!`; `visit`→owner's visitor glue trait. `tr_variant` ctor/assign overloads from `variant.h` `operator=` set. Table → control-types.md.
- Enum → `tr_variant` conversion impl (`impl tr_variant__Val for E`) is rule-mandated glue, not a gap. A lambda passed to `tr_variant::visit` is a local struct implementing the visitor trait (variant.rs form).

### R4.12 Default arguments → control-types.md
Parameter kept; every call site passes the argument explicitly, copying the default expression (`bf.set(idx)`→`bf.set(idx, true)`; omitted `tr_error*`→`None`). Same for templates and ctors.

### R4.13 Pointers, references, `const` → control-types.md
First matching row wins:
1. `T&`/`T const&`→`&mut T`/`&T`; `T&&` param→`T` (except move ctor/assignment, R4.9).
2. Param `T*` compared to `nullptr` (not inside `TR_ASSERT*`), or default `= nullptr`, single object→`Option<&mut T>`/`Option<&T>`; or only forwarded to an `Option<&…>` param→same.
3. Param `T*` only dereferenced/forwarded (never indexed, advanced, stored, compared)→`&mut T`/`&T`. A `T*` passed directly to a C function stays raw (row 6).
4. `T**` out param→`&mut *mut T`.
5. Returned `T*` from `get_if`/`find_if`/`value_if`-style accessors→`Option<&mut T>`/`Option<&T>`; every other returned pointer raw.
6. Any other pointer (indexed/advanced, stored, returned, local, in container, pointer+length)→`*mut T`/`*const T`. `T* const`=`T*`. Function pointers: R4.16.
- Translated callee's Rust signature is authoritative. Pointer+length pairs stay two params (Q4); slices only via `shim::slice_from_raw_parts` (R4.15).
- `const` overload delegating via `const_cast<X*>(this)`: `// [gap: const_cast this]` (list; Phase 4 Miri).
- Raw ops: `p[i]`→`*p.add(i)`, `p+n`→`add`, `p-q`→`offset_from`, `p==nullptr`→`is_null()`, all `unsafe`+SAFETY. Pointer casts→`as *mut T`/`*const T`. `sizeof`→`size_of::<T>()`/`size_of_val`; `alignof`→`align_of`. `T* = nullptr` field: `null_mut()`. Reference fields: R4.2.5. Function-pointer/`std::function` params follow this table (D-047f).
- `const` member taking `&mut` to an element and not using `this` → associated fn without receiver + `compile` deviation (D-047b).
- `mutable` field → `Cell<T>` (Copy scalars) or `RefCell<T>`; `&self` methods use `get/set/borrow_mut`; never cast `&self` to `*mut`; DEV `compile`.
- Local `T&` alias to a field or element whose owner is mutated in between: use the place expression at each use (`self.x`, `v[i]`), never a copy; raw pointer + DEV `compile` only when the owner is `&mut`-borrowed in between.

### R4.14 Smart pointers → control-types.md
`unique_ptr<T>`→`Option<Box<T>>` (`dyn` for interfaces); `make_unique`→`Some(Box::new(T::new…(args)))`; `.get()`→`as_deref_mut().map_or(null_mut(), |r| r as *mut T)`; `*up`/`->`→`as_ref()/as_mut().unwrap()`; `reset`/`= nullptr`→`None`; custom deleter R4.7 (`shared_ptr<T>` with a deleter → `shim::SharedPtr<T>` built with the deleter as a closure). `shared_ptr`→`shim::SharedPtr<T>`; `make_shared`→`shim::make_shared(…)` (`make_shared_esft` for `enable_shared_from_this`); `weak_ptr`→`shim::WeakPtr<T>`; `enable_shared_from_this`→field `weak_this`, `shared_from_this()`=`self.weak_this.lock()`; `new T`/`delete p`→`Box::into_raw(Box::new(…))`/`drop(Box::from_raw(p))` + SAFETY.

### R4.15 Strings and containers → strings-containers.md
Strings are bytes: `std::string`→`Vec<u8>`; `string_view`→`&[u8]` (stored: `&'static [u8]` if it refers to a literal or static, else `*const [u8]` read as `unsafe { &*p }` with one SAFETY line per function); `span<T>`→`&mut [T]`/`&[T]`; `"lit"`→`b"lit"`; `"lit"sv`→`sv!("lit")`; `"lit"s`→`b"lit".to_vec()`; C string literal→`c"x".as_ptr()`; slice from pointer+length→`shim::slice_from_raw_parts[_mut]` only; `string_view{c_str}`→`shim::cstr_to_sv`; `.c_str()`→`shim::c_str(&s)`; `npos`→`usize::MAX`; `a + b`→`[a, b].concat()`; `wstring` not translated (R4.27). OOB index panics. `vector/array/deque/list/map/set/unordered_*`→`Vec/[T;N]/VecDeque/LinkedList/BTreeMap/BTreeSet/HashMap+HashSet` (unordered iteration reliance: `// [gap: unordered iteration order]`); Vec/array iterators are `usize` positions (`end()`==`len()`); `<random>`→`shim::random`, `from_chars`→`shim::from_chars_int`, `locale`→`shim::locale`; `std::sort`→`sort_unstable_by`, `stable_sort`→`sort_by`; `min/max` C++ NaN/tie semantics; `ostringstream`→`Vec<u8>`+`bwrite!`; `memcmp/memcpy/strlen`→`libc::`. Algorithm/container call not listed: `// [gap: stl <name>]`. Full STL table → strings-containers.md.
- Output iterators: a template parameter used as an output iterator → generic `<O: shim::OutputIt<T>>`; `std::back_inserter(c)` → `shim::back_inserter(&mut c)`; `std::copy_n(src, n, out)` → `shim::copy_n(src, n, out)`; `std::copy(first, last, out)` → `shim::copy(slice, out)`; `std::transform(first, last, out, f)` → `shim::transform(slice, out, f)`; each returns the advanced iterator; raw `T*` destinations implement `OutputIt` by advancing.
- Free `std::begin/end/size/empty/data` on a translated class → its members (`x.begin()`, `x.size()`, `x.empty()`); `std::equal` over two translated ranges → `a.iter().eq(b.iter())`.
- Adjacent string literals `"a" "b"` → one literal (`b"ab"` / `sv!("ab")`) on the statement's Rust line; a `"…"sv` literal containing `\xNN` ≥ 0x80 → byte literal `b"…"` with the same escapes; `std::copy` into a `std::array` → `arr[i..j].copy_from_slice(src)`.
- Position from a translated map's `find()`: `iter->first` / `iter->second` → `m.entry_at(iter).0` / `.1` (`entry_at`/`entry_at_mut` are glue on `tr_variant::Map`, added once in variant.rs).
- `std::none_of/any_of/all_of` → `!iter().any()` / `iter().any()` / `iter().all()`; `s.replace(pos, n, t)` → `s.splice(pos..pos + n, t.iter().copied())`; `std::clamp(v, lo, hi)` → `if v < lo { lo } else if hi < v { hi } else { v }` (C++ order); `std::log2` → `f64::log2`; `std::lround` → `x.round() as i64`; `std::async(std::launch::async, f)` → `shim::async_launch(f)` returning `shim::AsyncFuture<T>`; `.get()` → `.get()` (joins, returns the value); a dropped unjoined future joins on drop (D-058); `std::initializer_list<T>` param → `&[T]`.
- A static member that takes an iterator (`usize` position) also takes its container: `fn f(c: &Container, it: usize)`; callers pass `self`. Use the mapped form where one exists (`find`, `lower_bound`, `equal_range`, `remove_if`, `sort`, `list`→`LinkedList`); no gap tag.
- A literal passed to a generic `T` whose `std::size` is taken keeps its NUL (`b"Hello!\0"`); a generic contiguous-container parameter is `T: AsRef<[u8]>`.
- `map.emplace(k, v)` does not overwrite: `if !m.contains_key(&k) { m.insert(k, v); }`; `std::stack` → `Vec` (`push`/`pop`/`last`); `erase(iterator)` reads the key and calls `remove(&key)`.

### R4.16 Callbacks, `void*` user data, lambdas, `std::function` → callbacks-statics.md
- Function pointer types → `pub type X = Option<fn(…) -> R>` (calls `(cb.unwrap())(…)`); passed to C: `Option<unsafe extern "C" fn(…)>`.
- `void* user_data` stays `*mut c_void`; cast back with `as *mut T`; no closure conversion (Phase 6).
- `std::function<R(A…)>`→`Box<dyn FnMut(A…) -> R>`; nullable→`Option<Box<…>>` called `(self.cb.as_mut().unwrap())()`; `const&`→`&mut dyn FnMut`; copies: `// [gap: std::function copy]`. A `std::function` moved out and invoked once: `Box<dyn FnOnce(A…) -> R>`.
- Lambdas→closures (`[&]/[this]` non-`move`; `[=]/[x]/[x=move(y)]` `move`); cross-thread captures `shim::AssertSend`; captureless lambda to C→nested `unsafe extern "C" fn`.
- Conflicting by-reference captures (D-040, D-047h): `move` closure over raw pointers `let x__p: *mut T = &mut x;`, use `unsafe { *x__p }` with `// SAFETY: <local> outlives every call of the closure, as in upstream`; rule-mandated.
- `std::function` member called from const member: caller takes `&mut self` + `compile` deviation. `bind`/`mem_fn`: equivalent closure. Trampolines: §6.3.
- Mutating a container while iterating through a raw pointer: index loop re-reading through the pointer each step (`let mut i = 0; while i < (*p).len() { …; i += 1 }`), no reference live across the mutation; `compile` deviation. Never hold an `iter_mut()` across a call through the same pointer.

### R4.17 Static and global state → callbacks-statics.md
Literal/const-evaluable namespace constants→`pub const NAME: T`; `static constexpr` member→associated const in own `impl`; non-const-evaluable constants, mutable globals, static members, function-local statics→`static NAME: shim::Global<T> = shim::Global::new(|| init);` accessed `unsafe { NAME.get() }` + SAFETY (static data member is `Class__NAME`; generic ones `shim::TypeMap`); atomics→`static AtomicUsize` (R4.19); `once_flag`/`call_once`→`std::sync::Once`; static member function→associated fn; out-of-line static member in another module: emitted at definition, declaration tagged `[no-equivalent: static member; definition in <file>]`. `static thread_local` → `thread_local! { static NAME: RefCell<T> = … }` read with `NAME.with(|x| …)`; never `shim::Global`.

### R4.18 Integer conversions and overflow → integers-concurrency.md
Mechanical, independent of whether the case can occur.
1. Promote `bool char u8 i8 u16 i16` to `i32` (`(x as i32)`); `u32` stays.
2. Usual arithmetic conversions: equal→none; same signedness→wider; unsigned at least as wide as signed→unsigned; else signed. Cast both operands with `as` to the common type; literals adapt.
3. Operators: unsigned `+ - *`, unary `-`, `++/--`, `+= -= *=`→`wrapping_*` (`x = x.wrapping_add(y as T)`); signed arithmetic, `/`, `%`, shifts, bitwise→plain (overflow/zero panics); `~`→`!`.
4. Narrow types: compute in `i32`, convert back with `as`. Not for enumerator values (R4.23 form).
5. Conversions (`static_cast`, C casts, implicit): `x as T` everywhere types differ, incl. implicit widening, args, return, indexes (`v[i as usize]`); `bool` from int `x != 0`, int from `bool` `b as usize`; float→int `as`; `numeric_limits<T>::max()`→`T::MAX`. For a newtype `E(pub U)`: `numeric_limits<E>::max()`→`E(U::MAX)`, `min()`→`E(U::MIN)`.
6. Literals: suffix only when nothing to infer (`U`→`u32`, `UL/ULL`→`u64`, `L/LL`→`i64`, `f`→`f32`). Worked lines → integers-concurrency.md.

### R4.19 Mutexes, atomics, threads, chrono → integers-concurrency.md
`mutex`→`shim::Mutex`, guards (`unique_lock`/`lock_guard`/`scoped_lock`)→`let lock = m.lock();`; `recursive_mutex`→`shim::RecursiveMutex`/`RecursiveGuard`; `shared_mutex`→`shim::SharedMutex` (`lock_shared()`, `lock()`, `shim::lock_all`); `condition_variable`→`shim::Condvar` (`condition_variable_any`→`shim::CondvarAny`; C-callback locks use `lock_raw`/`unlock_raw`; `packaged_task`→`shim::Promise` plus a spawned thread); `atomic<T>`→`Atomic*` with `Ordering::SeqCst` everywhere; `thread`→`std::thread` (`join().unwrap()`; a default-constructed `thread`/`thread::id` member is `Option<…>`, `None` = default, DEV `compile`); `sleep_for`→`shim::sleep_for`; `promise/future`→`shim::Promise/Future`; `once_flag`→R4.17; cross-thread raw-pointer captures→`shim::AssertSend`. chrono: shim duration types (`milliseconds(100)`), `duration_cast`→`shim::duration_cast::<To>`, widening `milliseconds::from(d)`, clocks `shim::system_clock/steady_clock`, `time(nullptr)`→`shim::time_now()`; `duration<double>`: `// [gap: chrono duration<double>]`. Thread body: `*mut Self` (or `shim::AssertSend` of it), never `&mut Self`, and no `&mut` to the whole object; the spawner writes its fields before `spawn`.

### R4.20 `constexpr`, `static_assert`, `TR_CONSTEXPR*` → integers-concurrency.md
`constexpr` variable→`const` if Rust can evaluate, else `Global<T>` (R4.17); local with a literal initialiser→`const` item, else `let`. `constexpr` function→plain `fn`, `const fn` only when called from `static_assert`/const initialiser (rule-mandated) or later `compile` deviation. `TR_CONSTEXPR20/23` dropped (definitions tagged `[no-equivalent: C++ language-version macro]`). `static_assert`→`const _: () = assert!(…);` if evaluable, else `[no-equivalent: static_assert]` (also non-evaluable chrono-duration asserts). `consteval`/`constinit`=`constexpr`.

### R4.21 Operators → operators-macros-enums.md
Operators are inherent methods named `operator_eq ne lt gt le ge`, `operator_call`, `operator_index`, `operator_assign`, `operator_add sub mul div rem`, `…_assign`, `operator_bitor bitand bitxor bitnot`, `operator_shl shr`, `operator_deref`, `operator_arrow`, `operator_bool`, conversion `operator_<type>` (drop `std::`, `basic_`, template args), plus ordinals (§2.2). Add glue trait impls (`PartialEq`, `PartialOrd`/`Ord`, `Hash`, one per overload type) right after only where Rust needs them; no `//|`, not deviations. `ostream <<`→`impl fmt::Display`. Use `a.operator_eq(&b)` or `a == b` with glue.

### R4.22 Macros → operators-macros-enums.md
Macros → `macro_rules!` of same name at the last `#define` line; `#[macro_export]` for header macros; `__FILE__`/`__LINE__`→`file!()`/`line!()`, `#x`→`stringify!`. `TR_ASSERT(_MSG)`→same-name macros active under `cfg(debug_assertions)`; `assert(x)`→`debug_assert!(x)`; `std::cerr <<`→`beprint!`; `tr_logAdd*`→same-name macros; `_(a)`→`__!(a)`; `tr_ngettext`→macro; `TR_IF_WIN32`→else branch; object-like value macros→`pub const`; system-header function-like macros→library function or `shim::sys` (D-039). NDEBUG/assert-config conditionals: translate both branches under `#[cfg(debug_assertions)]`/`not(...)`. Table → operators-macros-enums.md.
- String value macro `#define NAME "text"` → `pub const NAME: &[u8] = b"text";`; concatenation with other string macros: one literal, or `[A, B].concat()` at the use.

### R4.23 Enums (D-029: newtypes) → operators-macros-enums.md
Named enum (scoped or not)→`#[repr(transparent)] #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)] pub struct E(pub U);` (`U` underlying, `i32` default; nested `Outer__E`). Scoped enumerators→associated consts (implicit value is previous `+ 1`, written as addition); unscoped→module-level consts. `static_cast<int>(e)`→`e.0 as T`, `static_cast<E>(n)`→`E(n as U)`. `match` over an enum without `default:` gets `_ => {}`. Anonymous enums→module `pub const`s of the underlying type (or the aliased integer type, else `i32`), no newtype. Newtype goes after `//| };`; enumerator consts after their lines. Enum forward declarations tagged.
- Each enumerator const goes right after its own `//|` line, in its own `impl E { … }` block (scoped) or as a module const (unscoped).

### R4.24 Errors and exceptions → operators-macros-enums.md
`tr_error*` param→`Option<&mut tr_error>` (`as_deref_mut()` to pass on; locals `tr_error::new()`, `Some(&mut error)`). Functions return `bool`/`optional`/sentinels as upstream; no `Result` (Phase 6). Two upstream `catch` sites (`utils.cc:96,117`): guarded call→Result/Option-returning Rust call, catch body as failure branch. Other throwing library calls panic; never catch panics. `errno`→`shim::errno()`/`set_errno`; `strerror`→`libc::strerror`. Exit-time-effect globals that never drop: `platform` deviation. OOB and `.at()` panic.

### R4.25 Variadics, printf → operators-macros-enums.md
`snprintf vsnprintf fprintf printf sscanf`→`libc::` with `CString` args, or `format!` for literal formats with simple `%s %d %zu`; else `// [gap: printf-family]`.

### R4.26 `#include` → preprocessor.md
Project header→`use crate::<x_>::*;`; test headers→`use super::test_fixtures::*;`; C++ std header→tag; replaced-library header→tag + `use crate::shim::…;`; kept C library header→`use tr_<lib>_sys::*;` once per crate per file (repeat: `[no-equivalent: already imported]`); libc/POSIX header→`use libc;` once per file, uses written `libc::name`; other C std headers→tag (first one used via `libc` gets `use libc;`, D-047e); `<cfloat> <climits> <arpa/inet.h> <netinet/in.h>`→`use libc;`; Windows/Apple headers: inactive (R4.27). Extra `use` after first `#include` of the section. Cross-module declarations re-exported at the declaration line (`pub use crate::<mod>::<name>;`; D-037; out-of-scope: `[no-equivalent: declaration; definition out of scope (<file>)]`; never defined: `[no-equivalent: declaration never defined upstream]`). Same-name module/struct: callers add `use crate::tr_strbuf::tr_strbuf;`.
- A later include that would emit an already-emitted `use` (second libc header, repeated project header) → `[no-equivalent: already imported]`; a C header line followed by `use libc;` needs no tag.
- Member declared in a header, defined in another module's `.cc`: its `impl <Class> { … }` sits in the defining module at its `.cc` position; the header declaration is tagged `[no-equivalent: member; definition in <file>]`; no `pub use`.

### R4.27 `#ifdef` and platform → preprocessor.md
Target Linux glibc x86_64/arm64, OpenSSL, vendored libs (D-002, D-010). Translate only the active branch per `docs/config-macros.md`; keep all inactive lines and directives as `//|`; directives tagged `[no-equivalent: preprocessor directive]` (or only the block tag on the opening directive: `out-of-scope platform` for `_WIN32 __APPLE__ __ANDROID__` BSDs `__sun`, `inactive configuration (<macro>)` for feature macros). Build-mode macros (`NDEBUG`, `TR_ENABLE_ASSERTS`, `TR_FORCE_ASSERTIONS`): R4.22. `__cplusplus` tests pick C++20. Unknown macro: `// [gap: unknown configuration macro <name>]`, treat undefined. Linux-only calls via `libc::`. Oracle has `NDEBUG`: a Rust test failing only on `TR_ASSERT` is classified `assertion-only` and investigated.

### R4.28 Forward declarations, `extern`, `typedef`, misc → preprocessor.md
Forward declarations and `extern "C"` declaration blocks tagged `[no-equivalent: forward declaration]`; `typedef struct {…} n;`→struct `n`; friend tagged (§2.3); `extern "C"` definitions C calls→`#[no_mangle] pub extern "C" fn`; `#pragma`→`[no-equivalent: #pragma]` (`#pragma once` is the include-guard tag).

---

## 5. Replaced C++ libraries → libraries.md
Only C++-only libraries are replaced. Each use site gets a `DEVIATIONS.md` entry, category `replaced-library`, and `// [deviation: <id>]` above the Rust. File streams (`ofstream`→`File::create`/`OpenOptions`, `ifstream`→`File` + `BufReader`, `getline`→`read_until(b'\n', …)`) are replaced-library use sites like any other.

### 5.1 fmt
Byte-string args wrapped `shim::B(&x)` (lossless, D-031); a C++ `char` value (`{}`, `{:c}`) is `shim::B(&[c])` (one-byte slice; never `c as char`, wrong for 0x80..0xFF). `fmt::format`→`bformat!` (`Vec<u8>`); `fmt::runtime` + named args→`shim::fmt_runtime`; positional → `shim::fmt_runtime(&s, &[&a as &dyn Display, …])`; `fmt::print`→`beprint!`/`bprint!` (C stdio, D-045); `format_to`→`bwrite!`; `format_to_n`→`shim::format_to_n` (+ `FormatToNResult`); `formatter<T>`→`impl fmt::Display`; `to_string`→`bformat!("{}", x)`. Spec mapping (`{:s}{:d}`→`{}`, `{:f}`→`{:.6}`, float `{}`→`shim::fmt_float`, `#o`→`shim::fmt_alt_octal`, `L`→`shim::fmt_locale_*`, chrono→`shim::fmt_strftime`/`fmt_chrono`): table → libraries.md. Log known differences (float `{}`, `#o`, locale `L`) once per file in the deviation reason; `{:s}` on non-string: `// [gap: fmt spec]`.

### 5.2 small
`small::vector`/`max_size_vector`→`Vec` (assert max only where upstream does); `map`/`max_size_map`→`BTreeMap`; `set`→`BTreeSet`; `unordered_map/set`→`shim::small::UnorderedMap/UnorderedSet` (insertion-ordered). Each use a deviation.

### 5.3 rapidjson → `shim::rapidjson`
Only `variant-json.cc`; handler class translated normally. `Reader::parse(stream, &mut handler, ParseFlags::StopWhenDone)`; `Writer`/`PrettyWriter` byte-exact (4-space indent). Shim API authoritative; deviation per use.

### 5.4 sigslot / observable
`observable.h` is translated like any file (`SimpleObservable<Args>` tuple generic R4.6, `ObserverTag` `Drop` guard R4.7, `small::map`→`BTreeMap`). A sigslot include (none expected) → hand-written `shim::sigslot` (`signal`, `connect`, `emit`).

### 5.5 fast_float, utfcpp, wide-integer
`fast_float::from_chars`→`shim::from_chars_f64`; `utf8::unchecked::replace_invalid`→`shim::utf8_replace_invalid`; `uintwide_t`/`powm`→`shim::wide::{UintWide, powm}`. Deviation per use.

### 5.6 googletest
See §9.

---

## 6. FFI → ffi-unsafe.md
### 6.1 Who declares `extern "C"`
Only `tr-<lib>-sys` crates (D-008; 12 crates, Q9) contain `extern "C" { }` declarations (crate name with underscores in Rust). Rust fns with C ABI (callbacks) and the `libc` crate are allowed in translated crates.
### 6.2 Calling C
Kept C header include→`use tr_<lib>_sys::*;`; C names unchanged. Every C call in `unsafe` + SAFETY. C handles raw pointers, freed by `Drop` guards (R4.7). Strings to C: `shim::c_str(&s).as_ptr()`; from C: `shim::cstr_to_sv(p)`. C structs: raw pointers / `mem::zeroed()`. C errors tested as upstream. Only OpenSSL backend translated (`tr_openssl_sys`). System-header items missing from `libc`→hand-written `shim::sys` (`use crate::shim::sys::*;`, D-039).
### 6.3 libevent callback trampolines
Static member callback→associated `pub unsafe extern "C" fn` in its own `impl` (C types from bindgen, `vself as *mut T`); pass `Some(T::onX)` and `self as *mut Self as *mut c_void` (or `this_ptr`); callback lambda→nested `unsafe extern "C" fn`; `std::function` helpers: R4.16; curl/libutp/DHT callbacks same pattern. Example → ffi-unsafe.md.

---

## 7. `unsafe` policy → ffi-unsafe.md
`unsafe` allowed through Phase 5 for: sys/libc calls, raw-pointer deref/index/advance, `Global` access/`static mut`/union fields, `transmute`/`zeroed`, stored mediator/session pointers, `unsafe impl Send/Sync`/`AssertSend`, `unsafe extern "C" fn` trampolines. Everything else is safe; if the borrow checker rejects a faithful safe form, use raw pointers (R4.13) + `compile` deviation. Every `unsafe` block/fn/impl/extern fn is preceded by exactly one line `// SAFETY: <one sentence: why>` (why, not what; never on a `//|`/`//@` line). `scripts/count-unsafe.sh` counts `unsafe` vs `SAFETY:` outside `shim/` and `*-sys`; a mismatch fails CI; `unsafe` in a macro counts once per macro definition and the macro carries the note. Order: deviation tag, `// SAFETY:`, then the code line holding `unsafe`; an `unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY above it.

---

## 8. `DEVIATIONS.md` → bugs-deviations.md
Append-only; fix by `CORRECTION <id> | …` or `WITHDRAWN <id> | <reason>` (then remove the tag). Record every non-direct translation (library replacement, compile fix, test fix, platform resolution); never rule-mandated items (glue impls, `Default`, rule-named shim calls, struct relocation). Entry: `DEV <id> | <rs path> | <line> | <category> | <upstream file>:<line> | <reason>`; `<id>`=`<module>.<NNN>`; category exactly `compile | test | replaced-library | platform` (`test` never a weakened assertion); reason one sentence; code carries `// [deviation: <id>]` directly above. A replaced-library use always gets a DEV entry; a gap tag only where no mapping exists (not exclusive). Order above the code: deviation tag, `// SAFETY:`, the `unsafe` line (§7). Category definitions → bugs-deviations.md.

---

## 9. Tests (gtest to Rust) → tests-gtest.md
Tests go in `crates/<crate>/src/tests/<name>.rs` (`#[cfg(test)]`, D-012), same line format, translated by a different agent than the module's translator.
### 9.1 Macros
`TEST!(Suite, name, { body });`; `TEST_F!(Fixture, name, |this| { body });`; `TEST_P!`+`INSTANTIATE_TEST_SUITE_P!` (§9.4); `GTEST_SKIP!()`/`GTEST_SKIP!(; msg)` (returns, counts passed); `ADD_FAILURE!(; msg)`; `let _trace = SCOPED_TRACE!(name);`; `shim::gtest::TempDir()`; `shim::gtest::current_test_info()`. The macro opens after the `//| {` and closes `});` after `//| }`. Disabled tests (D-038): translated, `TEST!(#[ignore] Suite, DISABLED_name, {…});`. Instantiations of a disabled `TEST_P` carry `#[ignore]`; `EXPECT_*` on a helper thread is recorded for the test thread to assert after join (body unchanged). Mixed-width `EXPECT_EQ`: cast narrower with `as`. Soft-guarded raw reads (D-047g): translated as upstream with SAFETY, logged as `ub-memory` / `faithful behaviour`. Names: `<Suite>_<name>`; parameterised `<Prefix>_<Suite>_<name>_<index>`.
### 9.2 Assertions
`EXPECT_*` records and continues, `ASSERT_*` records and `return`s from the enclosing fn/closure; the runner panics once at the end with all failures. Macros `EXPECT_/ASSERT_` `TRUE FALSE EQ NE LT LE GT GE`, `EXPECT_STREQ!`, `EXPECT_DOUBLE_EQ!`, `EXPECT_NEAR!` (operands `as f64`). Streamed message: `EXPECT_TRUE!(cond; a, b)`. `EXPECT_THAT`/matchers/`EXPECT_THROW`/`EXPECT_DEATH`/gmock unused: `// [gap: gtest <name>]`. C++ `assert` in tests→`debug_assert!`.
### 9.3 Fixtures
Struct implementing `shim::gtest::Fixture` (`__new`, `SetUpTestSuite`, `SetUp`, `TearDown`). Inheritance is composition with first field `base` (`this.base.SetUp()`; inherited members via `this.base.x`); test-only classes likewise; `using X = TestWithParam<T>` is struct `X { param: T }`; `using MoveTest = SessionTest;`→`pub type`. Order: `SetUpTestSuite` once, `__new`, `SetUp`, body, `TearDown`, drop (panics still run `TearDown`).
### 9.4 Parameterised tests
Fixture has `param: T` and `WithParam<T>`; `TEST_P!(Suite, name, |this| {…})`; `INSTANTIATE_TEST_SUITE_P!(Prefix, Suite, [all TEST_P names in file order], [values…]);` (≤128 values, indexes in names, name generators ignored, placed where it is in the file).
### 9.5 Locale and environment
Tests call variadics in tuple form (R4.6). `*end()` of a literal expecting `'\0'`: NUL-terminated literal, trimmed view (`test` deviation). `GTEST_SKIP` for a missing locale translated literally.
### 9.6 Assets
Never copied; `shim::gtest::LIBTRANSMISSION_TEST_ASSETS_DIR` / `UTILS_TEST_ASSETS_DIR` point into `upstream/tests/…/assets`; literal concatenation→`format!("{}/x.torrent", …)`; writing into assets: `[gap:]`.
### 9.7 Example
§10.3.

---

## 10. Worked example: `error.h`, `error.cc`, `error-test.cc` → worked-example.md
Exact shape expected by the line checker and reviewers: `crates/libtransmission/src/error.rs` and `tests/error_test.rs`. Nothing normative beyond the rules above.

---

## 11. Shim contract → shim.md
Hand-written support in `crates/libtransmission/src/shim/` (`pub mod shim;`), not translated code (no line format/ledger), written by the Dependencies/FFI session; translators only call it; additions via the orchestrator (§13). Required name groups (full list → shim.md): Numbers (`CInt`), Strings/bytes, Formatting, Globals (`Global`, `TypeMap`), Smart pointers, Concurrency, Time, System (`errno`, `random`), `sys` (D-039), Containers (`small`), Libraries (`rapidjson`, `from_chars_f64`, `utf8_replace_invalid`, `wide`, optional `sigslot`), Tests (`gtest`).

---

## 12. Resolved questions and open items → history.md
Q1 block tags allowed, optional (D-028). Q2 bytes kept, `B`/`bformat!` (D-031). Q3 `this` escaping: R4.8 (D-046). Q4 pointer+length kept raw; slices via `shim::slice_from_raw_parts`. Q5 `std::function` copies/`Send`: rule kept. Q6 downcasts: R4.5 form. Q7 struct at class end confirmed. Q8 `docs/config-macros.md` (D-032). Q9 12 `tr-*-sys` crates. Q10 tests run in C locale; `shim::fmt_locale_*` follow `tr_locale_set_global`. Q11 drop order rule kept. Q12 `OVERLOADS.tsv`/`count-unsafe.sh` exist (OVERLOADS must include template-arg overloads). Q13 `const fn` per R4.20. Q14 `std::sort` rule kept. Q15 `TEST_P` registry confirmed. Q16 no `static mut`; `Global<T>`.
Open for Phase 2: Q5/Q6 first real cases; `const_cast` this sites (Miri); `OVERLOADS.tsv` template-arg fix; `Box<Self>` retag (Miri); `TR_ASSERT` active in Rust tests but compiled out in oracle (classify `assertion-only`).

---

## 13. Change control
Only the orchestrator changes the rulebook, as a new numbered version with a dated entry in `docs/rulebook/history.md`; affected `LEDGER.csv` rows are marked for re-translation if an output-changing rule is revised. Workers never edit `RULEBOOK.md`: they tag the gap (`// [gap: …]`), use the closest mapping, and report it. Added mappings for uncovered constructs do not invalidate existing translations.
