# names.md

Rule IDs detailed here: §2.1 §2.2 §2.3 §2.4. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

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


## 1.3 additions (D-056)

**Item 11 (§2.3): every top-level namespace is flattened.** Not only project namespaces. `JsonRpc::Error::Code` → `Error::Code`; `JsonRpc::Version` → `Version`. Nested named namespaces (`evhelpers`, `detail`) stay `pub mod`. Dropped-qualifier lines are tagged as in §1.1.
