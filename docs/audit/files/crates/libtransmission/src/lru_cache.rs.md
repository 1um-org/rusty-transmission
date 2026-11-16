# crates/libtransmission/src/lru_cache.rs
lines: 293 | unsafe: 9

## BUG?
- crates/libtransmission/src/lru_cache.rs:31 — `get` returns a raw `*mut Val` not tied to `&mut self`, so the pointer dangles silently after the next `add`, `erase` or `clear` (same hazard as C++ `Val*`).
- crates/libtransmission/src/lru_cache.rs:85 — `add` returns `&mut Val` built from a raw pointer with an unbounded lifetime, so a caller can hold it across a later `&mut self` call and alias the slot.
- crates/libtransmission/src/lru_cache.rs:183 — `erase__2` is a safe `fn` that dereferences its raw-pointer argument, so the unsafety is not marked and any caller can pass a dangling pointer.
- crates/libtransmission/src/lru_cache.rs:39,77,256 — sequences are wrapped with `wrapping_add` but compared with `<` in `get_free_slot`, so eviction order is wrong after a u64 wrap (unreachable in practice).
- crates/libtransmission/src/lru_cache.rs:261 — `self.entries_[best]` panics when `N == 0` because the scan never runs and index 0 is out of bounds.

## UNSAFE
- crates/libtransmission/src/lru_cache.rs:41,44,74,79,85 — removable-with-refactor (make `find` and `get_free_slot` return `Option<&mut Entry>` / `&mut Entry` and drop the raw casts) — the raw pointers only mirror the C++ `Entry*`; the references are valid here.
- crates/libtransmission/src/lru_cache.rs:120 — removable-with-refactor (iterate with `iter_mut()` and reset matching entries in place, so `erase_if` needs no raw pointer) — the pointer exists only to call `erase` on the slot being tested.
- crates/libtransmission/src/lru_cache.rs:186,189,192 — removable-with-refactor (give `erase__2` a `&mut Entry` parameter, which makes it safe) — it only resets three fields of a live slot.

## RUSTIFY
- crates/libtransmission/src/lru_cache.rs:31 — `get` returns `*mut Val` with a null sentinel; `Option<&mut Val>` is the idiomatic form of the C++ `nullptr` return.
- crates/libtransmission/src/lru_cache.rs:200 — `find` returns `*mut Entry` with null for "not found"; `Option<&mut Entry>` removes the null checks at 36, 98.
- crates/libtransmission/src/lru_cache.rs:223 — `find__2` returns `*const Entry` with null; `Option<&Entry>` removes the null return at 238.
- crates/libtransmission/src/lru_cache.rs:246 — `get_free_slot` returns a raw pointer to a slot; `&mut Entry` is sufficient.
- crates/libtransmission/src/lru_cache.rs:252-260 — manual `while` index loop to find the minimum sequence; `self.entries.iter_mut().min_by_key(|e| e.sequence_)` returns the first minimum, matching the C++ `min_element`.
- crates/libtransmission/src/lru_cache.rs:115,140 — manual `for i in 0..N` loops with `&mut self.entries_[i]` to raw pointers; `iter_mut()` covers both.
- crates/libtransmission/src/lru_cache.rs:161,163,183,199,223 — C++-style double-underscore names (`tr_lru_cache__Entry`, `erase__2`, `find__2`) that exist only to avoid clashes with the C++ overloads; idiomatic names would be `Entry`, `erase_slot`, `find_shared`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/lru_cache.rs:58 — `contains` has no caller anywhere under `crates/` (open_files.rs uses only `get`, `add`, `erase`, `erase_if`, `clear`, `new`); dead code, not TEST-ONLY, since no test calls it either.
- crates/libtransmission/src/lru_cache.rs:223 — `find__2` duplicates the body of `find` at 200-217 line for line, differing only in mutability.
- crates/libtransmission/src/lru_cache.rs:82 — `key = Default::default();` is a dead store after `key` was moved into the slot at line 74.
- crates/libtransmission/src/lru_cache.rs:172 — literal `0` duplicates `InvalidSeq` (line 276), so the default and the sentinel can silently diverge; line 288 likewise hardcodes `next_sequence_: 1`.
- crates/libtransmission/src/lru_cache.rs:291-293 — `impl Default` only forwards to `new()` at 287 (same for the entry type at 175-177); one `Default` derive or impl would suffice.
- crates/libtransmission/src/lru_cache.rs:33-47 — nested `{ }` blocks around `if let Some(found)`-style code mirror C++ scoping and add nesting; `if let Some(found) = self.find(key)` flattens it (same at 96-103).
- crates/libtransmission/src/lru_cache.rs:30,57,67,92,110,135,181,199,222,245 — the same `impl<Key, Val, const N: usize> tr_lru_cache<...>` header is repeated for every method; one impl block would hold them all.

## COMPLEXITY
- none — the largest function, `get_free_slot` (lines 246-267), has one loop and one branch; `erase_if` (111-130) has two branches.

## REWRITE?
yes — the file is a line-by-line raw-pointer transliteration of the C++ template; `Option<&mut Entry>` / `&mut Entry` based slot handling removes all 9 unsafe blocks and the double-underscore helpers with no behavior change.
