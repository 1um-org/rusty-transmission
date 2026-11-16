# crates/libtransmission/src/torrent_ctor.rs
lines: 992 | unsafe: 5

## BUG?
- crates/libtransmission/src/torrent_ctor.rs:237,247,249,305,315,327,337,397,407,417,427,907 — `optional_args_[mode.0 as usize]` indexes a 2-element array with no range check, so an out-of-range `tr_ctorMode` panics here (C++ `std::array::operator[]` is UB), and a panic reaching a C caller aborts.
- crates/libtransmission/src/torrent_ctor.rs:602 — `session.peerLimitPerTorrent() as u16` silently truncates the `usize` getter (session.rs:2324) instead of failing when the value exceeds 65535.
- crates/libtransmission/src/torrent_ctor.rs:722 — `tr_ctorFree` is a safe `pub fn` that calls `Box::from_raw`, so safe code can double-free or free a foreign pointer; the null check is the only guard.

## UNSAFE
- crates/libtransmission/src/torrent_ctor.rs:558,564 — FFI-required — raw C-argument reads (`cstr_to_sv`, `slice_from_raw_parts`) are needed, but the wrappers are reached from safe `pub fn` entry points, so the contract is only documented (comment at line 555), not enforced by `unsafe fn`.
- crates/libtransmission/src/torrent_ctor.rs:597 — FFI-required — `&*session` in the safe `tr_ctor::new` is UB for a null or dangling session reachable from safe code; upstream's constructor dereferences it too, so no divergence.
- crates/libtransmission/src/torrent_ctor.rs:722 — FFI-required — `Box::from_raw` pairs with `Box::into_raw` at line 711; soundness depends on callers, see BUG? above.
- crates/libtransmission/src/torrent_ctor.rs:970 — removable-with-refactor (give `SessionTest` a safe accessor for `session_`) — test-only deref to read back session values.

## RUSTIFY
- crates/libtransmission/src/torrent_ctor.rs:130-135 — `let mut tmp = new(); mem::swap(...); return tmp;` is the C++ swap idiom; `std::mem::replace(&mut self.metainfo_, tr_torrent_metainfo::new())` states it directly.
- crates/libtransmission/src/torrent_ctor.rs:370-375 — same swap-with-default idiom for `verify_done_callback_`; `std::mem::take` applies if the type implements `Default`.
- crates/libtransmission/src/torrent_ctor.rs:853-865,877-889,901-914 — `{ let val = ...; if val.is_some() { ... val.unwrap() } }` wrapped in a bare block; `if let Some(v) = ...` removes the unwrap and the extra block.
- crates/libtransmission/src/torrent_ctor.rs:170-194,221 — `tr_priority_t` is an integer compared against constants and matched with a `_` default; a Rust enum would make invalid priorities unrepresentable.
- crates/libtransmission/src/torrent_ctor.rs:237,247,315,337,407,427 — `tr_ctorMode` is used as a raw `u8` (`mode.0`) index; a two-variant enum would remove the need for the range-check items in BUG?.
- crates/libtransmission/src/torrent_ctor.rs:447,517 — `#[repr(C)]` on `tr_ctor__OptionalArgs` and `tr_ctor` is not needed, since `tr_ctor` is only handled through a pointer; it is harmless but unexplained.
- crates/libtransmission/src/torrent_ctor.rs:729-923,794 — the C entry points take `&tr_ctor`/`&mut tr_ctor`, so a NULL ctor is UB, while `tr_ctorGetDeleteSource` (794) alone takes `Option<&tr_ctor>`; the null guard is inconsistent across the family.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent_ctor.rs:237,247,249,305,315,327,337,397,407,417,427,907 — `self.optional_args_[mode.0 as usize]` is repeated 12 times; one private helper returning `&OptionalArgs` would cover all of them.
- crates/libtransmission/src/torrent_ctor.rs:88-91,104-107 — the clear-filename-and-refresh-`c_str` block is duplicated; 638-641 repeats the same pair, so a helper would serve all three.
- crates/libtransmission/src/torrent_ctor.rs:168-194,683-688 — three arms that each do `self.x = files.to_vec()`, and three near-identical `tor.set_file_priorities` calls; a loop over `(list, priority)` pairs would cover both.
- crates/libtransmission/src/torrent_ctor.rs:853-865,877-889,901-914 — `tr_ctorGetPeerLimit`, `tr_ctorGetPaused` and `tr_ctorGetDownloadDir` share one shape (read Option, copy to `setme`, return bool); one generic helper would serve all three.
- crates/libtransmission/src/torrent_ctor.rs:458-475 — `OptionalArgs::new()` duplicates `Default`; `#[derive(Default)]` removes both if `CStrTemp` implements `Default`.
- crates/libtransmission/src/torrent_ctor.rs:738 — `len == 0 ||` repeats the zero-count rule already enforced in `c_arg_slice` (lines 562-565).
- crates/libtransmission/src/torrent_ctor.rs:489-498 — five `Vec<tr_file_index_t>` fields (`wanted_`, `unwanted_`, `low_`, `normal_`, `high_`) follow the same set-and-copy pattern; a single keyed structure would be simpler.

## COMPLEXITY
- none

## REWRITE?
no — This is a thin C-ABI accessor layer over `tr_torrent_metainfo` and optional arguments; the issues are local (a mode index helper, mode/priority enums, safety contracts on the entry points), not structural.
