# crates/libtransmission/src/torrent_magnet.rs
lines: 856 | unsafe: 7

## BUG?
- crates/libtransmission/src/torrent_magnet.rs:288 — `metadata_.resize(size as usize, 0)` allocates the peer-declared size with no upper bound, because `is_valid_metadata_size` (L59-61) only checks `size > 0`.
- crates/libtransmission/src/torrent_magnet.rs:641,681 — `set_metadata_piece` only asserts `data` is non-null (TR_ASSERT, L641), so in release builds a null `data` with `len > 0` reaches `slice_from_raw_parts` at L681, which is UB.
- crates/libtransmission/src/torrent_magnet.rs:843-846 — the safe `pub fn tr_torrentGetMagnetLink` dereferences a raw `*const tr_torrent` with no null check and no `unsafe` marker, so a safe caller can trigger UB.
- crates/libtransmission/src/torrent_magnet.rs:852-854 — `buf: *mut c_char` goes to `tr_strv_to_buf` with no null check, so `buf == null` with `buflen > 0` is UB.
- crates/libtransmission/src/torrent_magnet.rs:725-733 — the session-thread closure dereferences the raw `session` and torrent pointers later on the session thread, with nothing guaranteeing the session outlives the queued task; the only check is the null test at L730.
- crates/libtransmission/src/torrent_magnet.rs:530,541,565 — `metadata_download_` and `info_dict_v` are `.unwrap()`ed without a local check, so `use_new_metainfo` panics if called with no download (guarded only by the caller at L611).

## UNSAFE
- crates/libtransmission/src/torrent_magnet.rs:565 — removable-with-refactor (make `tr_variantDictAddDict` return `&mut tr_variant`, or use the safe variant dict API) — the raw pointer from the dict-add helper is dereferenced only to pass into `tr_variantMergeDicts`.
- crates/libtransmission/src/torrent_magnet.rs:681,684 — removable-with-refactor (take `&[u8]` in `set_metadata_piece` and use `copy_from_slice`) — the raw slice and `copy_n` exist only because the parameter is `*const c_void` plus `len`.
- crates/libtransmission/src/torrent_magnet.rs:725,729,733 — removable-with-refactor (pass a session/torrent handle or `Arc` instead of raw pointers) — raw session and torrent pointers are dereferenced inside a queued closure.
- crates/libtransmission/src/torrent_magnet.rs:846 — removable-with-refactor (take `&tr_torrent`, keeping the raw deref only in an `extern "C"` wrapper if one depends on it) — raw deref of `tor` inside a Rust function that is not marked `unsafe`.

## RUSTIFY
- crates/libtransmission/src/torrent_magnet.rs:400 — `use_metainfo_from_file` takes `filename_in: *const c_char`; a `&Path` or `&CStr` parameter would remove the raw pointer.
- crates/libtransmission/src/torrent_magnet.rs:404 — a Rust path is converted to a C string via `shim::c_str(...).as_ptr()` only to call `tr_sys_path_copy`; `std::fs::copy` with `Result` would avoid it.
- crates/libtransmission/src/torrent_magnet.rs:518,548-551,583,620-621 — `error: Option<&mut tr_error>` out-param with sentinel reset (`serde.error_ = tr_error::new()`) and `operator_bool()` checks; `Result<(), tr_error>` is the idiomatic form.
- crates/libtransmission/src/torrent_magnet.rs:368,385 — a separate `Seek` followed by `read_exact` on the same handle; `FileExt::read_exact_at` removes the seek and its error branch.
- crates/libtransmission/src/torrent_magnet.rs:377-381 — hand-rolled "min of MetadataPieceSize and remaining bytes" ternary; `std::cmp::min` states it directly.
- crates/libtransmission/src/torrent_magnet.rs:252-260 — `resize_with` followed by a manual `while` loop with a counter to fill each `piece`; a single `(0..n).map(...).collect()` replaces both.
- crates/libtransmission/src/torrent_magnet.rs:495-499 — manual `while` loop with a counter to build the webseed vector; `iter().map(...).collect()` is the idiomatic form.
- crates/libtransmission/src/torrent_magnet.rs:721-725 — raw session pointer wrapped in `AssertSend` and captured for the session thread; an `Arc` or handle would remove the unsafe `Send` reasoning.
- crates/libtransmission/src/torrent_magnet.rs:729-730 — `torrents().get(id)` returns a raw pointer with null as the not-found sentinel; `Option` expresses it.
- crates/libtransmission/src/torrent_magnet.rs:843-855 — C-style output buffer (`*mut c_char` + `buflen` + `usize` return) in `tr_torrentGetMagnetLinkToBuf`; a `&mut [u8]` parameter would remove the raw pointer.
- crates/libtransmission/src/torrent_magnet.rs:104,150 — `#[repr(C)]` on `tr_metadata_download` (which holds `Vec`/`VecDeque`) and its node type is unnecessary unless these cross an FFI boundary.
- crates/libtransmission/src/torrent_magnet.rs:234-239 — hand-rolled `div_ceil` mirroring `lldiv` quotient/remainder; `(n + d - 1) / d` or unsigned `div_ceil` after a positivity check is the idiomatic form.
- crates/libtransmission/src/torrent_magnet.rs:106,115,150 — C++-style snake_case names with `__` separators (`tr_metadata_download__metadata_node`) and a `MetadataPieceSize` CamelCase `const`; Rust naming would drop the C++ scaffolding.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent_magnet.rs:110-119 — `impl Default` just calls `new()`, which duplicates what `#[derive(Default)]` on the node struct provides.
- crates/libtransmission/src/torrent_magnet.rs:411-412,590-591 — the identical `tr_sys_path_remove__2(&self.magnet_file(), None)` pair is duplicated; a helper would name it once.
- crates/libtransmission/src/torrent_magnet.rs:444-467 — three identical `if !val.is_empty() { top.try_emplace(...) }` blocks for comment, source and creator; a loop over key/value pairs removes the repetition.
- crates/libtransmission/src/torrent_magnet.rs:43,129,131,280,364,374,378,678 — `MetadataPieceSize` is declared `i32` (L43) but cast to `i64` or `usize` at every use site; picking one integer type removes the casts.
- crates/libtransmission/src/torrent_magnet.rs:56-93,123-135,247-263,268-293 — each C++ member sits in its own `impl tr_metadata_download` block; merging them into one `impl` is simpler.
- crates/libtransmission/src/torrent_magnet.rs:729 — `let mut tor` is never reassigned.

## COMPLEXITY
- crates/libtransmission/src/torrent_magnet.rs:518 `use_new_metainfo` — about 6 branches (sha check, parse failure, error out-param, parse_benc failure, save failure, assert), nesting depth 3.
- crates/libtransmission/src/torrent_magnet.rs:327 `get_metadata_piece` — about 7 branches (has_metainfo, piece range, open, seek error, piece-length ternary, read_exact, assert).
- crates/libtransmission/src/torrent_magnet.rs:438 `build_metainfo_except_info_dict` — 6 conditionals (comment, source, creator, date, announce list, webseeds) plus an inner loop.
- crates/libtransmission/src/torrent_magnet.rs:701 `tr_torrent::set_metadata_piece` — 3 branches, nested `if let` (depth 3) around a closure.
- crates/libtransmission/src/torrent_magnet.rs:639 `tr_metadata_download::set_metadata_piece` — 4 branches (range, length, find, completion), depth 2.

## REWRITE?
no — the translation is faithful; the problems are local (raw-pointer boundaries, error out-params, C buffers) and fixable with refactors, not a rewrite.
