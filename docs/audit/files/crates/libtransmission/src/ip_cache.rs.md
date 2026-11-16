# crates/libtransmission/src/ip_cache.rs
lines: 992 | unsafe: 14

## BUG?
- crates/libtransmission/src/ip_cache.rs:496,503 — `mediator_in` is turned into a raw pointer at 496 and then used again at 503 in the same struct literal, which can invalidate that pointer under aliasing rules (Stacked Borrows).
- crates/libtransmission/src/ip_cache.rs:618 — `bind_addr(&self)` calls the `&mut self` mediator method `settings_bind_addr` through `*mut` derived from a shared borrow, an aliasing hazard if the mediator re-enters this object (C++ calls a non-const member through a reference, so no UB there).
- crates/libtransmission/src/ip_cache.rs:735 — same `&self`-to-`&mut` raw-pointer mediator call as 618, in `update_global_addr`.

## UNSAFE
- crates/libtransmission/src/ip_cache.rs:386,392,396,405 — FFI-required — raw libc `socket`/`bind`/`connect`/`getsockname` calls with no safe std wrapper.
- crates/libtransmission/src/ip_cache.rs:399 — FFI-required — zeroed `sockaddr_storage` out-buffer for `getsockname`.
- crates/libtransmission/src/ip_cache.rs:410 — removable-with-refactor (take `&libc::sockaddr_storage` or add a `from_sockaddr_storage` helper in net.rs) — the raw-pointer parameter exists only because the storage is passed as a pointer.
- crates/libtransmission/src/ip_cache.rs:496,618,735 — removable-with-refactor (store the mediator as `Rc<RefCell<dyn Mediator>>` or give `tr_ip_cache` a lifetime parameter) — the transmute at 496 erases the borrow lifetime and 618/735 deref the erased pointer.
- crates/libtransmission/src/ip_cache.rs:508 — removable-with-refactor (build the `weak_this` cell at construction, e.g. `Rc::new_cyclic`-style or `OnceCell`) — writes the weak pointer through a raw deref after the box exists.
- crates/libtransmission/src/ip_cache.rs:510,528,533,536 — removable-with-refactor (capture a `WeakPtr` clone and upgrade inside the timer callback, as `update_global_addr` already does at 712-721) — timer callbacks use a raw `this_ptr` to reach `&mut self`.
- crates/libtransmission/src/ip_cache.rs:719 — removable-with-refactor (interior mutability on `tr_ip_cache` so the upgraded `SharedPtr` can be used without a raw deref) — `on_response_ip_query` is reached through `(*ptr.get())`.

## RUSTIFY
- crates/libtransmission/src/ip_cache.rs:201-218 — C++ `enum class is_updating_t` is emulated as associated consts on a `u8` newtype; use a real `enum` with derives.
- crates/libtransmission/src/ip_cache.rs:372,427,435 — out-param `err_out: &mut i32` plus errno-style code; return `Result<tr_address, i32>` (same for `get_global_source_address` at 448).
- crates/libtransmission/src/ip_cache.rs:520-538,591-602 — manual index `while` loops over `NUM_TR_AF_INET_TYPES`; use `for` over a range or an array of types.
- crates/libtransmission/src/ip_cache.rs:522 — `tr_address_type(i as u8)` is a manual integer-to-type conversion; iterate over the enum values directly.
- crates/libtransmission/src/ip_cache.rs:524-530 — closure captures a raw `this_ptr` (510); capture a `WeakPtr` as in 712 instead.
- crates/libtransmission/src/ip_cache.rs:416,620,651,772,778,860,938 — `.as_ref().unwrap()` chains on `Option`; use `if let Some(..)` or bind once.
- crates/libtransmission/src/ip_cache.rs:646,933 — `map_or(true, |a| a.operator_ne(addr_new))` mirrors C++ `optional != value`; write `self.field[i] != Some(*addr_new)`.
- crates/libtransmission/src/ip_cache.rs:329 — `[[&[u8]; 1]; 2]` nested single-element arrays; one URL per family, so `[&str; 2]` suffices.
- crates/libtransmission/src/ip_cache.rs:84,161-163,205-213 — C++ type names (`tr_ip_cache__Mediator`, `tr_ip_cache__is_updating_t`, `tr_ip_cache__array_ip_t`) kept as-is; idiomatic names would be `IpCache`/`Mediator`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/ip_cache.rs:113-131 — `global_addr` and `source_addr` are copy-paste accessors differing only in which mutex/array they index; one helper taking the pair covers both.
- crates/libtransmission/src/ip_cache.rs:872-879 — the "try next IP query URL" branch is unreachable with the current table (328-329 has one URL per family, so `++ix_service < len` is always false); keep it, it is a feature hook.
- crates/libtransmission/src/ip_cache.rs:113-120,124-131,152-157,177-191,484-488,545-550,579-606,610-633,637-677,681-737,741-822,827-903,920-923,927-942,946-963,967-992 — nearly every method sits in its own `impl tr_ip_cache { }` block; one `impl` block would do.
- crates/libtransmission/src/ip_cache.rs:249-262 — `#[repr(C)]` on a struct holding Rust-only types (`dyn` trait objects, `SharedMutex`, `WeakPtr`) with no FFI use in this file; confirm whether a C consumer exists before keeping it.
- crates/libtransmission/src/ip_cache.rs:908-923 — `unset_global_addr_fields` helper plus `unset_global_addr` wrapper; the helper exists only to split field borrows for `unset_addr` (961), so two layers for one call.

## COMPLEXITY
- crates/libtransmission/src/ip_cache.rs:get_source_address (372-443) — about 9 branches, nesting 5 deep (ifs at 388, 392, 396, 405, 410).
- crates/libtransmission/src/ip_cache.rs:on_response_ip_query (827-903) — about 9 branches (status check, compound `&&` at 848, retry check at 874, success-path logs).
- crates/libtransmission/src/ip_cache.rs:update_source_addr (742-822) — about 7 branches, nesting 3-4 (set_is_updating, source_addr, all_of pair at 797, EAFNOSUPPORT at 805).
- crates/libtransmission/src/ip_cache.rs:update_global_addr (682-737) — about 4 branches plus 4 asserts.

## REWRITE?
no — the logic tracks the C++ line by line; the cleanup is local (raw-pointer mediator and callbacks, `is_updating` as a real enum, `Result` in `get_source_address`).
