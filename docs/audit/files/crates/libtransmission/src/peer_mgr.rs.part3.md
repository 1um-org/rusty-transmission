# crates/libtransmission/src/peer_mgr.rs lines 2714-4024
lines: 1311 | unsafe: 80

## BUG?
- crates/libtransmission/src/peer_mgr.rs:2731,2734 — `url` borrows data from `*self.tor` and stays live while `&mut *self.tor` is created for `tr_webseed::create`; aliasing hazard if `webseed(i)` returns a view into torrent storage.
- crates/libtransmission/src/peer_mgr.rs:2974 — iterates `(*this).peers` while `maybe_add_strike` may reach `add_strike` (2762-2764) and `ban()`; upstream `ban()` (peer-msgs.cc:389-393) only calls `disconnect_soon()`, so verify no peer-list mutation happens synchronously.
- crates/libtransmission/src/peer_mgr.rs:3259 — `it.unwrap()` panics when no peer matches `info_that`; upstream dereferences the end iterator (UB), and the TR_ASSERT at 3257 is debug-only.
- crates/libtransmission/src/peer_mgr.rs:3811 — `(*tor).swarm` is dereferenced with no null check; `on_torrent_doomed` (2853) sets `tor.swarm` to null, so a doomed torrent still in `torrents_` would deref null (unverified whether it remains listed).

## UNSAFE
- crates/libtransmission/src/peer_mgr.rs:2718,2731,2734,2853,2929,2969,2994,3140 — removable-with-refactor (give tr_swarm borrowed `&mut tr_torrent` per call instead of storing `*mut tr_torrent` in `tor`) — reads/writes the back-pointer torrent; `tr_announcerAddBytes` (announcer.rs:2610) is plain Rust, so no FFI is needed.
- crates/libtransmission/src/peer_mgr.rs:3334,3344,3354,3364,3374,3389,3403,3413,3423,3434,3445,3456,3467,3478,3489,3500,3511,3522,3533,3544,3555,3566,3577,3588 — removable-with-refactor (WishlistMediator holds borrowed refs or receives them per call, dropping 24 raw forwarders) — each derefs `tor_` or `swarm_` raw pointers.
- crates/libtransmission/src/peer_mgr.rs:2752,2793,2825,2868,2889,2911,2918,2948,2974,2977,2985,3011,3156,3241 — removable-with-refactor (own peers and peer infos in typed containers and pass `&mut` per call) — derefs `*mut dyn tr_peer`/`SharedPtr` peer entries for method calls.
- crates/libtransmission/src/peer_mgr.rs:2780,2848,2882,3723 — removable-with-refactor (pass `&tr_session` into one lock helper) — raw `unique_lock(self)` guard on the session mutex.
- crates/libtransmission/src/peer_mgr.rs:3032,3067,3753,3756 — removable-with-refactor (typed closures over Weak/handles instead of `void*` callbacks and raw swarm pointers; `get_existing_swarm` returns `Option<&mut tr_swarm>`) — callback `vs` cast and raw torrent/swarm reads.
- crates/libtransmission/src/peer_mgr.rs:2857,3679,3705,3909,3918 — removable-with-refactor (own tr_swarm and tr_peerMgr as Box fields of tor/session, so drop replaces `delete this` and `Box::into_raw/from_raw`) — manual heap lifetime management.
- crates/libtransmission/src/peer_mgr.rs:3682,3686,3690,3694,3790 — removable-with-refactor (timers and blocklist observer call back via Weak/Rc<RefCell<>> or a callback arg, replacing the raw `this_ptr` capture and `unsafe fn rechoke_pulse_marshall(*mut Self)`) — closures capture a raw manager pointer.
- crates/libtransmission/src/peer_mgr.rs:3807,3811,3814,3821,3824,3828,3831,3834,3836 — removable-with-refactor (iterate `&mut` torrent table with owned swarm references) — `on_blocklists_changed` walks torrents, swarms and peers through raw pointers.
- crates/libtransmission/src/peer_mgr.rs:3945,3949,3952,3957,3964,4000 — removable-with-refactor (take `&tr_torrent` and `&mut tr_swarm` args, and `&dyn tr_peer` for the closure) — raw torrent/swarm/peer reads in GetNextRequests and create_bit_torrent_peer.
- crates/libtransmission/src/peer_mgr.rs:3967 — removable-trivially — redundant nested `unsafe` inside the outer `return unsafe { ... }` block; closure bodies inherit the unsafe context.

