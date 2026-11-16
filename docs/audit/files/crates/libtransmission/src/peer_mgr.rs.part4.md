# crates/libtransmission/src/peer_mgr.rs lines 4025-5374
lines: 1350 | unsafe: 65

## BUG?
- crates/libtransmission/src/peer_mgr.rs:4760 — `from_raw_parts_mut(tab, n_tabs)` is UB when `tab` is null and `n_tabs` is 0; the only guard is `TR_ASSERT!` at 4755, which is compiled out in release.
- crates/libtransmission/src/peer_mgr.rs:4119-4121 — the peer-info callback dereferences the raw `swarm` when invoked, so it dangles if the peer info outlives the swarm; the comment asserts this cannot happen but nothing enforces it.
- crates/libtransmission/src/peer_mgr.rs:4189 — `&mut *(*swarm).tor` creates an exclusive reference to the torrent while only the manager lock guards it; other live references to the torrent are not excluded.
- crates/libtransmission/src/peer_mgr.rs:4401 — `to_variant` puts a slice view of the local array `buf` into the returned map, which dangles after return unless `try_emplace` copies the bytes (verify in tr_variant).
- crates/libtransmission/src/peer_mgr.rs:4663 — `partial_cmp(b).unwrap()` panics if `tr_pex`'s PartialOrd returns None; upstream `std::sort` on `operator<` has no such path.
- crates/libtransmission/src/peer_mgr.rs:4684 — the Wishlist stores `&mut self.wishlist_mediator`, a pointer into the swarm; it is valid only while the swarm stays at its heap address (boxed at 4713), which the type system does not enforce.
- crates/libtransmission/src/peer_mgr.rs:4742,4855 — `*const` pointers are cast to `*mut` before calling `has_piece` and `left_until_done`; if either takes `&mut self` this is aliasing UB, and the read-only path should use `*const` or `&self`.
- crates/libtransmission/src/peer_mgr.rs:4742 — `count() as i8` wraps negative when 128 or more peers have the piece; upstream narrows the same way into `int8_t`, so this is inherited, not new.
- crates/libtransmission/src/peer_mgr.rs:4936,4960,4996,5166,5177 — trait-object and pointer upcasts keep the data address; the `optimistic == peer` address compare at 4996 and the `tr_peer__virtual` reads are correct only if the tr_peer base sits at offset 0 of tr_peerMsgs (verify).
- crates/libtransmission/src/peer_mgr.rs:5113 — `peers.clone()` snapshots the peer list before `tr_torrent::unique_lock` at 5121, so the list can change before the lock is taken; upstream copies at 5112 before its lock at 5119, so this order is inherited.
- crates/libtransmission/src/peer_mgr.rs:5137 — `into_boxed_slice` followed by `as *mut tr_peer_stat` drops the length; the caller must free with the count returned in `*setme_count`, and that deallocation contract is not visible in this range.

## UNSAFE
- crates/libtransmission/src/peer_mgr.rs:4556,4703,4722,4751,4781,4815,4887,5106 — FFI-required — exported C-ABI `tr_*` entry points take raw pointers in their signatures; one boundary conversion to `&tr_torrent` or `&tr_swarm` at entry would make the bodies safe.
- crates/libtransmission/src/peer_mgr.rs:4028,4034,4037,4040,4045,4048,4057,4064,4076,4079,4093,4107,4120,4137,4140,4148,4151,4158,4169,4178,4186,4189 — removable-with-refactor (take `&mut` handles to manager, swarm and peer io once at entry instead of dereferencing raw pointers at each use) — each deref needs a separate liveness argument today.
- crates/libtransmission/src/peer_mgr.rs:4209,4214,4224,4236,4244 — removable-with-refactor (use a `&mut tr_peerMgr` and `&mut tr_session` taken once in `tr_peerMgrAddIncoming`) — the entry point's raw-pointer signature is itself FFI-required.
- crates/libtransmission/src/peer_mgr.rs:4271,4274,4279,4286,4289,4296,4331,4370 — removable-with-refactor (take `&[tr_pex]` and `Option<&[u8]>` and iterate; removes the raw pointer walk and `add` calls).
- crates/libtransmission/src/peer_mgr.rs:4397,4401 — removable-with-refactor (write the compact address into a safe `&mut [u8]` and slice `buf[..len]` after the write).
- crates/libtransmission/src/peer_mgr.rs:4425 — removable-with-refactor (accept `&[tr_variant]` instead of `*const tr_variant` plus `n_var`).
- crates/libtransmission/src/peer_mgr.rs:4528 — removable-with-refactor (pass the blocklist reference in from the caller instead of reaching through `tor.session`).
- crates/libtransmission/src/peer_mgr.rs:4677,4682 — removable-with-refactor (give `tr_swarm` a typed `&mut` manager reference so `unique_lock` and `rechokeSoon` need no raw deref).
- crates/libtransmission/src/peer_mgr.rs:4989,4999,5008,5015,5024,5031,5040,5049,5058,5067,5074,5083,5089 — removable-with-refactor (build the flag string with safe `push` into a local buffer and copy it once into `flagStr`; removes 13 raw writes).
- crates/libtransmission/src/peer_mgr.rs:5157 — removable-with-refactor (take `&tr_torrent` and `&dyn tr_peerMsgs` and index `piece_is_interesting` safely).
- crates/libtransmission/src/peer_mgr.rs:5196 — removable-with-refactor (take `&mut tr_swarm`; the swarm is reached only through it).

