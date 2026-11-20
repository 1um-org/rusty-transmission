# RW-20 rest: design for the last raw receivers (B79, phase 1, worker B79-1)

Base 82f22f91. Paths under `crates/libtransmission/src/`. Upstream = `upstream/libtransmission/announcer.cc` (A) and `announcer-udp.cc` (U).
Goldens: `tests/rw20c_regress.rs` (6 tests, pass on base: `ci-logs/rw20c-goldens-B79-1.log`). No production code is changed by this phase.

## 1. Mechanism in one line

Borrow split plus a completion gate: every announcer method becomes `&mut self`; the only synchronous re-entry (UDP
completions fired from `announcer_udp_.upkeep()`, the last step of `upkeep`) is moved outside the `&mut` borrow, so it still
runs inline, at the same point as upstream; a shared `Rc<CompletionGate>` (depth counter plus FIFO queue, a separate
allocation from the announcer) queues any completion that would arrive while a `&mut tr_announcer_impl` is live and drains
it when that borrow ends. No timer, no event-loop turn: the "deferred transport tick" of D-691 becomes a same-call drain
point, because a next-turn tick would change the observable order (golden `rw20c_udp_timeout_completes_inside_upkeep`
pins that the torrent sees the UDP failure before `upkeep` returns).

## 2. Who re-enters, measured on base

