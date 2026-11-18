# UNS-13b fixer note (lru_cache and open_files safe)

Changed
- `lru_cache.rs`: `find`/`find__2` return `Option<usize>`; `get(&mut self) -> Option<&mut Val>`; `add` takes the slot index from `get_free_slot`, which uses `min_by_key(sequence_)` (first of equal minima, same as `std::min_element`); `erase__2`, `erase_if`, `clear` work on `&mut Entry` / `iter_mut()` in place.
- `open_files.rs`: `get`/`get__2` use `if let Some(found)`; `get__2` copies `writable_`/`fd_` before `pool_.erase`; preallocation label is `&'static str` (`B(type.as_bytes())`).
- Tests: new `tests/lru_cache_test.rs` (7 eviction-order tests, one line in `tests/mod.rs`). Written first and run on the unchanged code (all pass, `ci-logs/gr-C24-UNS-13b-before.log`); after the change only the one helper `touch` and the last test were adapted to the new `get` signature, same assertions (`gr-C24-UNS-13b-after.log`).

DEV-worthy: none. Eviction order is unchanged. Existing anchors lru_cache.001-005 and open_files.008 stay at their code lines; devcheck 0 findings (their reason text may now read slightly stale for 001/002/004/005: the paperwork worker can reword, no behaviour change).

Unsafe (scripts/count-unsafe.sh): lru_cache.rs 9 -> 0, open_files.rs 5 -> 0, TOTAL 3675 -> 3661.
Gates run: lru_cache_test 7/7, open_files tests 10/10, fmt, clippy -D warnings, line-check both files, devcheck clean.
