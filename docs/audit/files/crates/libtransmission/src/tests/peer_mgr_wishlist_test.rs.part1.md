# crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs lines 1-1255
lines: 1255 | unsafe: 17

## BUG?
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:753 — `let med = unsafe { &*mediator_ptr }` is never read, so the aliasing justification at 752 protects nothing and the binding is an unused variable.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:83 — `parent_` is a raw pointer taken from `&mut PeerMgrWishlistTest` and stored past that borrow; each `observe_*` at 191-369 then forms a fresh `&mut` to a fixture field through it while the closure's `this` is still live, a lifetime/aliasing hazard.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:595,597,643,645,1170 — `block_span_.borrow()[&k]` panics on a missing key, whereas upstream `block_span_[k]` default-inserts, so the mock diverges from the C++ semantics.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1172 — `end.wrapping_sub(MissingBlockCount[..])` wraps when a span is shorter than the missing count, making `have_end` huge and the loop at 1176 run for about 4 billion iterations.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:165 — `self.block_span_.borrow().len() as tr_piece_index_t` silently truncates the upstream `std::size` result; low risk for a mock.

## UNSAFE
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:191,206,218,230,242,254,266,278,290,302,318,330,342,354,369 — removable-with-refactor (give `PeerMgrWishlistTest__MockMediator` a lifetime `'a` and hold a borrow of the fixture, or wrap the 15 `SimpleObservable` fields in `RefCell` so no raw deref is needed) — raw-pointer deref of the fixture only exists because the mediator stores `*mut` instead of a borrow; the SAFETY comment is repeated verbatim in all 15.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:751 — removable-trivially — `Wishlist::new(&mut mediator)` works as in every other test in this range, because `Wishlist` holds no lifetime and stores its own pointer internally.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:753 — removable-trivially — dead binding, delete the line along with the `mediator_ptr` at 749.

## RUSTIFY
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:83 — store `&'a mut PeerMgrWishlistTest` (or a borrow) instead of `*mut PeerMgrWishlistTest` so the mediator needs no raw pointer.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:749 — `&raw mut mediator` plus `mediator_ptr` is a C++-style alias workaround; pass `&mut mediator` directly.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:73 — `let mut this = Self { ... }; this` is a needless binding; return the struct literal.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:837,866,927,955,1011,1070,1095,1153,1167,1176,1200,1229 — C++ index-style `while` loops with manual `i += 1` / `run += 1`; use `for _ in 0..NumRuns` and `for i in 0..mediator.piece_count()`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:758 — `(null_mut(), null_mut(), ...)` uses raw null sentinels for torrent and peer; the observable tuple types carry the same raw pointers, so the sentinel pattern is repeated across the observable signatures at 185-369.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:790,900,1047,1130 — `let mut get_spans = |..| {...}` closures do not mutate captures, so `mut` is unneeded, and each ends with a `return ...;` statement that should be a tail expression (822,941,1082,1186).

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:90-372 — every getter and `observe_*` method on `PeerMgrWishlistTest__MockMediator` is an inherent method, and the trait impl at 389-473 re-declares each one as a pure forwarder; implement the trait directly and drop the duplicate layer.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:71-372 — each method sits in its own `impl PeerMgrWishlistTest__MockMediator { }` block (about 33 blocks); merge into one block.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:191,206,218,230,242,254,266,278,290,302,318,330,342,354,369 — identical 2-line SAFETY comment copy-pasted 15 times; state it once on the helper.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:571-583,609-627,657-669,723-736,796-808,906-922,993-1006,1052-1065,1135-1148 — the same block_span_/piece_replication_/client_wants_piece_ setup block is repeated nine times; extract a helper.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:790-824,900-943,1047-1084,1130-1188 — four `get_spans` closures each rebuild the same mediator; one shared helper with parameters would remove about 100 lines.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:698-704,762-774,842-849,873-879,962-968,1028-1034,1102-1108,1207-1213,1236-1242 — the same 4-line `for span ... set_span` fill loop is repeated nine times; extract `mark_spans`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:837-861,866-890 — the two `sequentialDownload` run loops differ only in the `get_spans` argument and expected counts; parametrize.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1162-1164 — `const _: () = assert!(MissingBlockCount.len() == 3);` is redundant because the array type already fixes the length.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:753 — dead `med` binding (see BUG?).

## COMPLEXITY
- `prefersNearlyCompletePieces` (test body, line 1126; closure at 1130): about 7 loops, with 3-level nesting at 1153/1167/1176 inside the closure.
- `sequentialDownload` (line 786): 4 loops (837, 844, 866, 873), nesting depth 3.
- `prefersHighPriorityPieces` (line 1043): 4 loops (1070, 1095, 1102), nesting depth 3.

## REWRITE?
no — this is a mechanical test port; the duplicate mediator layer, repeated setup and manual loops can be cleaned up with helpers without restructuring the tests.
