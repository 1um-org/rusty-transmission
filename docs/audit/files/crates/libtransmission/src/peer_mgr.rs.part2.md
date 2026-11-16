# crates/libtransmission/src/peer_mgr.rs lines 1414-2713
lines: 1300 | unsafe: 32

## BUG?
- crates/libtransmission/src/peer_mgr.rs:1418 — `Ord::cmp` maps a `partial_cmp` of `None` to `Equal`, so incomparable socket addresses would silently collapse distinct keys in the `BTreeMap` connectable pool (line 1990).
- crates/libtransmission/src/peer_mgr.rs:1486 — `timer_maker: *mut (dyn TimerMaker + 'static)` forces a `'static` bound that the C++ `TimerMaker&` does not have, so callers with a shorter-lived timer maker cannot construct the mediator safely.
- crates/libtransmission/src/peer_mgr.rs:1536 — `timer_maker(&mut self)` returns `&mut *self.timer_maker_` with a lifetime unrelated to `self`, so the caller can hold a `&mut` that outlives or aliases the mediator.
- crates/libtransmission/src/peer_mgr.rs:2124 — observer argument is `*const tr_bitfield` where the C++ passes `tr_bitfield const&`; the gap comments at 2123/2130/2137 acknowledge this, and the pointer is only valid for the duration of the emit.
- crates/libtransmission/src/peer_mgr.rs:2285 — `webseed.as_ref().unwrap()` panics if any `webseeds` slot is `None` (the field is `Vec<Option<Box<...>>>`, line 3310), whereas the C++ `unique_ptr` is never null.
- crates/libtransmission/src/peer_mgr.rs:2285 — `count() as u16` silently wraps above 65535; C++ implicit narrowing gives the same result, so this is faithful but unchecked.
- crates/libtransmission/src/peer_mgr.rs:2447 — `self as *mut Self` is taken from `&mut self`, then `self` is reborrowed at 2451 and 2453; the closure at 2449 later dereferences that raw pointer, which is a Stacked Borrows hazard. Capturing `tor` (or a handle to the session) instead avoids it.
- crates/libtransmission/src/peer_mgr.rs:2498 — `&mut (*msgs).base_peer_msgs_mut().base` creates a `&mut` into the peer from the same raw `msgs` pointer that the same callback reads through shared derefs at 2482 and 2587, an aliasing risk.

## UNSAFE
- crates/libtransmission/src/peer_mgr.rs:1463,1502,1513,1523,1536 — removable-with-refactor (give `HandshakeMediator` a lifetime parameter and hold `&'a tr_session`, `&'a tr_torrents`, `&'a mut dyn TimerMaker` instead of raw pointers) — raw deref of long-lived C++-style back-pointers, no FFI need.
- crates/libtransmission/src/peer_mgr.rs:2003 — removable-with-refactor (pass the torrent reference explicitly to the mediator constructor instead of reading `(*swarm).tor` through a raw pointer) — raw read of a swarm field during construction.
- crates/libtransmission/src/peer_mgr.rs:1793 — removable-trivially (`for p in buf.iter_mut() { *p = p.to_be(); }`) — the raw out-pointer and the copy of `buf` are unnecessary.
- crates/libtransmission/src/peer_mgr.rs:1823,1826,1829,1854,1867,1870 — removable-with-refactor (use `&mut [u8]` slices with `split_at_mut` and indexing instead of pointer offsets into `buf`) — manual pointer arithmetic that slices make checked.
- crates/libtransmission/src/peer_mgr.rs:1885,1891 — removable-with-refactor (macros take `&tr_swarm`/`&tr_torrent` references instead of dereferencing a raw swarm pointer inline) — raw deref of swarm and torrent in logging macros.
- crates/libtransmission/src/peer_mgr.rs:1968,1974 — removable-with-refactor (comparator functor takes `&tr_peer_info` and callers dereference their own handles) — raw deref inside trait impls for a raw pointer and `SharedPtr`.
- crates/libtransmission/src/peer_mgr.rs:2175,2260,2306 — removable-with-refactor (make `unique_lock` a safe `&self` method; the guard holds no borrow of the swarm, so no raw parameter is needed) — raw `*const tr_swarm` parameter and unsafe call sites in `Drop` and `remove_peer`.
- crates/libtransmission/src/peer_mgr.rs:2216,2241 — removable-with-refactor (own the swarm in a `Box`/`Rc` and have observers hold `Weak` handles instead of `Box::into_raw` plus raw captures) — manual memory management for self-referencing observer callbacks.
- crates/libtransmission/src/peer_mgr.rs:2275,2310,2314,2325,2380,2427,2430,2451 — removable-with-refactor (typed accessors on peer and torrent that return references, replacing raw back-pointer derefs at each site) — raw deref of torrent, session, peer and peer-info back-pointers.
- crates/libtransmission/src/peer_mgr.rs:2449 — removable-with-refactor (capture the torrent or session handle instead of the swarm self-pointer) — closure dereferences the raw swarm pointer on every call, see BUG at 2447.
- crates/libtransmission/src/peer_mgr.rs:2476 — removable-with-refactor (confine unsafe to the pointer reads and use a typed accessor on the peer messages) — a single `unsafe` block spans the whole event switch (2476-2647).

