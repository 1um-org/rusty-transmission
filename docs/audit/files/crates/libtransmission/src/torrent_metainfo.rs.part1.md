# crates/libtransmission/src/torrent_metainfo.rs lines 1-1004
lines: 1004 | unsafe: 7

## BUG?
- crates/libtransmission/src/torrent_metainfo.rs:702 — `token_end_.offset_from(token_begin_) as usize` has no check that end is at or after begin, so a negative isize wraps to a huge length.
- crates/libtransmission/src/torrent_metainfo.rs:646,702 — `info_dict_begin_` is stored as an unbounded raw `*const [u8]` with no lifetime tie to the benc input, so it is only valid while the parsed buffer is alive; nothing in this range enforces that.
- crates/libtransmission/src/torrent_metainfo.rs:918-927 — divergence from C++ line 234: Rust rejects piece length 0 here at key-visit time with EINVAL, while upstream accepts it and rejects 0 only in finish (upstream line 552); the error now fires earlier, which can change which error is reported first.

## UNSAFE
- crates/libtransmission/src/torrent_metainfo.rs:705,804,901,909,944 — removable-with-refactor (give `MetainfoHandler` a lifetime and hold `&mut tr_torrent_metainfo` instead of the `tm_` raw pointer, or buffer the values and assign in `finish`) — all dereference `self.tm_` to read or write the parent metainfo that upstream held by reference.
- crates/libtransmission/src/torrent_metainfo.rs:702 — removable-with-refactor (store the info-dict start/end offsets as `usize` and slice the input at finish, or hold a `&'a [u8]`) — builds a slice from `token_begin_`/`token_end_` raw pointers.
- crates/libtransmission/src/torrent_metainfo.rs:920 — removable-with-refactor (return `Result`/error from `Int64` instead of writing through `context.error`) — dereferences the raw `context.error` pointer to set the error.

## RUSTIFY
- crates/libtransmission/src/torrent_metainfo.rs:382-392 — integer-as-enum: `BasenameFormat` is a `u8` newtype with associated consts; use a `#[repr(u8)] enum`.
- crates/libtransmission/src/torrent_metainfo.rs:608-630 — integer-as-enum: `MetainfoHandler__State` is a `u8` newtype with associated consts; use a plain enum.
- crates/libtransmission/src/torrent_metainfo.rs:646 — raw fat pointer stands in for C++ `string_view`; use a lifetime-carrying `&'a [u8]` or an offset range.
- crates/libtransmission/src/torrent_metainfo.rs:331,341,351,407 — C++ operator name leaks into the API (`operator_string_view()`); use a normal `as_str`/`as_bytes`-style accessor.
- crates/libtransmission/src/torrent_metainfo.rs:689 — `operator_add_assign(&b'/')` is a C++ `+=` shim; use `push(b'/')` if `tr_pathbuf` offers it.
- crates/libtransmission/src/torrent_metainfo.rs:676-693 — optional checked with `is_none()` then `unwrap()` later; use `let Some(path_element) = ... else { return false };`.
- crates/libtransmission/src/torrent_metainfo.rs:919-923 — out-param error object with `operator_bool()` and `set(libc::EINVAL, ...)`; return a Result with an error value instead of an errno integer.
- crates/libtransmission/src/torrent_metainfo.rs:93,227,236,245 — getters return `&Vec<u8>`; return `&[u8]`.
- crates/libtransmission/src/torrent_metainfo.rs:297 — `date_created()` returns `&i64` for a `Copy` value; return `i64`.
- crates/libtransmission/src/torrent_metainfo.rs:660-1000 — PascalCase handler methods (`Key`, `StartDict`, `Int64`, ...) mirror C++ naming; keep only if the `benc` handler trait requires them.

## DRY / YAGNI / KISS
- crates/libtransmission/src/torrent_metainfo.rs:329-351 — `torrent_file`, `magnet_file`, `resume_file` are the same body differing only in directory and suffix; also duplicated by `make_filename__2` at 402-409.
- crates/libtransmission/src/torrent_metainfo.rs:72-99,122-220 — about 18 one-line forwarders to `files()` or `block_info()`; callers could use the underlying type directly if the wrappers are not needed.
- crates/libtransmission/src/torrent_metainfo.rs:40-483 — each method sits in its own `impl tr_torrent_metainfo` block; one block would do.
- crates/libtransmission/src/torrent_metainfo.rs:206,405 — overload-mangled names `piece_size__2` and `make_filename__2`; use distinct meaningful names.
- crates/libtransmission/src/torrent_metainfo.rs:639-654 — `let mut this = Self{...}; this` can be a direct `Self { ... }` return.
- crates/libtransmission/src/torrent_metainfo.rs:660-665 — `Key` only forwards to `self.base.Key`; the wrapper adds nothing.
- crates/libtransmission/src/torrent_metainfo.rs:963-976 — a 14-term `||` chain of path predicates with an empty body; a static list of key paths would be clearer.

## COMPLEXITY
- `MetainfoHandler::Int64`, lines 860-1000 — about 30 branch points, including the 14-term predicate chain at 963-976 and nested if/else at 872-895.
- `MetainfoHandler::EndDict`, lines 736-792 — about 8 branches.
- `MetainfoHandler::StartDict`, lines 670-730 — about 8 branches, with nested if at 674.
- `MetainfoHandler::EndArray`, lines 829-854 — about 5 branches.
- `MetainfoHandler::StartArray`, lines 798-823 — about 4 branches.
- `fix_webseed_url`, lines 557-572 — 2 branches.

## REWRITE?
no — this is a mechanical port of a state-machine handler; targeted refactors (drop the `tm_` raw pointer, replace integer enums, collapse forwarders and the duplicate filename helpers) are enough.
