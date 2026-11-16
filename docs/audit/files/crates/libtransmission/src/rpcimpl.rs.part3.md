# crates/libtransmission/src/rpcimpl.rs lines 2648-4002
lines: 1355 | unsafe: 40

## BUG?
- crates/libtransmission/src/rpcimpl.rs:2821 — the `INSUFFICIENT_SPACE` arm doubles the buffer with no cap on decompressed size, so a hostile gzip body can grow memory without bound (upstream line `content.resize(content.size() * 2)` has the same shape).
- crates/libtransmission/src/rpcimpl.rs:3058 — the result of `set_metainfo(body, None)` is discarded (same as upstream line `data->ctor.set_metainfo(body);`), so a parse failure only surfaces later as a generic CORRUPT_TORRENT.
- crates/libtransmission/src/rpcimpl.rs:3127 — `val as tr_file_index_t` (i64 to u32) silently wraps negative or oversized file indices instead of rejecting them.
- crates/libtransmission/src/rpcimpl.rs:3202 — `val as u16` for `peer_limit` wraps out-of-range values silently rather than validating them.
- crates/libtransmission/src/rpcimpl.rs:3210 — `tr_priority_t(val as i8)` has no range check, so an out-of-range priority is truncated and accepted (e.g. 256 becomes 0).
- crates/libtransmission/src/rpcimpl.rs:3298 — `val as tr_piece_index_t` truncates the sequential-download piece index without a range check.
- crates/libtransmission/src/rpcimpl.rs:3431 — `group.as_deref().unwrap()` panics if a bandwidth-group entry is None, with no error path.
- crates/libtransmission/src/rpcimpl.rs:3702,3742,3802,3822 — `val as usize` on an i64 alt-speed/alt-time value wraps a negative input to a huge limit instead of rejecting it (upstream passes `*val` as size_t implicitly).
- crates/libtransmission/src/rpcimpl.rs:3762 — `tr_sched_day(val as u8)` truncates the day value (256 becomes 0) without validation.
- crates/libtransmission/src/rpcimpl.rs:3862 — `val as i32` truncates the anti-brute-force threshold from i64 without validation.

## UNSAFE
- crates/libtransmission/src/rpcimpl.rs:2783,2789,2803 — FFI-required — libdeflate C API (allocate, free, gzip decompress); no pure-Rust equivalent is used here.
- crates/libtransmission/src/rpcimpl.rs:2657,2719,2863,2917,2925,3327,3425,3482,3566,3582,3585,3588,3595 — removable-with-refactor (handler parameters take `&tr_session` / `&mut tr_session` instead of `*mut tr_session`; `fetch`, `configDir`, `blocklistUrl`, `bandwidthGroups`, `getBandwidthGroup`, `stats`, `piece_speed` take `&self`/`&mut self`) — the raw pointer exists only to call methods on a session the dispatcher already owns.
- crates/libtransmission/src/rpcimpl.rs:2674,2683,2738,2899,2947,2968,2978,2986,2989,2999,3058,3061,3069,3155,3168,3275,3363 — removable-with-refactor (pass `&mut tr_rpc_idle_data` through the web callback, and have `tr_rpc_idle_done` take `&mut`, instead of a `void*` user_data cast to `*mut`) — the raw idle-record pointer is only needed because the record crosses the C-style callback.
- crates/libtransmission/src/rpcimpl.rs:2757,3044 — removable-with-refactor (`tr_webGetResponseStr` returns `&'static [u8]` rather than `*const c_char`, so `cstr_to_sv` and its unsafe block go away) — the returned string is a static literal.
- crates/libtransmission/src/rpcimpl.rs:3107 — removable-with-refactor (`tr_urlParse` returns the scheme as a borrowed slice, not a raw pointer) — the scheme is dereferenced only for a string comparison.
- crates/libtransmission/src/rpcimpl.rs:3574 — removable-with-refactor (`session.torrents()` yields `&tr_torrent` so `is_running(&self)` needs no raw deref) — the closure dereferences a `*mut tr_torrent` only to call a getter.
- crates/libtransmission/src/rpcimpl.rs:3094 — removable-with-refactor (own the request record as a `Box` through the callback rather than `Box::into_raw` at 3311 and `Box::from_raw` here) — manual ownership transfer across the fetch callback.
- crates/libtransmission/src/rpcimpl.rs:3676,3678 — removable-with-refactor (replace the `UnsafeGlobal` accessor map with a `thread_local!` RefCell or store the accessor table on the session) — global mutable state with an aliasing-sensitive raw pointer return.

