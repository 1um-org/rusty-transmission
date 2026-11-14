# control-types.md

Rule IDs detailed here: R4.10 R4.11 R4.12 R4.13 R4.14. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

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


## 1.3 additions (D-056)

**Item 5 (R4.10): continue-wrap with a plain `break`.** Rust rejects an unlabelled `break` inside a labelled block. When the loop body has a plain `break` and needs a continue-wrap, the loop takes a label and the body's `break` becomes `break 'loop_k`. Labels are unique per function.
```rust
// C++: for (; i < n; ++i) { if (a) continue; if (b) break; use(i); }
'loop_1: while i < n {
    'cont: {
        if a { break 'cont; }
        if b { break 'loop_1; }
        use_(i);
    }
    i += 1;
}
```

**Item 6 (R4.10): `else if` with init.** `else if (init; cond)` → `else { init; if cond {…} … }`. The extra `}` goes after the chain's last `//| }`.
```rust
// C++: if (a) { A } else if (int k = f(); k > 0) { B } else { C }
if a {
    A
} else {
    let k = f();
    if k > 0 {
        B
    } else {
        C
    }
}
```

**Item 13 (R4.11): variant glue and visitors (tags only).** The enum → `tr_variant` conversion impl (`impl tr_variant__Val for E`, variant.rs:554) is rule-mandated glue, not a gap. A lambda passed to `tr_variant::visit` is a local struct implementing the visitor trait (variant.rs form), not a closure.

## 1.4 additions (D-064)

**Item 11 (R4.10): bare condition declaration.** `if (T x = e) {…} else {…}` is `{ let x = e; if <truth of x> {…} else {…} }`, truth per R4.10, as for the init form.
```rust
{ let p = find(k); if !p.is_null() { /* … */ } else { /* … */ } }   // if (auto p = find(k))
```

**Item 21 (R4.13): C-facing pointer.** A `T*` parameter passed directly to a C function (libc, libevent, `*_sys`) stays raw (row 6), because it addresses an array.
```rust
unsafe { libc::memcpy(buf as *mut c_void, src as *const c_void, n) }   // SAFETY: n bytes, as upstream
```

**Item 22 (R4.13): local `T&` alias.** Use the place expression at each use (`self.x`, `v[i]`), never a copy of the value. When the owner is `&mut`-borrowed in between, use a raw pointer with a `compile` DEV entry.

**Item 35 (R4.10): switch on newtype enumerators.** `case E::A:` is the pattern `E::A`, the associated const. The arms keep the enum's own form; there is no conversion to integers.
```rust
match state { E::A => { /* … */ } E::B => { /* … */ } _ => {} }
```
