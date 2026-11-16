# crates/libtransmission/src/rpcimpl.rs lines 1-1300
lines: 1300 | unsafe: 17

## BUG?
- crates/libtransmission/src/rpcimpl.rs:516 — `val as tr_torrent_id_t` truncates an i64 id to i32 (transmission.rs:61), so out-of-range ids alias real torrents; C++ line 515 narrows implicitly too, but the Rust port carries it forward unchecked.
- crates/libtransmission/src/rpcimpl.rs:616,633,650,667,697,733,796,818 — raw `*mut`/`*const` torrent pointers from `getTorrents` are passed to safe `pub fn`s (torrent.rs:3858, 5787, 4422, 5303) that dereference them, so safe code can hand them dangling pointers.
- crates/libtransmission/src/rpcimpl.rs:1106,1115,1126,1149,1182,1193 — `as_ptr() as *const c_char` on fixed `[u8; N]` fields assumes a NUL byte inside the array; `cstr_to_sv` (variant.rs:585-588) reads until NUL, so a fully filled field is read past its end.

## UNSAFE
- crates/libtransmission/src/rpcimpl.rs:450 — removable-with-refactor (carry `Box<tr_rpc_idle_data>` through the callback instead of reclaiming it from `*mut` here) — ownership is round-tripped through a raw pointer and null is never checked.
- crates/libtransmission/src/rpcimpl.rs:503 — removable-with-refactor (pass `&mut tr_session` into `getTorrents` instead of dereferencing `session` raw) — raw deref of the session at the top of the helper.
- crates/libtransmission/src/rpcimpl.rs:530 — removable-with-refactor (have `get_matching` yield `&tr_torrent` rather than `*const tr_torrent`) — raw deref inside the predicate closure.
- crates/libtransmission/src/rpcimpl.rs:597,603,700,736,765,793,823,847 — removable-with-refactor (give `tr_session::rpcNotify` (session.rs:2908, `pub unsafe fn` on raw receiver) a safe `&mut self` wrapper) — same raw-session call repeated eight times.
- crates/libtransmission/src/rpcimpl.rs:695,731,759,762 — removable-with-refactor (have `getTorrents` return borrowed torrent handles instead of raw pointers) — raw deref of `tor` for `is_running`, `activity`, `stop_soon`.
- crates/libtransmission/src/rpcimpl.rs:1059 — removable-with-refactor (store `sitename` as a borrowed `&[u8]` on the announce-parsed URL) — raw slice-pointer deref justified only by a SAFETY comment about the announce list's lifetime.
- crates/libtransmission/src/rpcimpl.rs:1177 — FFI-required — `peers` buffer is allocated by `tr_torrentPeers` (torrent.rs:5730) and must be released by `tr_torrentPeersFree` (torrent.rs:5742), so the raw pointer walk is needed.

## RUSTIFY
- crates/libtransmission/src/rpcimpl.rs:410 — `TrFormat(u8)` newtype with associated consts is an integer-as-enum; a plain `enum TrFormat { Object, Table }` fits its uses at 1723-1820.
- crates/libtransmission/src/rpcimpl.rs:86 — `Error::Code(i16)` with fourteen chained `pub const X: Code = Code(prev.0 + 1)` (lines 54-82) is an integer-as-enum; `#[repr(i16)] enum` with explicit discriminants is the idiomatic form.
- crates/libtransmission/src/rpcimpl.rs:337-345 — five-arm `i == X.0 as usize` guard chain on the variant index; a `match` on the variant (or `matches!`) states the same set directly.
- crates/libtransmission/src/rpcimpl.rs:508-552 — `add_torrent_from_var` uses a null `*mut` sentinel (510, 546) and pushes into an outer Vec; returning `Option<*mut tr_torrent>` with `flat_map`/`filter_map` removes both.
- crates/libtransmission/src/rpcimpl.rs:591 — `notifyBatchQueueChange` takes `&Vec<*mut tr_torrent>`; `&[*mut tr_torrent]` is the idiomatic parameter.
- crates/libtransmission/src/rpcimpl.rs:612,629,646,663,680,716,752,781,812,839 — every handler returns an error-code pair `(Error::Code, Vec<u8>)` where `SUCCESS` plus empty Vec is the sentinel; `Result<tr_variant__Map, Error>` replaces it.
- crates/libtransmission/src/rpcimpl.rs:684-688,720-724 — comparator built from the C++ function object `tr_torrent::CompareQueuePosition.operator_call` called twice per comparison; a plain `fn` returning `Ordering` is simpler.
- crates/libtransmission/src/rpcimpl.rs:873,917,938,971,992,1025,1087,1174,1269 — manual `let mut idx = 0; while idx != n { ...; idx += 1; }` loops; `(0..n).map(...).collect()` is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/rpcimpl.rs:683-704 — `torrentStart` and `torrentStartNow` (719-740) are identical except for the start call at 697 vs 733; one helper taking the start function removes the duplicate sort closure and loop.
- crates/libtransmission/src/rpcimpl.rs:612-672 — `queueMoveTop/Up/Down/Bottom` repeat the same getTorrents, `tr_torrentsQueueMove*`, `notifyBatchQueueChange`, SUCCESS sequence; one helper parameterised by the queue function covers all four.
- crates/libtransmission/src/rpcimpl.rs:597,603,823,847 — the same `unsafe { tr_session::rpcNotify(session, ...) }` call is repeated four times; a single safe helper would replace them.
- crates/libtransmission/src/rpcimpl.rs:864-1295 — the thirteen `make_*_vec`/`make_*` helpers repeat the reserve/push/`tr_variant::new__2(vec)` scaffolding verbatim; one generic vec-builder removes it.
- crates/libtransmission/src/rpcimpl.rs:1,104 — `use crate::*;` is imported twice in the same file.
- crates/libtransmission/src/rpcimpl.rs:612,629,646,663,680,716,752,781,812,839 — `_args_out` is unused in all ten handlers and exists only to match the dispatch signature (YAGNI if the dispatcher changes).

## COMPLEXITY
- crates/libtransmission/src/rpcimpl.rs:497 — `getTorrents`, about 8 branches; the `if let` chain at 556-581 plus the nested `if let`s in the closure.
- crates/libtransmission/src/rpcimpl.rs:508 — closure `add_torrent_from_var`, about 5 branches, nests three levels (`if let` → `if let` → `if/else`).
- crates/libtransmission/src/rpcimpl.rs:443 — `tr_rpc_idle_done`, about 5 branches, nests three levels (`if` → `if/else` → `if`).
- crates/libtransmission/src/rpcimpl.rs:322 — `is_valid_id`, 6-arm match with a 5-way OR guard.

## REWRITE?
no — the file is a mechanical port with per-line C++ references; the findings are local refactors (raw-pointer wrappers, duplicated handlers, enum/Result cleanups) and do not need a rewrite.