## RUSTIFY
- crates/libtransmission/src/rpcimpl.rs:2648 — `*mut tr_session` and `*mut tr_rpc_idle_data` parameters (also 2909, 2933, 3139, 3409, 3466, 3543) could be references, which would remove most of the unsafe derefs in this chunk.
- crates/libtransmission/src/rpcimpl.rs:2771,2821,2842 — buffer is grown by hand with a libdeflate result-code sentinel loop; a streaming gzip decoder returning `Result` would replace the loop.
- crates/libtransmission/src/rpcimpl.rs:2870,2895-2901 — out-param `tr_error` plus a temp-file round trip (save `blocklist.tmp`, then reload by path); `Result` and passing the bytes directly would remove both.
- crates/libtransmission/src/rpcimpl.rs:3155,3168,3275,3363 — errors are reported through `tr_rpc_idle_done(idle_data, code, ...)` followed by early `return`; a handler returning `Result<_, RpcError>` would centralize reporting.
- crates/libtransmission/src/rpcimpl.rs:3409,3466,3656 — `(Error::Code, Vec<u8>)` tuple used as the error channel (`ErrorInfo`); a typed `Result` error would replace it.
- crates/libtransmission/src/rpcimpl.rs:3665,3999 — `SessionSetter` takes an `&mut ErrorInfo` out-param (written at 3999); returning `Result<(), ErrorInfo>` would be idiomatic.
- crates/libtransmission/src/rpcimpl.rs:3613-3630 — manual index loop terminated by an empty-string sentinel; `(0..).map(|i| units.display_name(i)).take_while(|s| !s.is_empty())` collects the same vector.
- crates/libtransmission/src/rpcimpl.rs:3670-3678 — global static map returned as a raw pointer (see UNSAFE); a `thread_local!` or a session field removes the global.
- crates/libtransmission/src/rpcimpl.rs:3762 — integer-as-enum: `tr_sched_day(val as u8)` from an i64 with no validation; a `TryFrom` over the day enum would reject bad input.

## DRY / YAGNI / KISS
- crates/libtransmission/src/rpcimpl.rs:3656-3658 — `error_none` const has no use in this file or elsewhere in the crate; dead code.
- crates/libtransmission/src/rpcimpl.rs:2909 — `args_in` parameter of `blocklistUpdate` is unused; drop it or prefix `_`.
- crates/libtransmission/src/rpcimpl.rs:3688-3982 — about 19 near-identical `map.entry(KEY).or_insert((getter, Some(setter)))` blocks, each repeating the same getter/setter shape; a macro or a `(key, getter, setter)` table would collapse them.
- crates/libtransmission/src/rpcimpl.rs:3214-3262 — five identical blocks (`find_if::<Vector>` then `file_list_from_list` then a `ctor.set_file_*` call) differing only in the setter; a loop over a small table removes four copies.
- crates/libtransmission/src/rpcimpl.rs:3566-3595 — `unsafe { (*session).x() }` repeated six times, each with its own SAFETY comment; one `let session = unsafe { &*session };` hoisted at the top covers all.
- crates/libtransmission/src/rpcimpl.rs:2779-2792 — `LibdeflateDecompressor` struct and `Drop` impl are defined inside the loop body and a new decompressor is allocated on every iteration; hoist both out of the loop.
- crates/libtransmission/src/rpcimpl.rs:3044,3083 — `cstr_to_sv(tr_webGetResponseStr(status))` is computed twice in `onMetadataFetched`; reuse the value from 3044 in the error branch.
- crates/libtransmission/src/rpcimpl.rs:3577,3590 — `wrapping_add(7)` and `total.wrapping_sub(n_running)` hide nothing (n_running cannot exceed total); plain arithmetic is clearer.

## COMPLEXITY
- crates/libtransmission/src/rpcimpl.rs:3139 — `torrentAdd`: about 22 branch points (roughly 18 `if`/`if let`, plus `&&`, `filter`, and the error/return arms); nesting depth 2.
- crates/libtransmission/src/rpcimpl.rs:2727 — `onBlocklistFetched`: `loop` with a 3-arm `match` plus 2 `if`s and nested decompressor setup; about 7 branch points, depth 3.
- crates/libtransmission/src/rpcimpl.rs:3466 — `groupSet`: 6 `if let` branches; about 7 branch points, depth 2.
- crates/libtransmission/src/rpcimpl.rs:2648 — `portTest`: about 5 branch points, depth 3 (`if let` containing an `if`/`else if`/`else` chain).
- crates/libtransmission/src/rpcimpl.rs:3670 — `session_accessors`: low branching but about 340 lines (entries 3688-3982 are in range); a split by key group or a table would help.

## REWRITE?
no — the chunk is a faithful line-by-line port; the listed refactors (reference receivers instead of raw pointers, `Result`-returning setters, table-driven accessors) are incremental and keep parity.
