# UNS-17a rest: fixer note (B79, worker B79-7): UDP mediator owned by the announcer impl

Paths under `crates/libtransmission/src/`. Supersedes the B79-5 note (no code change, needed a ruling); D-19011 allowed 2 session.rs lines.

## Change
- `tr_announcer_udp_impl` owns the mediator: `create` takes it by value, builds `Rc<RefCell<Box<dyn Mediator>>>` (`tau_tracker__Mediator`), keeps one handle and gives each `tau_tracker` a clone.
- Removed: raw pointer fields (impl and tracker), the derefs at `sendto` (was :787) and `announce_ip` (was :1613), both `transmute`s (tracker `new`, `create`), the `unsafe fn` of `tau_tracker::new`, `tr_announcer_udp_impl::new` and `create` (now safe fns).
- `create(mediator: impl tr_announcer_udp__IntoMediator)`: implemented for `Box<dyn Mediator>` and for `&mut tr_session__AnnouncerUdpMediator`. The second keeps session.rs untouched: the session mediator is exactly `{ session_: *mut tr_session }`, so the announcer gets its own `tr_session__AnnouncerUdpMediator::new(self.session_)` (same session pointer, same UDP socket). A `&mut dyn Mediator` no longer compiles.
- session.rs: NO line changed (0 of the 2 allowed). The call site `create(&mut (*this).announcer_udp_mediator_)` (:8325) stays valid via the second impl. The field (:3682, init :8298, assignment :8324) is now only a template for the pointer and could be dropped by a later 3-4 line session.rs edit (3682, 8298, 8324, 8325 become `create(Box::new(tr_session__AnnouncerUdpMediator::new(this)))`); needs a ruling beyond D-19011, not done.
- No `Drop` impl exists in the announcer or tracker, and upstream has none either (no shutdown sends); the only sends are on upkeep/handle_message.

## Drop order (condition 1)
| | upstream | here |
|---|---|---|
| session fields | upstream/libtransmission/session.h:1477 `announcer_udp_mediator_` declared BEFORE :1484 `announcer_udp_` ("depends-on: announcer_udp_mediator_"); members destroy in reverse, so `announcer_udp_` (announcer, trackers, pending requests) is destroyed first, the mediator after | session.rs: `announcer_udp_` (:3680) declared before `announcer_udp_mediator_` (:3682), so Rust (declaration order) drops the announcer FIRST and the session's mediator field after, i.e. the opposite field order but the same effective order (announcer first); unchanged by this commit |
| announcer-udp.cc | :854 `trackers_`, :856 `Mediator& mediator_` (a reference, no destruction); tracker :661 `Mediator& mediator_`; the referenced session mediator outlives all of it | `trackers_` then `mediator_` handle (declared in that order, dropped in that order); each tracker holds a counted handle, so the mediator drops with the LAST handle, after every tracker and pending request, never before |
| use after release | tracker calls `mediator_.sendto` while alive | tracker `sendto`/impl `announce_ip` go through a live `Rc`; nothing can run after the last handle is gone |
The owned mediator no longer depends on the session's field order: it is dropped with the last tracker handle, after the trackers and their pending requests.

## DEVIATIONS row (condition 3; do not edit DEVIATIONS.md here)
Replaces DEV announcer_udp.501 (its transmute is gone) with:

`DEV announcer_udp.502 | crates/libtransmission/src/announcer_udp.rs | 1749 | ownership | libtransmission/announcer-udp.cc:861 | upstream passes a session field by reference (`tr_announcer_udp::create(Mediator&)`, the announcer and its trackers keep `Mediator&`); here `create` takes the mediator by value (`impl tr_announcer_udp__IntoMediator`: a `Box<dyn Mediator>`, or the session's `&mut tr_session__AnnouncerUdpMediator`, which is rebuilt from its session pointer), the announcer impl owns it behind `Rc<RefCell<Box<dyn Mediator>>>` and each tracker holds a clone, so no raw pointer or lifetime erasure remains and the mediator is released only after the trackers and their pending requests; datagrams and their order are unchanged.`

## Tests
New `tests/uns17a_regress.rs` (+ line 405 of tests/mod.rs): `uns17a_create_announce_and_drop_with_a_request_pending` (creation by value, announce_ip x2 (per family), connect request through `sendto` (16 bytes, protocol id 0x41727101980), drop with request pending: log = sends, "request_dropped", "mediator_dropped", no send after). Fails with the drop order deliberately wrong (temp `Drop for tr_announcer_udp_impl` that drops the real mediator first): `left: ["send","request_dropped","mediator_dropped"] right: ["send","mediator_dropped","request_dropped"]`; reverted (grep TEMP-WRONG = 0).

### D-697 table (existing test lines changed; no test removed, no assertion changed, none ignored)
| file:line | old | new | reason |
|---|---|---|---|
| tests/announcer_udp_test.rs 847,861,956,990,1118,1202,1259,1410,1566,1757,1957,2160,2342,2451 | `let mut mediator_handle = mediator.handle();` | `let mediator_handle = ...` | handle moves into create |
| same 14 sites (+1, +4 lines after: 850,864,959,993,1121,1205,1262,1413,1569,1760,1960,2163,2345,2453) | `unsafe { <dyn tr_announcer_udp>::create(&mut mediator_handle) }` | `<dyn tr_announcer_udp>::create(Box::new(mediator_handle) as Box<dyn tr_announcer_udp__Mediator>)` | create takes the mediator by value |
| same 14 sites (SAFETY line above) | `// SAFETY: the mock mediator state outlives the announcer ...` | `// UNS-17a: the announcer owns the handle; ...` | no unsafe left |
| announcer_udp.rs bug24 test (~1907) | `let mut mediator = ...; unsafe { create(&mut mediator) }` | `let mediator`; `create(Box::new(mediator) as Box<dyn ...>)` | same |
| announcer_udp.rs bug43b test (~1950), bug25 `tracker_with_requests` (+ its 4 callers, `let mut mediator = NullMediator;` lines removed), rw21 `new_tracker` (+ 4 callers) | raw `*mut` mediator to `unsafe tau_tracker::new` | `Rc::new(RefCell::new(Box::new(m) as Box<dyn ...>))` to safe `new`; helpers take/own the mediator by value | tracker takes a handle |
| announcer_udp.rs doctest BUG55C_ANNOUNCER_UDP_API_DOC | `compile_fail,E0133` (create is unsafe) + positive `unsafe { create(m) }` | `compile_fail,E0277` for `&mut dyn Mediator` + positive safe `create(Box<dyn Mediator>)` | the unsafe contract is gone; the doctest now pins that a borrowed mediator is refused and owned works in safe code |
No expectation weakened; the compile_fail doctest still fails to compile (different error, E0277).

## Counts and runs
- `scripts/count-unsafe.sh` TOTAL 1855 -> 1828 (-27). announcer_udp.rs (production) 26 -> 13; tests/announcer_udp_test.rs (test) 18 -> 4; uns17a_regress.rs 0. Nothing moved into a helper or macro.
- Dev container, slot heavyB4 held: `cargo test -p libtransmission --lib -- announcer_udp uns17a announcer rw20c rw20b bug54 announce_list` 107 passed, 0 failed (covers announcer_udp_test, uns17a_regress, announcer_test, rw20c_regress, rw20b_regress, bug54_regress, announce_list_test, lib announcer); doctests `announcer` 10 passed. `cargo fmt --all --check` clean (new test file was rustfmt-ed). Log ci-logs/uns17a-B79-7.log; uptime before load 4.18/8.82/7.67, after 2.97/5.78/6.61 (not a high-load run).
