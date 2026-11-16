# crates/libtransmission/src/interned_string.rs
lines: 378 | unsafe: 4

## BUG?
- crates/libtransmission/src/interned_string.rs:32,134-135,144-145 — the default value sets `sv_: &[]`, whose `as_ptr()` is a dangling non-null pointer that is not NUL-terminated; `c_str()` and `data()` return it, where C++ `std::string_view{}` gives `nullptr` from `std::data`, so passing a default value's `c_str()` to C reads invalid memory.
- crates/libtransmission/src/interned_string.rs:213-215 — `rend()` returns a literal `0` instead of an end-of-reverse position, and its type does not match the `Rev<Iter>` returned by `rbegin()` at 203, so the two cannot be used as a reverse range.
- crates/libtransmission/src/interned_string.rs:223-242 — `compare` (and so `Ord`/`PartialOrd` at 354-363) orders by quark id, not by text; this matches the C++ at 224-232, but a sort by `Ord` gives id order.

## UNSAFE
- crates/libtransmission/src/interned_string.rs:69,105,309,319 — removable-with-refactor (take `&CStr` or `Option<&CStr>` in the `char const*` constructor, assignment, `==` and `!=` overloads at 63, 99, 303, 313, so `cstr_to_sv` on a raw pointer disappears) — each block only converts a caller-supplied NUL-terminated pointer into a slice; the unsafety is the caller's promise.

## RUSTIFY
- crates/libtransmission/src/interned_string.rs:44-49,56-60,67-72 — constructors build with `sv_: &[]` and then patch `sv_` in a second statement via `let mut this`; `Self { quark_, sv_: tr_quark_get_string_view(quark) }` does it in one.
- crates/libtransmission/src/interned_string.rs:44,56,67,78,92,102,288,297,306,316,328 — C++ overload mangling as method names (`new__2`, `operator_eq__2`, `operator_assign__3`, `operator_string_view`, etc.); `From<tr_quark>`, `From<&[u8]>`, `PartialEq<[u8]>`/`PartialEq<&[u8]>` and `AsRef<[u8]>` are the std equivalents.
- crates/libtransmission/src/interned_string.rs:183-218 — `begin`/`end` return integer offsets, `rend` returns `0`, and only `rbegin` returns an iterator; a single `pub fn iter(&self) -> std::slice::Iter<'_, u8>` replaces the four.
- crates/libtransmission/src/interned_string.rs:84,93,125,240,330 — explicit `return x;` on tail expressions (C++-ism).

## DRY / YAGNI / KISS
- crates/libtransmission/src/interned_string.rs:69,105,309,319 — the `if !p.is_null() { p } else { c"".as_ptr() }` null-to-empty idiom is repeated four times; one helper covers all of them.
- crates/libtransmission/src/interned_string.rs:45-46 and 80-82 — the quark-to-string-view lookup is duplicated between `new__2` and `operator_assign`; `operator_assign` can delegate to the constructor.
- crates/libtransmission/src/interned_string.rs:306-322 — `operator_eq__3`/`operator_ne__3` repeat `operator_eq__2`/`operator_ne__2` with a different pointer conversion; one overload suffices.
- crates/libtransmission/src/interned_string.rs:213-218,200-208 — `rbegin`/`rend` have no caller anywhere in `libtransmission/src` (only C++ comments); dead, not TEST-ONLY.
- crates/libtransmission/src/interned_string.rs:288-302,305-320,67-72,96-108 — `operator_eq__2`, `operator_ne__2`, `operator_eq__3`, `operator_assign__3` and `new__4` have no caller in `libtransmission/src` outside this file; dead, not TEST-ONLY.

## COMPLEXITY
- none

## REWRITE?
no — the core is a two-field wrapper over quark lookups; the default-value `c_str()` bug and the overload-named API are fixed in place with std traits.
