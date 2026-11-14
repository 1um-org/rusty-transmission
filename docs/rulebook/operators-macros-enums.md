# operators-macros-enums.md

Rule IDs detailed here: R4.21 R4.22 R4.23 R4.24 R4.25. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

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


## 1.3 additions (D-056)

**Item 15 (R4.22): string value macros.** `#define NAME "text"` → `pub const NAME: &[u8] = b"text";`. A use that concatenates string macros: one literal when all are literals, else `[A, B].concat()` at the use site. Verify `TR_NAME` in makemeta.

**Item 18 (R4.23): enumerator placement.** Each enumerator const goes right after its own `//|` line, in its own `impl E { … }` block (scoped) or as a module const (unscoped):
```rust
//| A = 0,
impl Kind { pub const A: Kind = Kind(0); }
//| B,
impl Kind { pub const B: Kind = Kind(1); }
```

## 1.4 additions (D-064)

**Item 24 (R4.20): local `constexpr`.** A local `constexpr` with a literal initialiser is a `const` item; otherwise it is a `let`.
```rust
const BLOCK_SIZE: usize = 4096;        // local constexpr, literal
let limit = compute_limit();           // local constexpr, computed: let
```

**Item 30 (R4.20): static_assert over chrono durations.** A non-evaluable `static_assert` (for example over chrono durations) stays `[no-equivalent: static_assert]`. The shared_ptr deleter form is in classes-ctors.md.
