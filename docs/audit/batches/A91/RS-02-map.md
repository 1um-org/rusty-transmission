# RS-02 map (peer_mgr.rs at port 34b6d4e3; line numbers at that commit)

Scope: crates/libtransmission/src/peer_mgr.rs only. peer_common.rs, peer_mgr_wishlist.rs and tests/peer_mgr_wishlist_test.rs, tests/tr_peer_info_test.rs are not in the granted files: their items are rests.
Rule used: `//|` lines never move or get deleted; only the Rust under them changes. A change that needs a `//|` block to be restructured is skipped.

| # | Item | Lines | Verdict |
|---|------|-------|---------|
| 1 | `Ord`/`Eq` for `tr_pex`, `sort_unstable()` for the final pex sort | 1173-1205, 4778 | DO (partial_cmp keeps `compare()` as its body; `compare`/`operator_lt` stay for the `//|` text) |
| 2 | `compare()->i32` functors to `Ordering` fns replacing the four bool-to-Ordering adapters | 4747, 5631, 6081, 6138, 6388 | DO: `compare(a,b).cmp(&0)` (antisymmetric compares) |
| 3 | `select_nth_unstable_by` + sort of prefix for full-sort-then-truncate (DEV peer_mgr.300/350/351/401/403 keep their set/order guarantee) | 4747, 6081, 6138, 6388, 6861 | DO: one private helper `partial_sort_by(v, n, cmp)` |
| 4 | `#[repr(C)]` drop (no `extern "C"`/`no_mangle`/`offset_of`/`transmute` in the file) | 1040, 1231, 1563, 3870, 5485, 6306, 6751 | DO |
| 5 | `pex_flags`/`set_pex_flags`: u8 bit-ops instead of `as i32`, `if let` instead of `is_some()+unwrap()` | 703-840, 906, 1242, 1676-1678 | DO |
| 5b | one `(flag, getter, setter)` table for pex flags | 703-840 | SKIP: the table would replace the per-flag `//|` if/else blocks (D-19050) |
| 6 | `tr_peer_info` constructors: private `base(..)` literal | 108-175 | DO (the `//|` lines of both constructors stay in place; only the struct literal is shared) |
| 7 | counters: one helper for the `known_peer_from_count` borrow-then-borrow_mut dance, one for the pool erase and decrement | 2290, 3248, 3266, 3272, 3343 | DO (same wrapping/saturating semantics) |
| 8 | manual `while` loops to `for` | 1861, 1872, 2697, 4532, 4908, 5009, 5329, 5377, 5699 | DO where braces allow, else SKIP (listed in note) |
| 9 | `rechokeUploads`: `rand_pool` of indices instead of `*mut ChokeData` (removes 2 unsafe) | 5699-5720 | DO |
| 10 | `rechokeUploads` split of the optimistic pick into its own fn | 5534-5740 | SKIP: moves `//|` lines out of the function (D-19050) |
| 11 | `get_peer_stats` flag builder: one `push_flag` helper instead of the repeated two-line store | 5160-5250 | DO; the table-of-predicates form is SKIP (moves/merges `//|` blocks) |
| 12 | `on_handshake_done` `admit()` split | 4144-4300 | SKIP: the guard chain is interleaved with `//|` lines and side effects (D-19050) |
| 13 | `get_peer_candidates` hoist of guards | 6727-6870 | SKIP: same reason; sort/truncate part is item 3 |
| 14 | `candidate_list_upkeep` split | peer_mgr_wishlist.rs | REST: file not granted |
| 15 | `tr_peer_event__Type` enum | peer_common.rs:82-146 | REST: file not granted (callers in peer_mgr.rs match on the tuple struct consts) |
| 16 | `mark_all_upload_only_flag_dirty` once after the match | 2430-2530, 3073-3085 | SKIP: each call sits under its own `//|` line |
| 17 | dead code (`operator_lt`, `operator_call__2`, `CompareAtomsByUsefulness__Deref`) | 1196, 1959, 1968 | SKIP: each carries its `//|` upstream block; deleting moves `//|` lines |
| 18 | `Ord for tr_socket_address` to net.rs; null `*mut dyn` sentinel; `Vec<Box>` webseeds; `get_peer_candidates` returns Vec; typed address_type/list_mode; `get_peer_stats` Vec (torrent.rs) | various | REST: other files / ownership change (escalate) |