## RUSTIFY
- crates/libtransmission/src/peer_mgr.rs:1414 — null sentinel for `optimistic` is a fat `*mut dyn` built from a null `tr_peerMsgsImpl` pointer (also used at 2209); use `Option` of a pointer or handle.
- crates/libtransmission/src/peer_mgr.rs:1565 — raw `session_`, `timer_maker_`, `torrents_` pointer fields in `HandshakeMediator`; use lifetime-parameterized references.
- crates/libtransmission/src/peer_mgr.rs:1663 — `is_some() && unwrap()` for `conn_this` (and line 1665 for `conn_that`) can be `unwrap_or(false)`.
- crates/libtransmission/src/peer_mgr.rs:1691 — three hand-written `if self.x().is_none() && other.is_some() { set(other.unwrap()) }` blocks (1690-1713) can be one helper or `if let`.
- crates/libtransmission/src/peer_mgr.rs:1788 — `sort_unstable_by(|a, b| a.cmp(b))` is `sort_unstable()`.
- crates/libtransmission/src/peer_mgr.rs:1790 — copy of `buf` plus `shim::transform` into a raw out-pointer is an in-place loop over `iter_mut`.
- crates/libtransmission/src/peer_mgr.rs:1814 — hand-rolled `<`/`>` comparator for `tr_address` sort duplicates `Ord` (use `sort_unstable()` if `Ord` is available).
- crates/libtransmission/src/peer_mgr.rs:1820 — raw `first`/`second` pointers into `buf` for compact-address packing are a C++ iterator idiom; slices with indices fit better.
- crates/libtransmission/src/peer_mgr.rs:1848 — manual mismatch loop over raw offsets is `zip(...).position(...)`.
- crates/libtransmission/src/peer_mgr.rs:1861 — manual `while` index loop for the mask pass is a `for i in base..address_size` range over a slice.
- crates/libtransmission/src/peer_mgr.rs:1904 — `CompareAtomsByUsefulness` ZST functor returning a C-style `i32` three-way value; a plain fn returning `std::cmp::Ordering` fits.
- crates/libtransmission/src/peer_mgr.rs:1962 — `CompareAtomsByUsefulness__Deref` bridge trait exists only to adapt raw pointers and `SharedPtr` into one comparator; a single `&tr_peer_info` function suffices.
- crates/libtransmission/src/peer_mgr.rs:1487 — `let mut this = Self { ... }; this` (repeated at 1999) is just `Self { ... }`.
- crates/libtransmission/src/peer_mgr.rs:2335 — `position(...).unwrap_or(len)` followed by a length comparison is `if let Some(i) = position(...)`.
- crates/libtransmission/src/peer_mgr.rs:2396 — `get` then `is_some` then `unwrap().clone()` is `.cloned()`.
- crates/libtransmission/src/peer_mgr.rs:2421 — `let mut peer_info` reassigned only in the `else` branch of an `if` on the same value; a single `match` or entry-based lookup fits.
- crates/libtransmission/src/peer_mgr.rs:2511 — `(*tor).bytes_uploaded_.operator_add_assign(event.length as u64)` is `+=`.
- crates/libtransmission/src/peer_mgr.rs:2513 — `TR_ANN_UP as i32` is an integer-as-enum cast at the call site.
- crates/libtransmission/src/peer_mgr.rs:1431 — `CancelHistorySec` is typed `i32` here but consumed via `as u32` at lines 4963-4969 (outside this range); the signedness should be settled at the definition.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mgr.rs:1568 — `HandshakeMediator` trait impl forwards every method to a same-named inherent method (1569-1586); implement the trait methods directly.
- crates/libtransmission/src/peer_mgr.rs:2092 — `WishlistMediator` trait impl is 20 one-line forwarders to inherent `tr_swarm__WishlistMediator::*` methods of identical names.
- crates/libtransmission/src/peer_mgr.rs:2205 — placeholder null `wishlist_mediator` is written here and overwritten at 2217; the field could be initialized once.
- crates/libtransmission/src/peer_mgr.rs:2210 — placeholder `get_client_advertised_port` closure is overwritten at 2218 and never called in between (YAGNI).
- crates/libtransmission/src/peer_mgr.rs:2218 — the advertised-port closure is built here and again identically at 2449; one helper serves both.
- crates/libtransmission/src/peer_mgr.rs:2219 — eight observer registrations (2219-2233) repeat the same `(*tor_in).X.observe(Box::new(move ...))` shape; a loop or macro over them removes the repetition.
- crates/libtransmission/src/peer_mgr.rs:2318 — stats `borrow()`-then-`borrow_mut()` get/set pattern is repeated at 2318-2330 and 2455-2459; a single helper covers both.
- crates/libtransmission/src/peer_mgr.rs:2537 — `mark_all_upload_only_flag_dirty()` is repeated across four match arms (2537, 2547, 2555, 2565).
- crates/libtransmission/src/peer_mgr.rs:1795 — `wrapping_mul` on small compile-time sizes (also 1818 and 1876) cannot overflow and is noise.

## COMPLEXITY
- crates/libtransmission/src/peer_mgr.rs:2474 — `peer_callback_bt`: 11-arm match plus nested ifs at 2588 and 2611-2632, roughly 16 branches, body inside one unsafe block.
- crates/libtransmission/src/peer_mgr.rs:1598 — `merge`: about 9 decision points (compound condition 1671-1673, nested if/else 1680-1684, and the four `if`s at 1691, 1700, 1709, 1725, 1735, 1743).
- crates/libtransmission/src/peer_mgr.rs:1766 — `update_canonical_priority`: about 6 branches and 2 loops (1769, 1782, 1814 comparator, 1852 mismatch loop, 1863 mask start, 1864 mask loop).

## REWRITE?
no — the logic is a faithful port of the C++ and the problems are localized (raw back-pointers, manual buffer pointer math, repetition); targeted refactors suffice.
