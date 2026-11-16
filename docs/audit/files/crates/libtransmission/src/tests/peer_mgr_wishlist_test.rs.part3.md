# crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs lines 2415-3632
lines: 1218 | unsafe: 24

## BUG?
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2456,2549,2660,2746,2834,2928,3053,3156,3260,3361,3464,3576 — the shared `med` reborrow is taken from `mediator_ptr` after the `&mut` already handed to `Wishlist::new` (2454, 2547, and siblings), so under Stacked Borrows this read invalidates the Wishlist's `&mut`-derived pointer and its later writes are UB; derive the Wishlist pointer from `mediator_ptr` only, or pass a shared reference.

## UNSAFE
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2454,2547,2658,2744,2832,2926,3051,3154,3258,3359,3462,3574 — removable-with-refactor (give Wishlist a shared `&MockMediator` if its API allows, since the mock fields are Cell/RefCell per the comment at 2451) — the `&mut *mediator_ptr` exists only to hand Wishlist a `&mut`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2456,2549,2660,2746,2834,2928,3053,3156,3260,3361,3464,3576 — removable-with-refactor (same refactor removes the second reborrow) — the `&*mediator_ptr` exists only to read the mediator alongside the Wishlist's raw pointer.

## RUSTIFY
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2482,2585,2680,2857,2951,2980,3082,3181,3284,3385,3478,3590 — manual `let mut run ... while run < NumRuns { ... run += 1 }` inside extra braces; use `for _ in 0..NUM_RUNS`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2535,2560,2605,2646,2731,2820,2914,3039,3534,3542 — manual `while i < n { ...; i = i.wrapping_add(1) }` index loops; use `for i in 0..n` (2560 is inclusive, so `0..=n`).
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2470,2572,2667,2770,2844,2938,3068,3169,3272,3373,3467,3579 — `&mut PeerMgrWishlistTest::PeerHasAllPieces` passes a fn item by mutable reference; pass the fn (or `impl FnMut`) by value.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2423,2512,2623,2797,2891,3012,3119,3217,3320,3422,3516 — the same `get_spans` closure body (mediator setup, Wishlist construction, unsafe pointer pair) is repeated in 11 tests; extract one helper that builds the mediator and wishlist.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2428,2517,2628,2713,2802,2896,3017,3124,3222,3325,3428,3522 — the block_span_ and piece_replication_ fixture inserts are copied verbatim across tests; use a helper or loop over the piece table.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2489,2592,2687,2775,2864,2958,2987,3089,3188,3291,3392,3494,3605 — the same span-to-bitfield loop (`for span ... set_span(begin, end, true)`) is repeated 13 times; extract `set_spans(&mut bitfield, &spans)`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2955,2984 — `let mut spans` is never mutated; drop `mut`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2841,3164,3268 — these emit `null()` for a pointer slot that 3369 fills with `null_mut()`; use one form consistently.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2602 — the `count__2` method name (also 2697, 2699, 2785 and later) reads as an overload workaround; rename to a single `count_range`-style method.

## COMPLEXITY
- none

## REWRITE?
no — mechanical port of 11 gtest cases with no branching logic; fix the aliasing, unsafe and loop patterns in place.
