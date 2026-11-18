# BUG-32 fixer note (B31-V): benc and JSON (BENC-B5, JSON-B7, UB-variant_benc-001, X-DEBUG-ASSERTS; BENC-B6 partial)

## What changed
- benc.rs: empty or truncated input now sets the tr_error ("premature end-of-data reached" when a container is open, else "no bencoded data to parse"), code EILSEQ (BENC-B5, benc.003). `Handler__Context::tokenSpan()` and `raw()` return an empty span on a fresh Context instead of `offset_from` on null (BENC-B6, soundness part).
- variant_json.rs: `Uint64` above `i64::MAX` is stored as a double, not a wrapped negative (variant_json.017, JSON-B7). The empty-key `TR_ASSERT` is removed (variant_json.018); the duplicate-key `size == len` assert was already relaxed to `<=` by BUG-34 (variant_json.016) and covers duplicates.
- variant.rs: `Val` for `u64`/`usize` saturates at `i64::MAX` (variant.008, JSON-B7).
- variant_benc.rs: `write_real` no longer asserts on a 64-byte buffer; the heap-formatted string is written; NaN prints `nan`/`-nan` as fmt does (variant_benc.011, UB-variant_benc-001).
- tests/variant_test.rs: 5 new tests.

## Tests (GR), before FAIL, after PASS
- `bug32_benc_empty_and_truncated_input_set_error`, `bug32_benc_write_huge_and_nonfinite_doubles`, `bug32_json_u64_above_i64_max_is_positive_double`, `bug32_val_u64_saturates`: FAILED before, ok after.
- `bug32_json_duplicate_and_empty_keys_do_not_assert`: aborts before (debug assert at variant_json.rs:393, which kills the process), ok after. The before log therefore has a second run that skips it.
- Logs: ci-logs/gr-B31-BUG-32-before.log, ci-logs/gr-B31-BUG-32-after.log.

## DEV rows needed
benc.003, variant.008, variant_benc.011, variant_json.017, variant_json.018 (plus variant_json.016 from BUG-34). UPSTREAM_BUGS: UB-variant_benc-001 fixed (already listed upstream).

## unsafe (grep -c) base -> branch
benc.rs 6 -> 6; variant.rs 10 -> 10; variant_benc.rs 1 -> 1; variant_json.rs 3 -> 3.

## DEFERRED
- BENC-B6 lifetime redesign (`Context<'a>`, `BasicHandler<'a>`, removing the 6 unsafe in benc.rs and the `context.error` raw pointer / `token_begin_` uses in torrent_metainfo.rs, about 15 unsafe sites, and announcer_http.rs handlers): not done. It changes the `Handler` trait and every handler hunk in torrent_metainfo.rs (54 unsafe in that file); only the null-span soundness hole is closed here. Needs its own wide unit.
- BENC-B6 `key()` still dereferences a stored raw view (benc.rs:265).
