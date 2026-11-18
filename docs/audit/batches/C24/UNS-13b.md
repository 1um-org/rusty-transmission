# UNS-13b: lru_cache and open_files safe

Unit: UNS-13b (track C, cell C24). Code commit: cde72726. Records commit: "UNS-13b: records" (this unit doc, DEVIATIONS, DECISIONS D-3005, LEDGER).

## What changed (code, cde72726)
- `lru_cache.rs`: no raw pointers. `get` returns `Option<&mut Val>`; `find`/`find__2` return `Option<usize>`; `get_free_slot` returns the slot index and picks it with `min_by_key(sequence_)` (first minimum, same as `std::min_element`); `erase__2` takes `&mut Entry`; `erase_if` and `clear` iterate `iter_mut()` in place.
- `open_files.rs`: `get`/`get__2` use `if let Some(found)`; `get__2` copies `writable_` and `fd_` before `pool_.erase`; the preallocation type label is `&'static str`.
- Eviction order unchanged.

## Deviation rows (DEVIATIONS.md, reworded in place, no new ids)
- lru_cache.001, .002, .003, .004, .005: reason text and line refs updated to the new code (the old text described raw `*mut Entry` pointers).
- open_files.006, .007, .008, .009, .010: line refs moved to the current anchor lines (commit removed lines above them); open_files.008 text no longer mentions `cstr_to_sv`.
- No DEV row added; no other module's rows touched.

## Tests
- New `crates/libtransmission/src/tests/lru_cache_test.rs`: 7 eviction-order tests (registered in `tests/mod.rs`).
- Written first and run on the unchanged code: all pass (`ci-logs/gr-C24-UNS-13b-before.log`). After the change only the helper `touch` and the last test were adapted to the new `get` signature, same assertions (`ci-logs/gr-C24-UNS-13b-after.log`).
- open_files tests: 10/10 (`ci-logs/C24-UNS-13b-open_files.log`).
- Acceptance re-run in docker (paperwork step): see the report and `ci-logs/devcheck-C24-UNS-13b.log`.

## Unsafe (scripts/count-unsafe.sh)
- lru_cache.rs 9 -> 0
- open_files.rs 5 -> 0
- TOTAL 3675 -> 3661

## Logs
- ci-logs/gr-C24-UNS-13b-before.log, ci-logs/gr-C24-UNS-13b-after.log, ci-logs/C24-UNS-13b-open_files.log, ci-logs/devcheck-C24-UNS-13b.log

## Decisions
- D-3005 (DECISIONS.md).

## DEFERRED
- none
