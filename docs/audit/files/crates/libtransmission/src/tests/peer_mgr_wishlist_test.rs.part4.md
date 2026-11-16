# crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs lines 3633-4778
lines: 1146 | unsafe: 20

## BUG?
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3689,3691,3780,3782,3900,3902,4026,4028,4167,4169,4319,4321,4415,4417,4519,4521,4626,4628,4722,4724 — `Wishlist::new(&mut *mediator_ptr)` stores a pointer derived from the `&mut`, then a shared read through `mediator_ptr` follows; under Stacked Borrows that read can invalidate the stored pointer, so Miri may flag the later `wishlist.next` (possible aliasing hazard, not confirmed).
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:4212,4217 — the "receive boundary block 66" insert is undone by the piece-2 erase loop (66..100) right after, so that step has no effect on the test; mirrors upstream `//|` lines, so a test-coverage gap rather than a divergence.

## UNSAFE
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3689,3780,3900,4026,4167,4319,4415,4519,4626,4722 — removable-with-refactor (have `Wishlist` take a shared `&MockMediator`, since the mock's state already lives in RefCell/Cell fields and the test only writes through them; no raw pointer needed) — test-only workaround for Wishlist holding a mediator reference while the test also reads it. Assumes Wishlist's mediator calls are `&self`; not verified in the wishlist source.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3691,4321 — removable-trivially — `med` is bound but never used in these two tests.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3782,3902,4028,4169,4417,4521,4628,4724 — removable-with-refactor (same shared-reference refactor as above) — shared deref of the raw pointer to reach RefCell fields.

## RUSTIFY
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3687,3778,3898,4024,4165,4317,4413,4517,4624,4720 — raw `*mut` mock pointer (`&raw mut`) only to get around the borrow checker; a shared borrow removes it.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3788,3795,3811,3906,3913,3920,3924,3937,4032,4039,4046,4050,4063,4074,4173,4180,4187,4191,4195,4208,4214,4229 — `null_mut()` used as the "no peer" sentinel in signal payloads; `Option` if the signal signature allows.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:4425,4534,4636,4737 — pointer-plus-length pair passed to `files_wanted_changed_.emit`; pass a slice (`&[..]`) instead.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3705,3825,3951,4088,4243,4335,4439,4548,4650,4751 — `let mut run: i32` with `while run < NumRuns` and manual `run += 1`; use `for _ in 0..NUM_RUNS`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3791,3804,3909,3930,4035,4056,4067,4176,4201,4220 — manual `while block < end` loops with `wrapping_add(1)` counters; use `for block in begin..end`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3726,3846,3972,4114,4269,4359,4361,4463,4465,4572,4574 — `count__2(...)` is a mangled C++ overload name; a range-taking method with a normal name would do.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3643,3742,3862,3988,4129,4285,4377,4481,4590,4688 — the same 4-piece mock setup (block_span_ 0..3, piece_replication_, client_wants_piece_) is copied into all 10 tests; extract one helper.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3641-3696,3740-3815,3860-3941,3986-4078,4127-4233,4283-4325,4375-4429,4479-4538,4588-4640,4686-4741 — ten near-identical `get_spans` closures differ only in their mutation steps; one helper taking the per-test steps would replace them.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3705-3729,3825-3847,3951-3973,4088-4116,4243-4270,4335-4365,4439-4469,4548-4578,4650-4674,4751-4777 — the run loop plus span-to-bitfield copy and count checks are repeated in all 10 tests; extract a `spans_to_bitfield` helper.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:3691,4321 — `med` bound and unused (dead binding).

## COMPLEXITY
- unalignedTorrentGot2ConsectutiveBadPieces, line 3982 (closure body 3986-4079): 5 loops (4035, 4056, 4067, 4088, 4104), nested run-loop then span-loop, roughly 6 branches.
- unalignedTorrentPreviouslyCompletedPieceCorrupted, line 4123 (closure body 4127-4233): 5 loops (4176, 4201, 4220, 4243, 4259), nested run-loop then span-loop, roughly 6 branches.

## REWRITE?
no — this is a line-by-line port of the upstream tests (the `//|` lines carry the C++), so structure should stay for traceability; extracting the shared helpers and dropping the raw-pointer unsafe is enough.
