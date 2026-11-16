# crates/libtransmission/src/tests/magnet_metainfo_test.rs
lines: 184 | unsafe: 1

## BUG?
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:151-152 — the `parseMagnet` result is discarded and the fuzz-regression case has no assertion, matching the upstream C++ line, so it only catches crashes and not wrong parses.

## UNSAFE
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:177 — removable-trivially — `shim::slice_from_raw_parts(buf.as_ptr(), len)` is just `&buf[..len]`, and `len` is already bounded by `tr_rand_int(1024u32)`.

## RUSTIFY
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:92-107 — the announce list is walked with a `usize` cursor (`begin()` at 93, `at(it)` at 95/103, `it.wrapping_add(1)` at 101); iterating the list directly removes the cursor.
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:105,107 — byte-string literals `b"..."` are used where lines 97 and 99 use `sv!(...)`; use `sv!` consistently.
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:164-181 — counted `while i < 100000` loop with `i.wrapping_add(1)`; `for _ in 0..100_000`.
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:171-172 — raw `buf.as_mut_ptr() as *mut c_void` plus a separate `len` passed to `tr_rand_buffer`; a slice argument (`&mut buf[..len]`) removes the pointer and length pair if the shim accepts one.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:48,58,71,80 — each URI re-types the `magnet:?xt=urn:btih:` prefix and the tracker and webseed suffixes by hand; one shared const or a small builder covers all four.
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:80,121 — the base32 hash `2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B` is spelled out in two places; a shared const removes the duplicate.
- crates/libtransmission/src/tests/magnet_metainfo_test.rs:115,132 — the same `ExpectedHash` assertion is repeated in both loops.

## COMPLEXITY
- none

## REWRITE?
no — flat test bodies; the fixes are local.