## RUSTIFY
- crates/libtransmission/src/peer_mgr.rs:4554 — `address_type: u8` and `list_mode: u8` are integer-as-enum; use the typed address-family and peer-list-mode enums (the asserts at 4567-4569 already compare against them).
- crates/libtransmission/src/peer_mgr.rs:4313,4352,4454,4462 — `CompactSockAddrBytes[TR_AF_INET.0 as usize]` indexes by an enum's integer; match on the address-family enum directly.
- crates/libtransmission/src/peer_mgr.rs:4319-4336,4358-4375 — C-style `for` loops written as `while` with `wrapping_add`; `(0..n).map(...).collect()` removes the manual index and the separate `vec![..; n]` fill.
- crates/libtransmission/src/peer_mgr.rs:4766-4772,4864-4873,5174-5183,5219-5223 — C-style `for` loops written as `while` with `i = i.wrapping_add(1)`; use `for i in 0..n`.
- crates/libtransmission/src/peer_mgr.rs:4926 — `display_name(ptr, len)` writes into a fixed C char array as an out-buffer; return a `String` and copy at the FFI boundary.
- crates/libtransmission/src/peer_mgr.rs:5064,5071 — `stats.from == TR_PEER_FROM_DHT.0` compares the raw integer; compare the typed peer-from enum.
- crates/libtransmission/src/peer_mgr.rs:5104-5137 — `Box::into_raw(into_boxed_slice())` with the length returned through the `setme_count` out-param is manual memory transfer; build a `Vec` internally and let only the C shim do the raw conversion.
- crates/libtransmission/src/peer_mgr.rs:5327-5336 — `ChokeData` is `#[repr(C)]` with a raw `*mut dyn tr_peerMsgs__virtual`, a 3-way `compare()` returning `i32`, and an `operator_lt` wrapper; it is not shown to cross FFI, so a plain struct with `Ord`/`PartialOrd` derived from a key fits better.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mgr.rs:4245 — `contains_key` is already checked at 4224 before this `else` branch, so the check at 4245 is redundant; the stale upstream `try_emplace` comment at 4237-4242 can go with it.
- crates/libtransmission/src/peer_mgr.rs:4311-4341 and 4350-4380 — `from_compact_ipv4` and `from_compact_ipv6` are the same loop with a different size and parser; one generic helper covers both.
- crates/libtransmission/src/peer_mgr.rs:4989-5089 — twelve identical `unsafe { *pch = X; pch = pch.add(1); }` blocks; a single push helper removes them.
- crates/libtransmission/src/peer_mgr.rs:4624-4643 — `sort_unstable_by` sorts the whole `infos` list then truncates to `n`, where upstream is a `partial_sort` of the top `n`; the comparator is also invoked up to twice per comparison (4634, 4636). A top-n selection with one comparator call is enough.
- crates/libtransmission/src/peer_mgr.rs:5112-5113 — cloning the full peer list on every stats call only to release it before the lock is taken; if the elements are pointers, borrowing under the lock avoids the copy (ordering concern is in BUG?).
- crates/libtransmission/src/peer_mgr.rs:5289-5325 — `compare()` and `operator_lt` are two entry points for the same ordering; keep one.

## COMPLEXITY
- on_handshake_done — line 4025 — about 17 branch points (if/else-if chain, `||`, `&&`), nesting depth 3-4 inside `if`/`else if` blocks.
- get_peer_stats — line 4914 — about 14 branch points in the flag builder (4984-5083), depth 2.
- tr_peerMgrGetPeers — line 4552 — about 9 branch points (list-mode `if`, two loops, type test), depth 3.
- tr_peerMgrGetDesiredAvailable — line 4813 — about 8 branch points (`||` chain at 4823, swarm check, `has_all`, `&&` in the loop), depth 2.
- tr_pex::from_variant — line 4413 — about 7 branch points (two `continue`-style checks, 3-arm match, labeled block), depth 2.
- tr_peerMgrAddPex — line 4266 — about 6 branch points (loop plus a 4-operand `&&` chain), depth 2.
- tr_peerMgrAddIncoming — line 4203 — about 5 branch points (three-way chain plus nested unsafe `if`), depth 3.

## REWRITE?
no — the port is a faithful line-by-line mirror; the issues are local (raw-pointer handling, the flag builder, duplicated compact-address code, and the sort) and can be fixed by refactoring the listed items without rewriting the functions.
