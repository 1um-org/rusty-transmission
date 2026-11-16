# crates/libtransmission/src/block_info.rs
lines: 385 | unsafe: 0

## BUG?
- crates/libtransmission/src/block_info.rs:195 — `as tr_block_index_t` silently truncates `byte_idx / BlockSize` if the quotient exceeds the index width; same as the C++ static_cast, so not a divergence.
- crates/libtransmission/src/block_info.rs:197 — `as tr_piece_index_t` silently truncates `byte_idx / piece_size()` for offsets beyond the index width; same as C++.
- crates/libtransmission/src/block_info.rs:370 — `n_pieces_` is cast to `tr_piece_index_t` without a range check, so it truncates once total/piece_size exceeds u32 (about 64 TiB at minimum piece size).
- crates/libtransmission/src/block_info.rs:372 — `n_blocks_` is cast to `tr_block_index_t` without a range check and truncates above about 64 TiB, matching C++.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/block_info.rs:24 — `BlockSize` is a C++-style UpperCamel associated const; rename to `BLOCK_SIZE`.
- crates/libtransmission/src/block_info.rs:162 — `PartialOrd` glue is built on the custom `operator_lt` and always returns `Some`; implement `Ord` and `PartialOrd` directly from `self.byte.cmp(&that.byte)`.
- crates/libtransmission/src/block_info.rs:113 — `operator_eq` and `operator_lt` are C++ operator names that each wrap one field comparison; inline them into the trait impls.
- crates/libtransmission/src/block_info.rs:40 — `new__2` and `piece_size__2` are C++ overload-mangled names; rename to descriptive names such as `with_sizes` and `piece_size_at`.
- crates/libtransmission/src/block_info.rs:302 — `piece_size_ != 0` is a zero sentinel for "uninitialized"; an `Option<NonZeroU32>` would make the state explicit, though `repr(C)` layout constraints apply if FFI reads the struct.
- crates/libtransmission/src/block_info.rs:33 — manual `Default` forwarding to `new()` could be `#[derive(Default)]`.
- crates/libtransmission/src/block_info.rs:154 — `Location::new()` duplicates the zero-initialised `Default`; `#[derive(Default)]` would replace both.
- crates/libtransmission/src/block_info.rs:375 — `let mut remainder` is reassigned for the block computation; two separate `let` bindings would read more clearly.

## DRY / YAGNI / KISS
- crates/libtransmission/src/block_info.rs:2 — `c_char` and `c_void` are imported but never used in this file.
- crates/libtransmission/src/block_info.rs:30 — the six-field zero literal is repeated at line 41; `new__2` could start from `Self::new()`.
- crates/libtransmission/src/block_info.rs:238 — `piece_loc` takes `offset` and `length`, but both in-file callers (lines 257 and 276) pass `0, 0`.
- crates/libtransmission/src/block_info.rs:249 — the "not initialized" early return is duplicated verbatim in `byte_span_for_piece` at line 267.
- crates/libtransmission/src/block_info.rs:217 — `block_loc` and `block_last_loc` recompute the `block * BlockSize` expression and `piece_loc` and `piece_last_loc` (line 294) repeat the piece-offset expression rather than sharing a helper.

## COMPLEXITY
- none

## REWRITE?
no — a small, mechanical port that matches the C++ arithmetic line by line; only naming, idiom and minor dead-parameter cleanups remain.
