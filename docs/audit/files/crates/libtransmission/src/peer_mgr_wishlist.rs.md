# crates/libtransmission/src/peer_mgr_wishlist.rs
lines: 1276 | unsafe: 14

## BUG?
- crates/libtransmission/src/peer_mgr_wishlist.rs:517 — `unreq.last().unwrap()` panics when a candidate's unrequested set is empty (all its blocks already requested), reachable via `requested_block_span` from `observe_sent_request`; upstream line 515 is UB on the same empty case (tag UB-peer_mgr_wishlist-001).
- crates/libtransmission/src/peer_mgr_wishlist.rs:522 — `unreq.first().unwrap()` has the same empty-set panic as line 517.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1124 — the mediator reference is lifetime-erased to `'static` via `transmute` and stored as a raw pointer, so nothing stops the Wishlist from outliving the mediator; the SAFETY comment only asserts it.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1130-1144 — the observer closures are safe `Box<dyn Fn>` but dereference `this_ptr`, `mediator_ptr` and the raw callback arguments inside `unsafe`, so they can be invoked from safe code and re-enter the mediator while it still holds `&mut self` (aliasing hazard).
- crates/libtransmission/src/peer_mgr_wishlist.rs:1151 — `Box::from_raw(this_ptr)` reclaims the Box after the closures already captured `this_ptr` as a raw pointer; under Stacked Borrows this invalidates those pointers (Miri-visible).
- crates/libtransmission/src/peer_mgr_wishlist.rs:379,412,428,461 — `wrapping_sub`/`wrapping_add` on `replication` silently turns an underflow into usize::MAX instead of tripping an overflow check; upstream size_t wraps the same way, so this is not a divergence but it hides logic errors.

## UNSAFE
- crates/libtransmission/src/peer_mgr_wishlist.rs:640,647,682,746,749,752,812,832,835,876,1019 — removable-with-refactor (pass `&dyn Mediator` down from the call chain, or make `Wishlist<'a>` hold `&'a mut dyn Mediator`) — each dereferences the stored `mediator_` raw pointer to call a Mediator method; the pointer exists only because the observer closures must reach the Impl without a borrow.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1124 — removable-with-refactor (lifetime-parameterized `Wishlist<'a>` holding `&'a mut dyn Mediator`) — the transmute only erases the mediator lifetime to `'static` so it can be stored.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1128,1151 — removable-with-refactor (observer closures capture `Rc<RefCell<Impl>>` or `Weak` instead of `Box::into_raw`/`from_raw` and a `this_ptr`) — manual back-reference aliasing for the observer wiring.

## RUSTIFY
- crates/libtransmission/src/peer_mgr_wishlist.rs:219 — `make_spans(blocks: &Vec<tr_block_index_t>)` should take `&[tr_block_index_t]`.
- crates/libtransmission/src/peer_mgr_wishlist.rs:232-254 — manual `while span_begin != end` index walk with `windows(2).position` and a `min` clamp can be `blocks.chunk_by(|a, b| a.wrapping_add(1) == *b)` mapped to spans.
- crates/libtransmission/src/peer_mgr_wishlist.rs:299-309 — the `compare`/`operator_lt` wrapper should be `Ord`/`PartialOrd` on `Wishlist__Impl__Candidate`, so the seven `sort_unstable_by(|a, b| a.compare(b).cmp(&0))` calls (419, 468, 590, 710, 969, 1004, 1024) become `sort_unstable()`.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1214-1249 — `tr_compare_3way(&a, &b)` with a manual sign flip for priority (line 1234 `-val`) should be an `Ord::cmp` chain with `.then_with` and `.reverse()` on priority.
- crates/libtransmission/src/peer_mgr_wishlist.rs:562-569 — labeled block `'cont:` with `break 'cont` is used as `continue`; use `continue`.
- crates/libtransmission/src/peer_mgr_wishlist.rs:284,573,664,693,854,888,916,940 — manual `while i > begin { ...; i -= 1 }` loops should be `for block in (begin..end).rev()`.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1078,1126,1151 — raw-pointer storage and manual `Box::into_raw`/`from_raw` memory management (see UNSAFE).
- crates/libtransmission/src/peer_mgr_wishlist.rs:1262-1274 — `impl_: Option<Box<Wishlist__Impl>>` is always `Some`, then `.as_mut().unwrap()` at 1274; store the Box directly.
- crates/libtransmission/src/peer_mgr_wishlist.rs:1159 — `peer_has_piece: &mut dyn FnMut` is only called, not mutated; upstream takes `const&` std::function, so `&dyn Fn` is the faithful type.

## DRY / YAGNI / KISS
- crates/libtransmission/src/peer_mgr_wishlist.rs:377-470 — `dec_replication`/`inc_replication` and `dec_replication_bitfield`/`inc_replication_bitfield` are the same logic with opposite sign; merge each pair with a signed delta.
- crates/libtransmission/src/peer_mgr_wishlist.rs:716-738 — `find_by_piece` and `find_by_block` are the same linear scan with different predicates; one generic helper suffices.
- crates/libtransmission/src/peer_mgr_wishlist.rs:682,746,749,752,812,832,835,1019 — the `unsafe { (*self.mediator_)... }` deref is repeated eight times; a single accessor would remove the repetition.
- crates/libtransmission/src/peer_mgr_wishlist.rs:222-226 — the empty-input early return is redundant, since the loop and the result are already empty for empty input.

## COMPLEXITY
- crates/libtransmission/src/peer_mgr_wishlist.rs:807 — `candidate_list_upkeep`, roughly 20 branches (two loops, about 8 ifs, several if-lets and `&&` terms), nesting depth 6 at lines 838-901.

## REWRITE?
no — the module is a faithful line-by-line port of the C++ algorithm; the raw-pointer observer wiring (1120-1152) and the empty-set unwraps (517, 522) are local fixes, not a reason to rewrite.