## RUSTIFY
- crates/libtransmission/src/peer_mgr.rs:2727 — manual `let mut i` / `while i < n` loop over webseed indices; use `for i in 0..n`.
- crates/libtransmission/src/peer_mgr.rs:2802 — `muted: *const dyn` identity check via `addr_eq`; take `Option<&dyn tr_peer__virtual>` and compare with `std::ptr::eq`.
- crates/libtransmission/src/peer_mgr.rs:2853 — `null_mut()` sentinel to clear `tor.swarm`; use `Option` for the swarm link.
- crates/libtransmission/src/peer_mgr.rs:2987,3392 — `webseeds: Vec<Option<Box<...>>>` (3310) with `.as_mut().unwrap()` / `.as_ref().unwrap()`; no None-producing code exists in this file, so store `Vec<Box<...>>`.
- crates/libtransmission/src/peer_mgr.rs:3196,3207,3219,3273 — `known_peer_from_count[index]` counters updated via manual `wrapping_sub`/`wrapping_add` on `u16` with an enum-to-usize cast; use a typed per-source counter with `+=`/`-=` helpers.
- crates/libtransmission/src/peer_mgr.rs:3205,3271 — `remove(...).is_some() as u16` used as a count; use `usize::from(removed)` or an explicit `if`.
- crates/libtransmission/src/peer_mgr.rs:3305 — `optimistic: *mut dyn tr_peerMsgs__virtual` uses null as sentinel; use `Option`.
- crates/libtransmission/src/peer_mgr.rs:3317-3325 — observer payloads are raw `*mut tr_torrent`, `*mut tr_peer`, `*const tr_bitfield`; use references or typed handles.
- crates/libtransmission/src/peer_mgr.rs:3126 — `TR_ASSERT_MSG!(false, ...)` in the default match arm; use `unreachable!()`.
- crates/libtransmission/src/peer_mgr.rs:3250 — C++ functor call `CompareAtomsByUsefulness.operator_call(...)`; call a plain Rust fn.
- crates/libtransmission/src/peer_mgr.rs:3657,3705 — `Box::into_raw(Box::new(Self{..}))` then `Box::from_raw(this_ptr)` at the end; build the Box directly and set the timers afterwards.
- crates/libtransmission/src/peer_mgr.rs:3756 — `if tor.is_null() { null_mut() } else { ... }` sentinel return; return `Option`.
- crates/libtransmission/src/peer_mgr.rs:3861 — `#[repr(C)]` on `tr_peerMgr` with no C-ABI consumer in this range; drop unless FFI needs it.
- crates/libtransmission/src/peer_mgr.rs:3909,3915-3918 — `Box::into_raw(unsafe { tr_peerMgr::new(..) })` and a C-style `tr_peerMgrFree`; `new` already returns a Box, and session.rs:3616-3624 already owns the pointer through a wrapper, so the round trip is unnecessary.
- crates/libtransmission/src/peer_mgr.rs:4005,4009,4013,4016 — `(*(*swarm).stats.as_ptr())` bypasses the `RefCell`; use `borrow_mut()` and `+= 1`.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mgr.rs:3330-3590 — 24 one-line `WishlistMediator` forwarders (9 accessors, 15 `observe_*`) each repeat `unsafe { (*self.x).y }` with its own SAFETY comment; replace with a macro or one helper.
- crates/libtransmission/src/peer_mgr.rs:3196,3207,3219,3273 — four identical blocks that read, adjust, and write `stats.known_peer_from_count[...]`; extract one helper.
- crates/libtransmission/src/peer_mgr.rs:3204-3205,3270-3271 — the same `connectable_pool.remove` plus counter-decrement sequence is duplicated across `on_got_port` and `on_got_port_duplicate_connection`.
- crates/libtransmission/src/peer_mgr.rs:4007,4016 — `from_first()` index is recomputed for `peer_from_count` in the assert; compute once.
- crates/libtransmission/src/peer_mgr.rs:2780,2848,2882,3036 — four identical `unique_lock` preamble lines; a single helper suffices.
- crates/libtransmission/src/peer_mgr.rs:3953,3957 — `has_wishlist` assert and the following `is_none()` early return check the same condition twice in `tr_peerMgrGetNextRequests`.
- crates/libtransmission/src/peer_mgr.rs:3880,3899 — `let mut this = Self{..}; this` in `tr_peer::new`; return the struct expression directly.

## COMPLEXITY
- crates/libtransmission/src/peer_mgr.rs:3153 `on_got_port` — about 6 branches (if-let, two asserts, `&&` with duplicate check, labelled break), nesting depth 3.
- crates/libtransmission/src/peer_mgr.rs:3801 `on_blocklists_changed` — about 5 branches (three loops and an if), nesting depth 4 with nested unsafe.
- crates/libtransmission/src/peer_mgr.rs:2901 `on_piece_completed` — about 4 branches (outer for, inner for, `if !piece_came_from_peers`, `if piece_came_from_peers`), nesting depth 3.
- crates/libtransmission/src/peer_mgr.rs:3066 `peer_callback_common` — 4-arm match with nested blocks, depth 3.

## REWRITE?
yes — the 80 unsafe sites come from the raw tor/swarm/peer back-pointer graph, which cannot be fixed locally; it needs an owned or borrowed ownership model across peer_mgr.rs and session.rs.