| path | upstream | base Rust | completes synchronously? |
|---|---|---|---|
| `announce()` → UDP `announce` → `tau_tracker::upkeep(false)` | U:682-696 (695) | announcer_udp.rs:1408-1416 | no: `upkeep(false)` skips `timeout_requests` (U:503-505, announcer_udp.rs:978-980), `maybe_send_requests` never fails (announcer_udp.rs:1158-1173), `on_connection_response` is not reached. Golden: tier announcing, no event, UDP not idle after the walk. |
| `scrape()` → UDP `scrape` → `upkeep(false)` | U:698-708 | announcer_udp.rs:1438-1446 | no (same reason). Golden `rw20c_udp_scrape_timeout_inside_upkeep`. |
| `announce()`/`scrape()` → HTTP `tr_tracker_http_*` → `tr_session::fetch` | (announcer-http.cc) | announcer_http.rs:522-575, 1086-1135; session.rs:3114-3125 | no: done funcs run later on the session thread (web.rs). |
| `upkeep()` → `announcer_udp_.upkeep()` → `tau_tracker::upkeep(true)` → `timeout_requests` → `on_connection_response(ERROR)` / `req.fail` → response callback → `onAnnounceDone` / `onScrapeDone` → torrent callback (may re-enter: manual announce) | A:1626, U:432-508, 547-575, 399-426 | announcer.rs:3553; announcer_udp.rs:1460-1469, 861-982, 1098-1108, 798-846 | **yes**, inside `upkeep`, after the walk. Golden `rw20c_udp_timeout_completes_inside_upkeep` (Error event "IPv4 connection failed" delivered inside upkeep; the callback's `tr_announcerManualAnnounce` re-enters and appends NONE). |
| tr_udp.rs:283 `announcer_udp_.handle_message` → `req.on_response` → callbacks | U:720-… | announcer_udp.rs:1481-1590 | from the event loop, with no announcer borrow live. |
| `flushCloseMessages` stop announces | A:215-223 | announcer.rs:868-884 | callbacks are no-ops (`[](auto const&){}`); never re-enter. |
| torrent callback (dispatch) → `tr_announcerManualAnnounce` etc. | A:1176-1179, 967-977 | torrent.rs:6930-6980 (`on_tracker_response`), announcer.rs:2720-2724 | yes, but it runs from `dispatch`, which already runs after the tier borrow (D-6610); with the new design it runs with no `&mut tr_announcer_impl` live. Goldens `rw20_event_order_with_reentrant_callback` (announcer_test.rs) and rw20c above. |

So the one synchronous re-entry while the announcer is "inside" a method is the UDP upkeep at the end of `upkeep`.

## 3. Raw receivers and raw walks left (base 82f22f91), and what each becomes

| file:line | now | becomes |
|---|---|---|
| announcer.rs:628 | timer closure `unsafe { Self::upkeep(this_ptr) }` | `unsafe { Self::run_upkeep(nn) }` (`nn: NonNull<Self>`, the same root pointer; 1 unsafe stays) |
| announcer.rs:645 | `Drop`: `unsafe { Self::flushCloseMessages(self as *mut Self) }` | `self.flushCloseMessages()` (0) |
| announcer.rs:674-681 | `pub unsafe fn startShutdown(this: *mut Self)` (3 unsafe) | `pub fn startShutdown(&mut self)`; body as A:148-152 (0) |
| announcer.rs:724-753 | `pub unsafe fn scrape(this: *mut Self, …)` (5) | `pub fn scrape(&mut self, …)`; the UDP call keeps one `unsafe { (*self.announcer_udp_).scrape(..) }` (1) |
| announcer.rs:818-847 | `pub unsafe fn announce(this: *mut Self, …)` (5) | `pub fn announce(&mut self, …)`; UDP call 1 unsafe (1) |
| announcer.rs:868-884 | `unsafe fn flushCloseMessages(this: *mut Self)` (4) | `fn flushCloseMessages(&mut self)`: `for stop in std::mem::take(&mut self.stops_) { self.announce(&stop.0, noop) }` (0) |
| announcer.rs:959-966 | root `startShutdown`/`upkeep` call the raw fns (2) | `startShutdown`: `{ let _g = self.gate.enter(); self.impl_mut().startShutdown(); } drain` (0 + drain); `upkeep`: `unsafe { tr_announcer_impl::run_upkeep(self.inner) }` (1) |
| announcer.rs:1833-1840 | `dispatch(tor, events)` reads the callback through `torrent_announcer_ptr` (1) | removed; replaced by `deliver` (below), which takes the callback out of the map entry with a scoped `&mut` |
| announcer.rs:2391-2707 | `pub unsafe fn onAnnounceDone(this: *mut Self, …)`; `getTier(Some(&mut *this))` returns `*mut tr_tier`; `&mut *tier_raw` twice; dispatch at 2706 (6) | `pub fn onAnnounceDone(&mut self, tier_id, event, is_running_on_success, &response) -> Option<(tr_torrent_id_t, Vec<tr_tracker_event>)>`; tier looked up by key (`tier_at`), re-looked-up after `set_global_address` (one unsafe stays: the session deref at 2495); returns the events instead of dispatching (1) |
| announcer.rs:2316-2360 | `announce_helpers::getTier(...) -> *mut tr_tier`, `&mut *ta` at 2355 | returns `Option<TierKey>` (safe); the caller uses `tier_at` (−1 at 2355; 2328/2333 torrent lookup stay) |
| announcer.rs:2954-3111 | `pub unsafe fn onScrapeDone(this: *mut Self, …)`; per-row `dispatch(&mut *tor)` at 3100; `checkMultiscrapeMax(&mut *this)` (7) | split to keep upstream's per-row interleaving: `fn onScrapeDone_row(&mut self, &row, &response) -> Option<(tr_torrent_id_t, Vec<tr_tracker_event>)>` and `fn onScrapeDone_finish(&mut self, &response)` (= `checkMultiscrapeMax`); `deliver_scrape` loops rows: row → borrow ends → `deliver` → next row; then finish (2 stay: torrent lookup by info hash 2973, `(*tor).id()` 2984) |
| announcer.rs:3129-3275 | `fn multiscrape(announcer: *mut tr_announcer_impl, …)`; `&mut *announcer` 3143, `(*announcer).scrape_info_` 3162, session 3259, raw `scrape` call 3261; closure 3263/3265 (6) | `fn multiscrape(&mut self, tiers: &[TierKey])`; `self.scrape(&req, cb)`; closure keeps the upstream `session->announcer_` test (1) and calls `gate.complete_scrape(nn, response)` (1) |
| announcer.rs:3351-3417 | `pub unsafe fn tierAnnounce(announcer: *mut …, key)` (8 incl. closure) | `fn tierAnnounce(&mut self, key)`; `self.announce(&req, cb)`; closure: `session->announcer_` test (1) + `gate.complete_announce(nn, tier_id, event, is_running_on_success, response)` (1) |
| announcer.rs:3423-3515 | `pub unsafe fn scrapeAndAnnounceMore(announcer: *mut …)` (7) | `fn scrapeAndAnnounceMore(&mut self)`; the session's torrent list walk keeps its 2 (3435 session deref, 3439 `(*tor).id()`); the sort and the loop use `self` (2) |
| announcer.rs:3527-3555 | `pub unsafe fn upkeep(this: *mut Self)` (5) | `unsafe fn run_upkeep(this: NonNull<Self>)`, see §4 (4: fn, scoped `&mut`, session lock deref, UDP deref) |
| announcer_udp.rs, announcer_http.rs | no raw announcer receiver; UDP `announce/scrape/upkeep/handle_message` are already `&mut self` (RW-21); HTTP takes `*mut tr_session` | no change for RW-20 (the UDP `Mediator` raw pointers are UNS-17a's) |

Callers outside announcer.rs: session.rs:6676 (`startShutdown()`) and session.rs:6736 (`upkeep()`) call the trait methods;
their signatures do not change (no session.rs edit). Tests: announcer_test.rs:609-625, 840-843; rw20b_regress.rs:48;
rw20c_regress.rs (`rw20c_upkeep`, `rw20c_announce_done`, `rw20c_scrape_done`) change call shape only (raw fn →
`run_upkeep(NonNull)` / `complete_announce(NonNull, …)` / `complete_scrape(NonNull, …)`, the same unsafe count;
listed in the fixer note as call-shape rows, no assertion changed).

## 4. Exact mechanism

New type (announcer.rs, near `tr_announcer_impl`):

```rust
// [gap: Rust-only] RW-20 rest: completions that arrive while a `&mut tr_announcer_impl` is live are queued here and
// delivered when that borrow ends; a separate Rc allocation, so the transport closures never touch announcer memory
struct CompletionGate {
    depth: Cell<u32>,                       // > 0 while a `&mut tr_announcer_impl` made by the root/timer is live
    pending: RefCell<VecDeque<Completion>>, // FIFO, arrival order
}
enum Completion {
    Announce { tier_id: usize, event: tr_announce_event, is_running_on_success: bool, response: tr_announce_response },
    Scrape { response: tr_scrape_response },
}
```

Field `gate_: Rc<CompletionGate>` in `tr_announcer_impl` (created in `new`, announcer.rs:611-635). The transport closures
built in `tierAnnounce` (announcer.rs:3406-3413) and `multiscrape` (3261-3267) capture `session` (as upstream's
init-capture, A:1475/1549), `nn: NonNull<tr_announcer_impl>` (upstream captures `announcer`) and `gate: Rc<CompletionGate>`:

```rust
move |response| {
    if unsafe { (*session).announcer_.is_some() } {          // A:1477 / A:1551, unchanged
        if gate.depth.get() > 0 { gate.pending.borrow_mut().push_back(Completion::Announce { .., response: response.clone() }); }
        else { unsafe { tr_announcer_impl::complete_announce(nn, tier_id, event, is_running_on_success, response) } }
    }
}
```

`complete_announce(nn, …)` (unsafe fn, contract: `nn` is the live announcer and no `&mut` to it is live):
1. `let r = { let me = &mut *nn.as_ptr(); me.onAnnounceDone(tier_id, event, is_running_on_success, response) };` (borrow ends)
2. `deliver(nn, r)`: `{ me = &mut *nn; cb = me.torrents_.get_mut(&id)?.callback.take() }` → torrent `&mut` by id
   (`session.torrents().get(id)`, as `tr_tier::torrent_ptr`) → `for e in events { cb(tor, &e) }` (no announcer borrow
   live: the callback may re-enter, as A:1063-1126 `publish*` → `tier->tor->torrent_announcer->callback` does) →
   `{ me = &mut *nn; if let Some(ta) = me.torrents_.get_mut(&id) { if ta.callback.is_none() { ta.callback = Some(cb) } } }`
   (a callback re-entry that removed or reset the torrent keeps the new state; on base that case was a use-after-free).
   The event texts point into `response`, which the caller owns until `deliver` returns.
`complete_scrape(nn, response)`: per row `onScrapeDone_row` → `deliver`; then `onScrapeDone_finish`.

Gate guard: `CompletionGate::enter(&self) -> GateGuard` (`depth += 1`; `Drop` `depth -= 1`). Drain:
`unsafe fn drain(nn)`: `while depth == 0 { let Some(c) = pending.pop_front() else break; complete_*(nn, c) }`.

Where `enter`/`drain` are used (the only places a `&mut tr_announcer_impl` is made outside a completion):
- `tr_announcer_root::impl_mut` callers (announcer.rs:940-958: add/start/stop/reset/remove) and `startShutdown`
  (959-962): guard for the call, drain after (these never reach a transport except startShutdown's no-op stop
  callbacks, so the queue stays empty; the guard makes it so by construction).
- `run_upkeep(nn)` (replaces announcer.rs:3527-3555), keeping A:1611-1627 line by line:
  ```
  let session = (*nn.as_ptr()).session;                  // copy of the raw field
  let lock = (*session).session_lock();                  // A:1615
  let udp = { let _g = gate.enter(); let me = &mut *nn.as_ptr();
              me.flushCloseMessages();                   // A:1618
              if !me.is_shutting_down_ { me.scrapeAndAnnounceMore(); }   // A:1621-1624
              me.announcer_udp_ };                       // borrow and guard end here
  drain(nn);                                             // empty in every reachable path (see §2); TR_ASSERT!(empty) in debug
  (*udp).upkeep();                                       // A:1626, with no announcer borrow live: completions run inline
  drop(lock);
  ```
- `Drop for tr_announcer_impl` (announcer.rs:642-647): `self.flushCloseMessages()`; the queue is dropped with the gate.

Timer and event API calls used (all existing, unchanged, on `port` as it is now): `tr_session::timerMaker()`
(session.rs:712) and `TimerMaker::create()` (timer.rs:150) at announcer.rs:619; `Timer::set_callback` (timer.rs:95) at
announcer.rs:626; `Timer::start_repeating(UpkeepInterval)` (timer.rs:105) at announcer.rs:632. No new timer, no
`start_single_shot` (timer.rs:109), no `run_in_session_thread`; nothing in timer_ev.rs, timer.rs, tr_udp.rs, session.rs or any
C61 file changes. Under C61 (RW-31b) these three calls keep their names (C61's list keeps the event-base/timer API).

Rejected alternative (the literal D-691 reading): queue every transport completion and drain it from a single-shot
timer (`timerMaker().create()` + `start_single_shot(0)`) or the next upkeep. It moves the torrent events of a UDP
timeout and of every `handle_message` completion to a later loop turn (after other timers/sockets), so the event order
differs from upstream; golden `rw20c_udp_timeout_completes_inside_upkeep` fails on it (it asserts the event arrives
inside `upkeep`). It would need a DEV row; the gate design needs none.

## 5. Event order equal to upstream, line by line

- A:1611-1627 `upkeep`: lock (1615), `flushCloseMessages` (1618), walk (1621-1624), `announcer_udp_.upkeep()` (1626). New:
  same calls, same order; the drain between 1624 and 1626 is a no-op unless a transport completed inside
  announce/scrape, which neither transport does (§2 row 1-3; goldens assert no event and a pending UDP request after the
  walk). Completions of 1626 run inline as in upstream (golden: event inside upkeep, re-entrant manual announce works,
  `announce_events == [STARTED, NONE]`).
- A:215-223 `flushCloseMessages`: `stops_` in set order (StopsCompare ascending: volume, then …), each `announce(stop,
  noop)`, then `clear()`. New: `take` then the same loop; golden `rw20c_upkeep_flushes_stops_before_walk` pins volume
  order (10 bytes before 20), stops before the walk's STARTED, flushed once. `rw20_stop_flush_at_shutdown` pins A:148-152.
- A:174-191 / 193-213 `scrape` / `announce`: same asserts, URL dispatch and log; receiver only. The test sink stays first.
- A:1527-1557 `tierAnnounce`: event pull, request, `isAnnouncing`, `lastAnnounceStartTime`, `tier_id`,
  `is_running_on_success`, `announce(...)`. New: same order; `self.announce` instead of the raw call. The `TierKey`
  collected in `scrapeAndAnnounceMore` can no longer go stale during the walk (no completion can run while the guard is up),
  which closes the B65 "tierAnnounce key reused after resetTorrent" note.
- A:1407-1485 `multiscrape`, A:1558-1608 `scrapeAndAnnounceMore`: unchanged logic; `&mut self` walk.
- A:979-1173 `onAnnounceDone`: state updates in the same order; `set_global_address` (A:1044) at the same point (it only
  touches `ip_cache_`, session.rs:3005-3010, so it cannot re-enter the announcer); the events (A:1063 Error, 1077
  ErrorClear, 1109 Warning, 1118/1123 Peers, 1126 Counts) reach the torrent in the same order. Since D-6610 they are
  already delivered after the tier update, at the end of the function (announcer.rs:2706); returning them and delivering
  in `complete_announce` right after the return is the same point. Goldens: `rw20_announce_done_event_order`,
  `rw20c_completion_order_across_responses` (four completions, seven events, exact order).
- A:1318-1405 `onScrapeDone`: per row, tier update then `publishPeerCounts` (A:1398), then the next row; `checkMultiscrapeMax`
  (A:1402) last. New: the row split keeps exactly that interleaving (row's events delivered before the next row's update).
- A:1779 `resetTorrent` / A:1211 `removeTorrent` between a request and its completion: unchanged lookups (by tier id for
  announces: dropped after a reset; by scrape URL for scrapes: reaches the new tier). Goldens
  `rw20c_reset_between_request_and_completion`, `rw20c_completion_after_remove_is_dropped`.
- Second-boundary note: no completion is moved in time, so `tr_time()` readings are those of base.

Deviation rows needed: none for order. Existing `[deviation: announcer.600]` comments (raw receiver) are removed from the
methods that become `&mut self`; announcer.660 (deferred dispatch) is extended in its text to say the delivery is done by
`deliver` after the method returns (same point). `[gap: Rust-only]` for `CompletionGate`.

## 6. torrent.rs call lines

None change. torrent.rs reaches the announcer only through the trait (`addTorrent` torrent.rs:4966, `startTorrent` 4349,
`stopTorrent` 4410, `removeTorrent` 4140, `resetTorrent` 6910) and the `tr_announcer*` free functions (5398, 5423,
5452, 5784, 5796, 6526); none of their signatures change. The tracker callback type `tr_tracker_callback`
(`FnMut(&mut tr_torrent, &tr_tracker_event)`) stays. Nothing to add to the inflight list for torrent.rs.

## 7. Expected unsafe count (scripts/count-unsafe.sh; base announcer.rs 82, announcer_udp.rs 26, announcer_http.rs 9)

announcer.rs, removed (real): startShutdown 3, scrape 4, announce 4, flushCloseMessages 4, Drop 1, root startShutdown 1,
dispatch 1, getTier walk 1, onAnnounceDone 5, onScrapeDone 5, multiscrape 4, tierAnnounce 6, scrapeAndAnnounceMore 5,
upkeep 1 net = 45. Added (concentrated in `complete_announce`, `complete_scrape`, `deliver`, `drain`): about 8.
Expected announcer.rs 82 → about 45 (−37, range −32..−40); announcer_udp.rs 26 → 26; announcer_http.rs 9 → 9;
tests: announcer_test.rs 5 → 5, rw20b_regress.rs 2 → 2, rw20c_regress.rs 9 → 9 (new in this phase). No unsafe moves into a
macro. Base TOTAL with rw20c: 1871 (1862 + 9 test-only).

## 8. Risks and checks for the code phase

- `nn` validity: the closures outlive nothing that upstream's closures do not; the `session->announcer_` test stays first.
- A torrent callback that removes or resets its own torrent: `deliver` puts the callback back only if the entry still
  exists and has none (base: freed while running).
- Miri cannot run these paths (session setup stops at fcntl 0x25, B65); ASan full run at the cell gate covers them.
- Tests to run after the change: rw20c_regress (6, unmodified), rw20b_regress, announcer_test, announcer_udp_test,
  bug54_regress, then the cell gate (G0, full ASan, GS tracker-smoke, GRPC trackerStats/manualAnnounceTime).
