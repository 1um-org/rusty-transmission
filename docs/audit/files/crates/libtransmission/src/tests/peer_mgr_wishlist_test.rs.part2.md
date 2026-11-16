# crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs lines 1256-2414
lines: 1159 | unsafe: 18

## BUG?
- none

## UNSAFE
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1407,1409,1534,1536,1636,1638,1759,1761,1879,1881,1999,2001,2122,2124,2222,2224,2346,2348 — removable-with-refactor (give Wishlist a shared `&MockMediator` handle, since every mock field is a RefCell, instead of a raw pointer from `&raw mut`) — test-only aliasing to mirror the C++ reference; no FFI need, but the signal-callback side may still require a pointer.

## RUSTIFY
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1279,1387,1514,1616,1747,1867,1979,2110,2202,2334 — manual `while i < mediator.piece_count()` with `i = i.wrapping_add(1)`; use `for i in 0..mediator.piece_count()`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1308,1337,1437,1466,1570,1667,1694,1782,1811,1902,1931,2025,2054,2152,2249,2278,2384 — `let mut run: i32 = 0; while run < NumRuns { ... run += 1 }`; use `for _ in 0..NumRuns`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2359,2404 — manual `while` index loops with `wrapping_add`; use `for i in 0..=n` and `for i in 0..250`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1325,1327,1354,1356,1358,1454,1456,1483,1485,1586,1587 (and every other `count__2(...)` call) — C++ overload emulated by a mangled name `count__2`; a named helper or a `count_range` method reads better.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1418,1647,2136 — `&x as *const tr_bitfield` passed through the signal `emit` tuple; take references or `Option<&_>` in the signal layer.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1418,1540,1542,1544,1554,1647,1765,1886,2006,2128,2136,2228,2352,2365 — `null_mut()` used as the "no peer" sentinel in signal args; use `Option`.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1295,1424,1557,1654,1769,1889,2012,2139,2236,2371 — `&mut PeerMgrWishlistTest::PeerHasAllPieces` passes a `&mut` to a fn item; pass the function by value or `&` instead.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1269-1292,1377-1400,1504-1527,1606-1629,1729-1749,1849-1869,1969-1992,2092-2112,2192-2215,2316-2335 — the same three-piece mediator setup (block_span_ inserts, client_wants loop, piece_replication inserts) is copied into all 10 tests; one helper `make_mediator(this, replication)` removes it.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1315-1321,1344-1350,1444-1450,1473-1479,1577-1583,1674-1678,1701-1705,1789-1795,1818-1824,1909-1915,1938-1944,2032-2038,2061-2067,2159-2165,2256-2262,2285-2291,2391-2397 — the "fill a bitfield from spans" loop is copied 17 times; one helper covers all of them.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1264-1297,1372-1426,1499-1559,1601-1656,1724-1771,1844-1891,1964-2014,2087-2140,2187-2238,2311-2373 — each test re-declares an almost identical `get_spans` closure; a shared helper taking the emit action as a parameter removes the duplication.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1409,1536,1638,1761,1881,2001,2124,2224,2348 — `let med = unsafe { &*mediator_ptr };` is never used; it is dead code with an unused unsafe block.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1264,1372,1499,1601,1724,1844,1964,2087,2187,2311 — `let mut get_spans` closure is never mutated, so the `mut` is unneeded.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1305,1434,1567,1664,1779,1899,2022,2149,2246,2381 — `const NumRuns: i32 = 1000;` is redefined in each test; hoist to one module-level constant.

## COMPLEXITY
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1260 (prefersRarerPieces) — about 5 branches (2 run loops, 1 piece loop, 2 span loops), nesting depth 3.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:2307 (gotRejectResetsBlock) — about 5 branches (run loop, reject loop in closure, span loop, 250-block loop), nesting depth 3; the deepest test in this chunk.
- crates/libtransmission/src/tests/peer_mgr_wishlist_test.rs:1368,1495,1597,1720,1840,1960,2083,2183 — each about 4 to 5 branches with the same nesting pattern as the two above.

## REWRITE?
no — this is a faithful mechanical port of the C++ wishlist tests; the issues are duplicated setup and C++-style loops, fixable with helpers and `for` loops without changing what is tested.
