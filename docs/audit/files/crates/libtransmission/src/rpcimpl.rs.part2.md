# crates/libtransmission/src/rpcimpl.rs lines 1301-2647
lines: 1347 | unsafe: 37

## BUG?
- crates/libtransmission/src/rpcimpl.rs:2207 — `val as i8` wraps the i64 bandwidth_priority before `tr_isPriority`, so 257 becomes 1 (HIGH) and is accepted; C++ static_cast at upstream rpcimpl.cc has the same wrap.
- crates/libtransmission/src/rpcimpl.rs:2118,2159 — `id as tr_tracker_id_t` (u32) wraps out-of-range i64 ids, so id 2^32+k replaces or removes tracker k; the C++ static_cast matches.
- crates/libtransmission/src/rpcimpl.rs:2312 — `val as tr_piece_index_t` (u32) truncates before `set_sequential_download_from_piece` range-checks at line 2020, so piece 2^32+k passes as piece k.
- crates/libtransmission/src/rpcimpl.rs:2257,2355,2364,2382 — `as u16` (peer limit, idle limit) and `as u8` (idle and ratio mode) wrap silently (65537 becomes 1, -1 becomes 65535) with no range check before the setter.
- crates/libtransmission/src/rpcimpl.rs:2294,2337 — `val as usize` turns a negative download or upload limit into about 2^64, which tr_torrentSetSpeedLimit_KBps (torrent.rs:3345) accepts as a real limit.
- crates/libtransmission/src/rpcimpl.rs:2390 — `val as usize` turns a negative queue_position into usize::MAX with no sign check.
- crates/libtransmission/src/rpcimpl.rs:2399,2408,2417 — tracker_add, tracker_remove and tracker_replace assign `(err, errmsg)` without the `err == SUCCESS` gate, so a later success masks an earlier labels or file error (lost error); C++ rpcimpl.cc:1376-1386 does the same.
- crates/libtransmission/src/rpcimpl.rs:2227,2237,2246,2264,2273,2283,2309 — the gate reads one `err` shared across the whole getTorrents loop (declared once, as C++ line 1258), so after one failing torrent every later torrent silently skips labels, file wanted/priority and sequential-download updates.
- crates/libtransmission/src/rpcimpl.rs:2240,2249,2267,2276,2286,2312 — `&mut *tor` is held across set_file_dls, set_file_priorities and set_sequential_download_from_piece, which emit signals that re-enter through session raw pointers (the SAFETY comments admit it), an aliasing hazard under Stacked Borrows.

## UNSAFE
- crates/libtransmission/src/rpcimpl.rs:1671,1695 — removable-with-refactor (make_torrent_info_map/vec take `&tr_torrent` and read the stat through a safe accessor) — raw torrent pointer converted to a stat reference.
- crates/libtransmission/src/rpcimpl.rs:1674,1698 — removable-with-refactor (same signature change, torrentGet passes `&tr_torrent`) — raw torrent dereference.
- crates/libtransmission/src/rpcimpl.rs:1678,1706 — removable-with-refactor (take `&[tr_quark]` instead of pointer plus count; torrentGet already owns `keys`) — slice built from raw parts.
- crates/libtransmission/src/rpcimpl.rs:1763 — removable-with-refactor (pass `&tr_session` or `&mut tr_session` instead of `*mut`) — raw session dereference for `torrents()`.
- crates/libtransmission/src/rpcimpl.rs:1835 — removable-trivially (`names.extend(keys.iter().map(...))`) — the unsafe block wraps a safe iterator adaptor with no unsafe operation inside.
- crates/libtransmission/src/rpcimpl.rs:2221,2303,2321,2346,2355,2364,2373,2382,2427,2487 — removable-with-refactor (getTorrents yields `&mut tr_torrent` handles so each setter is a safe call) — raw torrent dereference per setter.
- crates/libtransmission/src/rpcimpl.rs:2230,2240,2249,2267,2276,2286,2312,2399,2408,2417 — removable-with-refactor (same handle change; the signal-emitting calls also need the split described in BUG?) — `&mut` derived from a raw pointer.
- crates/libtransmission/src/rpcimpl.rs:2439,2490 — removable-with-refactor (safe `&mut self` wrapper around `tr_session::rpcNotify`, session.rs:2908) — call through a raw receiver.
- crates/libtransmission/src/rpcimpl.rs:2518,2601,2607,2640 — removable-with-refactor (pass `&mut tr_rpc_idle_data` through the callback instead of casting `user_data`) — raw dereference of the idle record.
- crates/libtransmission/src/rpcimpl.rs:2537,2627 — FFI-required — tr_strerror and tr_webGetResponseStr return static C strings read through cstr_to_sv.
- crates/libtransmission/src/rpcimpl.rs:2577 — removable-with-refactor (same handle change, rename_path takes `&mut tr_torrent`) — raw dereference of torrents[0].

