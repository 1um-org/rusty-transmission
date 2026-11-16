# crates/libtransmission/src/values.rs
lines: 677 | unsafe: 0

## BUG?
- crates/libtransmission/src/values.rs:126,205 — `Config__Units::new` writes name `i` into `display_names_[i]`, whose outer array has 5 entries, while the tuple glue accepts up to 6 names (line 265), so a 6-name call panics at line 205 (C++ would write past `std::array`); current callers (utils.rs:563-567) pass 5.
- crates/libtransmission/src/values.rs:170 — `multiplier()` casts the enum index to `i32` and back to `usize`, so an out-of-range index wraps to a huge `usize` and panics on indexing; in-range values 0-4 are unaffected and the round-trip is unnecessary.
- crates/libtransmission/src/values.rs:405 — `operator_div_assign` uses plain `/=`, so `mult == 0` panics, while the sibling `+=` and `*=` wrap; C++ is UB here, but the port turns it into an unconditional panic.
- crates/libtransmission/src/values.rs:519,532,545 — with an empty `buf`, `format_into` clamps the capacity to 0 and the following `buf[out] = 0` indexes an empty slice and panics; `to_string__2` always passes 64 bytes, so no production path reaches it.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/values.rs:49,79,102 — `MemoryUnits`, `SpeedUnits` and `Config__Base` are integer newtypes with associated consts emulating C++ enums; real `#[repr(u8)]`/`#[repr(u16)]` enums with `as usize` make the consts and the `Values__UnitsEnum` glue trait (59-66) unnecessary.
- crates/libtransmission/src/values.rs:504 — `to_string(&self, buf: &mut [u8]) -> &[u8]` is a C++ out-buffer with NUL-sentinel bookkeeping (lines 29-31, 207, 519, 532, 545); returning an owned `Vec<u8>` as `to_string__2` (564) already does makes the buffer version and its NUL writes unnecessary.
- crates/libtransmission/src/values.rs:355,366,379,390,403,415 — `operator_add_assign`, `operator_add`, `operator_mul_assign`, `operator_mul`, `operator_div_assign` and `operator_div` are C++ operator members named as methods; `std::ops::{Add, AddAssign, Mul, MulAssign, Div, DivAssign}` impls are the idiomatic form.
- crates/libtransmission/src/values.rs:424-499 — six `operator_lt/le/eq/ne/gt/ge` wrappers over `compare` are re-wrapped by hand-written `PartialOrd`/`PartialEq` impls (433, 464); deriving or implementing `Ord` once over `compare` would replace them.
- crates/libtransmission/src/values.rs:228-265 — variadic-constructor emulation (`Config__Units__Arg`, `Config__Units__Args`, the arity macro) stands in for a C++ parameter pack; a slice or array of byte-string names is the simpler form.
- crates/libtransmission/src/values.rs:620-674 — the C++ non-type template parameter `Config::Units const&` is emulated by the `Value__units_` trait and three marker structs (`Config__memory_ref`, `Config__storage_ref`, `Config__speed_ref`); the markers are needed only because `StorageUnits` is an alias of `MemoryUnits` (line 69), so a distinct storage-units type would let the trait sit on the unit types directly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/values.rs:510-545 — the three format branches (512-519, 527-534, 540-545) differ only in precision (0, 2, 1) and threshold; one helper taking a precision would replace them, and the `display_name(idx + 1).is_empty()` check repeated at 514 and 540 could be computed once.
- crates/libtransmission/src/values.rs:116,288 — about 30 separate `impl` blocks mirror one C++ member per block; one block per type would read the same.
- crates/libtransmission/src/values.rs:275-277 — `pub struct Config;` is a unit struct placeholder for the C++ class with no Rust reference found outside comments (269, 648, 657, 666), so it is dead.
- crates/libtransmission/src/values.rs:241-245 — `impl Config__Units__Arg for Vec<u8>` has no caller in any crate file, so it is dead.
- crates/libtransmission/src/values.rs:285 — TEST-ONLY: `Value__Units` alias, used only by crates/libtransmission/src/tests/values_test.rs.
- crates/libtransmission/src/values.rs:259-265 — YAGNI: the arity-0 to arity-4 and arity-6 tuple impls have no production caller; only the five-name calls in utils.rs:563-567 are used.
- crates/libtransmission/src/values.rs:29-35 — `config_units` is an identity wrapper that exists only to coerce `&LazyLock<T>` to `&T`; a direct deref is simpler.
- crates/libtransmission/src/values.rs:493-499 — `operator_ge` has no caller in any crate file, so it is dead.

## COMPLEXITY
- crates/libtransmission/src/values.rs:504 — `to_string`: about 9 decision points (the loop, four `if`s, and their `&&`/`||` operands), nesting depth 3.

## REWRITE?
yes — the module reproduces C++ template scaffolding (integer-newtype enums, marker-type table lookup, variadic-tuple glue, NUL-terminated out-buffer formatting, one impl block per member); an idiomatic version (enums, one generic struct, owned output, std::ops traits) would cut it substantially while keeping the `Memory`/`Storage`/`Speed`, `new__2`/`new__3`, `to_string__2`, `count` and `units` API that other files use.
