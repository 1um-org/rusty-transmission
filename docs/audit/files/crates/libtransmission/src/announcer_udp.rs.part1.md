# crates/libtransmission/src/announcer_udp.rs lines 1-1000
lines: 1000 | unsafe: 33

## BUG?
- crates/libtransmission/src/announcer_udp.rs:511 — `new` dereferences `data_` unconditionally, while `has_callback` (519-521) treats `data_` as possibly null; a request built without a callback would null-deref (upstream line 509 has the same unchecked call).
- crates/libtransmission/src/announcer_udp.rs:537 — `fail` dereferences `data_` without the null check that `has_callback` implies, so a callback-less announce that fails crashes.
- crates/libtransmission/src/announcer_udp.rs:589 — `on_response` dereferences `data_` without a null check, same hazard as line 537.
- crates/libtransmission/src/announcer_udp.rs:719-721,729 — `tau_tracker::new` stores `authority`, `host`, `host_lookup` and `mediator` as raw pointers with no lifetime tie to the borrowed arguments, so they dangle if the caller's strings or mediator are dropped before the tracker.
- crates/libtransmission/src/announcer_udp.rs:911-913 — `AssertSend(this)` moves a raw tracker pointer into a DNS lookup thread, asserting `Send` without any guarantee the tracker is not moved while the future is pending.

## UNSAFE
- crates/libtransmission/src/announcer_udp.rs:511,537,589 — removable-with-refactor (replace `shim::SharedPtr<tau_announce_data>` with `Rc<RefCell<tau_announce_data>>` so the callback owner is borrowed safely) — the raw deref exists only because one announce data object is mutated through a shared pointer by each request.
- crates/libtransmission/src/announcer_udp.rs:768 — removable-with-refactor (pass `&mut` to the mediator into `sendto`, or give the tracker a lifetime parameter, instead of storing `mediator_` as a raw pointer) — the deref only reaches the mediator stored by line 729.
- crates/libtransmission/src/announcer_udp.rs:777,790,793,803,806,811,830,833,840,849,861,866,869,874,877,888,904,907,919,935,943,946,953,957,962,977,989,995 — removable-with-refactor (make `on_connection_response`, `upkeep`, `timeout_requests` and `maybe_send_requests` take `&mut self`, and queue callbacks raised by `fail_all` instead of re-entering the tracker) — the raw receiver exists only because `fail_all` callbacks can re-enter the tracker (comment at line 829); once `&mut self` is used, the per-field `unsafe` blocks become trivially removable.
- crates/libtransmission/src/announcer_udp.rs:916 — removable-with-refactor (give the lookup closure owned clones of mediator, host_lookup, port and authority instead of reading them through the tracker pointer) — the spawned thread reads tracker fields through a raw pointer.

## RUSTIFY
- crates/libtransmission/src/announcer_udp.rs:144-154 — `tau_action_t` is a `u8` newtype with `const` aliases; use a `#[repr(u8)] enum` (C++ enum-as-integer).
- crates/libtransmission/src/announcer_udp.rs:617-627 — `tau_announce_request__tau_announce_event` is the same newtype-plus-consts pattern; use a `#[repr(u8)] enum`.
- crates/libtransmission/src/announcer_udp.rs:125-126,855,896 — `ipp_t = u8` is iterated with `while (ipp as i32) < NUM_TR_AF_INET_TYPES`; iterate over `tr_address_type` variants or an array of them.
- crates/libtransmission/src/announcer_udp.rs:179-187,196-204,262-276 — manual index loops with `wrapping_add` counters; use `iter_mut().zip(...)` or `for` over ranges.
- crates/libtransmission/src/announcer_udp.rs:225-227,373-379,389-391,408-410 — `if x.is_some() { (x.as_mut().unwrap())(...) }` pattern; use `if let Some(cb) = self.on_response_.as_mut() { cb(...) }`.
- crates/libtransmission/src/announcer_udp.rs:741,768 — `sendto(buf: *const u8, buflen)` passes a raw pointer and length to a C-style mediator; take `&[u8]` and cast only at the boundary.
- crates/libtransmission/src/announcer_udp.rs:569,576 — `buf.data() as *const c_void` plus `buf.size()` passes a raw pointer and length into `tr_pex::from_compact_*`; prefer slice-taking signatures.
- crates/libtransmission/src/announcer_udp.rs:135,214,298,521,608 — explicit `return x;` at the end of a function body where a tail expression would do (C++ residue).
- crates/libtransmission/src/announcer_udp.rs:454,693 — `shim::SharedPtr` used for single-owner-plus-shared-callback state; `Rc`/`Arc` with interior mutability is the idiomatic form.

## DRY / YAGNI / KISS
- crates/libtransmission/src/announcer_udp.rs:163,211,220,235,250,295,314,345,360,369,453,518,527,543,605,646,716,740,774,846 — each method is wrapped in its own `impl X { ... } }` block; group each type's methods into one `impl` block.
- crates/libtransmission/src/announcer_udp.rs:233-246,525-539 — `fail` is implemented twice with the same body shape for scrape and announce; share it via a trait or a common helper.
- crates/libtransmission/src/announcer_udp.rs:252-255,548-551 — `did_connect = true; did_timeout = false;` duplicated in both `on_response` methods.
- crates/libtransmission/src/announcer_udp.rs:284-285,594-595 — the `if action == ERROR && !buf.empty() { buf.to_string() } else { "Unknown error" }` expression is duplicated; extract one helper.
- crates/libtransmission/src/announcer_udp.rs:190-193,472-475 — the `add_uint32(action); add_uint32(transaction_id)` payload header is built twice; extract a helper.
- crates/libtransmission/src/announcer_udp.rs:371-379,743-750,755-762,779-786 — `TR_ASSERT!(x)` immediately followed by an identical `if !x { return }` guard, repeated four times; keep one form.
- crates/libtransmission/src/announcer_udp.rs:866,874 — `take()` at 866 already empties the DNS slot, and the `= None` at 874 repeats it; remove the redundant write.
- crates/libtransmission/src/announcer_udp.rs:326,434,685 — `#[repr(C)]` on `tau_scrape_request`, `tau_announce_data` and `tau_announce_request` with no FFI use visible in range; remove unless needed elsewhere.

## COMPLEXITY
- crates/libtransmission/src/announcer_udp.rs:849 `upkeep` — roughly 11 branches, nesting depth 4 (two loops with nested ifs, plus a `while` inside an `unsafe` block).
- crates/libtransmission/src/announcer_udp.rs:777 `on_connection_response` — roughly 7 branches, nesting depth 2-3, with a raw receiver threaded through every field access.
- crates/libtransmission/src/announcer_udp.rs:369 `tau_announce_data::on_response` — roughly 6 branches, nested in an `else if`.
- crates/libtransmission/src/announcer_udp.rs:541 `tau_announce_request::on_response` — roughly 5 branches (`if &&`, 3-arm `match`, else).
- crates/libtransmission/src/announcer_udp.rs:250 `tau_scrape_request::on_response` — roughly 5 branches (if/else, `while` with `&&`, nested error-message `if`).

## REWRITE?
yes — the raw-receiver re-entrancy chain (lines 777-995), `shim::SharedPtr` shared state, and raw pointers to borrowed strings and the mediator should be redesigned around `&mut self` and owned data rather than translated line by line; the plain data structs and payload builders translate fine.