## RUSTIFY
- crates/libtransmission/src/rpcimpl.rs:1739,1861,1911,1930,1995,2014,2033,2055,2093,2143,2186,2453 — `(Error::Code, Vec<u8>)` and `(Vec, Error::Code, Vec<u8>)` tuples use an empty Vec as the success sentinel; `Result<T, JsonRpcError>` with `?` replaces them.
- crates/libtransmission/src/rpcimpl.rs:1668,1692,1723 — raw `*mut tr_torrent` plus `*const tr_quark` with a count; `&tr_torrent` and `&[tr_quark]` state the same contract.
- crates/libtransmission/src/rpcimpl.rs:1947-1953 — `resize` followed by a manual `next` counter loop is `(0..n_files).collect()`.
- crates/libtransmission/src/rpcimpl.rs:1771-1775 — a for loop pushing mapped values into a Vec is `ids.iter().map(...).collect()`.
- crates/libtransmission/src/rpcimpl.rs:2107-2123 — manual index loop with step 2 and wrapping_add is `urls_vec.chunks_exact(2)`.
- crates/libtransmission/src/rpcimpl.rs:2462-2473 — `is_none()` then `unwrap()` is `let Some(location) = ... else { return ... }`.
- crates/libtransmission/src/rpcimpl.rs:2571-2575 — a Box around a non-capturing closure that only forwards to a fn; pass the fn item if the callback type allows it.
- crates/libtransmission/src/rpcimpl.rs:2207,2257,2312,2355,2364,2382 — narrowing `as` casts; `try_from` makes the range check explicit and removes the wraps listed above.
- crates/libtransmission/src/rpcimpl.rs:1795-1804 — nested `if let` / `if` pairs collapse to `if let Some(key) = tr_quark_lookup(field_sv).filter(|&k| isSupportedTorrentGetField(k))`.
- crates/libtransmission/src/rpcimpl.rs:1701-1704 — `Vec::new()` followed by `reserve` is `Vec::with_capacity(field_count)`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/rpcimpl.rs:1386,1417-1660 — the supported-key set is written twice (OR-pattern in isSupportedTorrentGetField and the arms of make_torrent_field); a key added to one and not the other is caught only by the debug TR_ASSERT at 1413.
- crates/libtransmission/src/rpcimpl.rs:1668-1688,1692-1715 — make_torrent_info_map and make_torrent_info_vec repeat the same stat, torrent and slice setup and loop; one helper with two collectors covers both.
- crates/libtransmission/src/rpcimpl.rs:2055-2089,2093-2139,2143-2179 — add_tracker_urls, replace_trackers and remove_trackers repeat clone, baseline, compare and set; one helper taking the edit closure covers all three.
- crates/libtransmission/src/rpcimpl.rs:2227-2288 — seven `if let (Some(val), true) = (find, err == SUCCESS)` blocks repeat the same gated call, and priority_high, priority_low and priority_normal (2264-2288) differ only in the TR_PRI constant; a table of (key, fn, arg) removes most of it.

## COMPLEXITY
- crates/libtransmission/src/rpcimpl.rs:2186 — torrentSet, about 30 branches: the getTorrents loop, about 22 `if let` setters, 7 `err == SUCCESS` gates and a nested priority check.
- crates/libtransmission/src/rpcimpl.rs:1408 — make_torrent_field, one flat match with about 90 arms.
- crates/libtransmission/src/rpcimpl.rs:1301 — isSupportedTorrentGetField, one flat match with about 90 alternatives.
- crates/libtransmission/src/rpcimpl.rs:1739 — torrentGet, about 10 branches, nesting depth 4 at 1795-1799.
- crates/libtransmission/src/rpcimpl.rs:1861 — make_labels, about 5 branches with two early returns.
- crates/libtransmission/src/rpcimpl.rs:2585 — onPortTested, about 6 branches.

## REWRITE?
no — this is a line-by-line port with per-line SAFETY notes; the fixes (checked narrowing, borrowed torrent handles, one err-gating helper) are local refactors.
