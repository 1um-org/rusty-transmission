# B92 PORT-02h: `small` library tests (D-698, D-697)

## API used
Shim `crates/libtransmission/src/shim/small.rs` provides only `UnorderedMap<K,V>` (small::unordered_map) and `UnorderedSet<T>` (small::unordered_set), both insertion-ordered Vec.
Callers: `torrent_files.rs` (UnorderedMap: new, entry_or_default, is_empty, iter), `serializer.rs` (UnorderedSet: new, reserve, insert, iter), `tests/b67_sh_golden.rs` (UnorderedMap). Every other `small::` container named in the sources (vector, max_size_vector, map, set, max_size_*, multi_*) is a Vec/BTree/other Rust type, not this shim.

## Mapping upstream test -> Rust test (`shim/small_libtests.rs`, mod `libtests`)
Upstream `upstream/third-party/small/test/unit/small_map.cpp` TEST_CASE "Small Unordered Map" (1847) and `small_set.cpp` "Small Unordered Set" (1021). Each test carries the C++ lines as `//|` comments with file:line.

| upstream section | Rust test |
|---|---|
| map Constructor Default/From Iterators/From init list | unordered_map::constructor_default / _from_iterators / _from_initializer_list |
| map Assign (init list, another map, iterators, assign init list) | assign_from_initializer_list / assign_from_another_map / assign_from_iterators / assign_method_from_initializer_list |
| map Swap, Iterators, Capacity, Element access | swap / iterators / capacity / element_access |
| map Modifiers (insert, erase, emplace, ranges, try_emplace, insert_or_assign, clear) | modifiers_insert_erase_emplace / modifiers_range_insert_and_erase_by_key / modifiers_erase_by_position / modifiers_try_emplace_insert_or_assign / modifiers_clear |
| map Find small / big | find_in_small_map / find_in_big_map |
| set Constructor, Assign, Swap, Iterators, Capacity, Element access | unordered_set::constructor_* , assign_*, swap, iterators, capacity, element_access |
| set Modifiers | modifiers_insert_erase_emplace / modifiers_range_and_position |
| set Find small / big, Element access errors | find_in_small_set / find_in_big_set / element_access_errors |

Counts: 34 migrated tests (17 map, 17 set; 36 tests in `shim::small` with the 2 existing).

## Not migrated, reasons (in the file as one-liners)
- Constructor "Allocator", `get_allocator`, `max_size`, `capacity()`/`shrink_to_fit`, `data()` pointer checks, returned-iterator checks: no Rust meaning (no allocator, no inline capacity).
- `emplace_hint`, `try_emplace(hint,..)`, `insert_or_assign(hint,..)`: positional insertion, shim only appends. Resulting states are built directly and the rest of the test runs unchanged. Erase by iterator/range is mapped to `remove()` of the keys at those positions.
- "try_emplace() has no effect if didn't insert": uses small::map and C++ copy/move flags.
- "Element access errors" (exception message), "Relational Operators": no Rust meaning / shim has no PartialEq or PartialOrd.
- Not provided by our shim, no tests: small::vector, max_size_vector, map, set, max_size_map/set, multi map/set, unordered_multi_*, small::string, queue, stack.
- Swap if better: none needed; a crate swap is not proposed (the shim covers its two callers exactly).

## Result
`rustc --test` of small.rs + small_libtests.rs (same two files, standalone): `test result: ok. 36 passed; 0 failed`. `cargo test -p libtransmission --lib shim::small` could not build on this macOS host: no `cmake` (tr-libevent-sys build script). Needs a run in the Linux container or a host with cmake.
No failing migrated test. Changed existing test lines: none (small.rs gains only the `#[cfg(test)] #[path] mod libtests;` lines).
