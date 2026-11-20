# RW-20 rest, code phase: fixer note (B79, worker B79-4)

Base 82f22f91; branch B79-RW20 (step 1 commit 5da8dda6: design revised after review B79-R1, golden 7a). Design:
`RW20-design.md` (its §9 "Review B79-R1 resolution" wins over §1-§8). Paths under `crates/libtransmission/src/`.

## What changed (announcer.rs only; no session.rs, torrent.rs, web.rs, timer, C61 file)

- **Bodies under `&mut self`, no raw walks.** `announce`, `scrape`, `flushCloseMessages` are `&mut self`;
  `upkeep_helpers::{scrapeAndAnnounceMore, multiscrape, tierAnnounce}` take `&mut tr_announcer_impl`; upstream's
  `onAnnounceDone` body is `onAnnounceDone_tier(&mut self) -> Option<(torrent id, events)>`; each `onScrapeDone` row runs under
  one scoped `&mut` (`'cont_1` block) and its event is delivered before the next row (upstream interleaving, golden 7a).
  `tr_torrent_announcer::getTier`/`getTierFromScrape` return `Option<&mut tr_tier>`, `tr_tier::useNextTracker` returns
  `Option<&mut tr_tracker>`, `announce_helpers::getTier` returns `Option<(&mut tr_tier, has_callback)>` (finding 9).
- **Completion gate** (`CompletionGate`, announcer.rs:705; D-691 read as ruled by COORD 79: no timer, no loop turn). A depth
  counter plus a FIFO queue in a separate `Rc`. Transport closures (tierAnnounce, multiscrape) capture the announcer's root
  pointer (`self_ptr_`, the `Box::into_raw` pointer; a pointer derived from `&mut self` would die with the borrow) and the
  gate; they call `onAnnounceDone_gated`/`onScrapeDone_gated` (742/754), which queue while the gate is busy and otherwise
  run the entry at once (the upstream point). `drain` (766) runs queued completions oldest first while depth is 0.
- **Outermost entries** `onAnnounceDone`, `onScrapeDone` and `upkeep` keep their names and `*mut Self` first parameter, so no
  existing test line changes for them (D-697). Each makes one scoped `&mut`, calls the `&mut self` body under a gate scope,
  delivers with no borrow live, then drains. `upkeep` keeps A:1611-1627 in order: lock, flush, walk (one `&mut`, one gate
  scope), drain, `announcer_udp_.upkeep()` with no announcer borrow live (UDP completions inline, as upstream), lock dropped
  last. `startShutdown` is NOT one of them (review B79-R3): it is `pub fn startShutdown(&mut self)` (announcer.rs:677), no
  gate scope and no drain; the root calls it through its one `unsafe { (*self.inner.as_ptr()).startShutdown() }`
  (announcer.rs:1078, SAFETY comment above it).
- **Finding 1**: `publish_helpers::has_callback` (session → root → impl lookup) and `dispatch` are gone. The helpers take
  `&mut tr_tracker_events { has_callback, list }`; `has_callback` comes from the same `torrents_` entry as the tier. The
  Peers/Counts debug logs stay inside `if has_callback`, as upstream. Audit: no `torrent_announcer_of`/`_ptr`/
  `announcer_impl_of` under `&mut self` (`for_each_tier_mut`, 2472, remains only in the torrent-facing free functions).
- **Finding 2**: `deliver` (786) re-looks up the entry and the torrent by id before each event; entry gone → stop; torrent
  gone → stop; no callback → skip the event (base `dispatch`). The callback is taken out of the entry for the call and put
  back only if the entry still exists and has none. Test 7c.
- **Finding 3**: no empty-assert after the walk. An HTTP completion run inline by DEV web.610 inside `announce`/`scrape`
  during the walk is queued and delivered by the drain after the walk, before `announcer_udp_.upkeep()`, in the same upkeep.
- **Finding 4**: the gate depth covers a completion's delivery, so an entry or root call made from a torrent callback never
  drains in the middle of another completion. Test 7b.
- **Finding 5**: trait `tr_announcer::upkeep`/`startShutdown` take `&self` (session.rs:6676/6736 unchanged, auto-ref).
- The `[deviation: announcer.600]` markers (raw receiver) are removed from every method (none left in the file).

## Raw receivers left (file:line, home)

`upkeep` (announcer.rs:3680), `onAnnounceDone` (2502) and `onScrapeDone` (3088) stay `unsafe fn` entries over `this: *mut Self`
BY NECESSITY (review B79-R3): a completion re-enters the announcer inline at the upstream point (UDP upkeep, a transport
callback), so a protected `&mut self` cannot span the call that delivers it; the gate (`*_gated`, 742, 754) decides at the
moment of arrival whether the entry may run. The timer closure (announcer.rs:632) and the transport closures hold the
announcer pointer, as upstream's lambdas hold `this`/`announcer`, and the existing tests call these entries by that shape
(announcer_test.rs:614, 624; rw20b_regress.rs:48; rw20c helpers). The internal steps `onAnnounceDone_now`, `onScrapeDone_now`,
`drain` (766), `deliver` (786), `*_gated` (742, 754) are `unsafe fn` over the same pointer. Home: RW-19 (session-owned
announcer handle). Not left: any raw walk, raw tier/tracker lookup, or session -> root -> impl lookup under `&mut self`.

Gate coverage of the root: the root's add/start/stop/reset/remove run WITHOUT a gate guard (design §4 said otherwise); none of
them reaches a transport (add/start/stop/reset/remove only queue or update state; the stop message is sent by
`flushCloseMessages` from `startShutdown` or by the upkeep). `startShutdown` now runs without a gate scope as well; a
transport completion that DEV web.610 would run inline inside its `flushCloseMessages` is not queued there. No test covers
the DEV web.610 inline HTTP completion end to end (tracker URLs are validated on add, so a failing inline completion cannot
be produced through the public API).

## Sentences for paperwork (do not edit the record files here)

- DEV web.610, add: "B79 RW-20: in the announcer such an inline completion arrives while the upkeep walk holds the
  announcer; it is queued (announcer.rs CompletionGate) and delivered when the walk ends, before
  `announcer_udp_.upkeep()`, in the same upkeep (base delivered it inline in the middle of the walk; upstream never
  completes such a request inline)."
- DEV announcer.660, qualify "no event-order change" as: "no event-order change, except that a torrent callback that
  re-enters the announcer sees the tier after the update (upstream: before); the delivery is done by
  `tr_announcer_impl::deliver` right after the body returns."
- DEV announcer.600 (raw receiver): no method carries it any more; the three outermost entries (upkeep, onAnnounceDone, onScrapeDone) are `[gap: Rust-only]` with
  the reason above. Paperwork retires or rewords the row.
- DECISIONS (COORD): the no-timer reading of D-691 (accepted by COORD 79).

## Test-change table (D-697)

No existing test line changed. `rw20c_regress.rs` lines changed in step 1 (5da8dda6, the golden file of this unit, before
the code change): header bullet added; `rw20c_ref(tor)`/`rw20c_ref(session)` → shared `torr(tor)`/`session_ref(session)`
(finding 8, read-only accessors, same values); the four `unsafe { (*session).announcer_udp_…is_idle() }` → `session_ref(…)`
(finding 8); comment of the queue check in `rw20c_udp_timeout_completes_inside_upkeep` corrected (finding 6). No assertion
changed. Added: golden 7a `rw20c_scrape_rows_interleave_update_and_publish` (passes on base, `ci-logs/rw20c-goldens2-B79-4.log`),
post-change 7b `rw20c_gate_fifo_and_outermost_drain`, 7c `rw20c_callback_removes_own_torrent_stops_delivery`.

| file:line | old | new | reason |
|---|---|---|---|
| (none in step 2) | | | the goldens of step 1 pass unchanged |
| tests/announcer_test.rs:840 | `tr_announcer_impl::startShutdown(announcer);` | `(*announcer).startShutdown();` | call form only (startShutdown is a `&mut self` method, review B79-R3); same call, same assertions |
| tests/announcer_test.rs:843 | `tr_announcer_impl::startShutdown(announcer);` | `(*announcer).startShutdown();` | call form only, as :840 |

## Runs (dev container, warm target/linux)

- Step 1, base production code: rw20c_regress 7/7 (`ci-logs/rw20c-goldens2-B79-4.log`, load 2.76 → 4.02).
- After: `ci-logs/rw20-after-B79-4.log` (load 7.38 → 5.00): filters rw20c_regress rw20b_regress announcer_test
  announcer_udp_test bug54_regress announce_list_test: 86 passed (34 announce_list_test, 21 announcer_test,
  17 announcer_udp_test, 2 bug54_regress, 3 rw20b_regress, 9 rw20c_regress), rc 0; `cargo test -p libtransmission --lib
  announcer`: 50 passed, rc 0.
- `cargo fmt --all --check`: rc 0 (`ci-logs/rw20-fmt-B79-4.log`).
- ASan (container, nightly, `scripts/asan.sh test` tests::rw20c_regress rw20b_regress announcer_test announcer_udp_test
  bug54_regress announce_list_test), on the final tree (after rustfmt of the test file): exit 0; 34 + 21 + 17 + 3 + 9 + 2
  passed, every group `LEAK-EXIT+LEAK(harness)` (accepted harness class), no ASan error (`ci-logs/rw20-asan-B79-4.log`,
  load 4.47 → 7.21). `ci-logs/asan-p4.log` restored after the run.

## Unsafe count (scripts/count-unsafe.sh, rc 0)

| file | before (5da8dda6) | after |
|---|---|---|
| announcer.rs (production) | 82 | 71 |
| announcer_udp.rs (production) | 26 | 26 |
| announcer_http.rs (production) | 9 | 9 |
| tests/rw20c_regress.rs | 5 | 7 (+2: the two post-change helpers `rw20c_announce_gated`, `rw20c_drain`) |
| tests/announcer_test.rs, rw20b_regress.rs, announcer_udp_test.rs | 5, 2, 18 | 5, 2, 18 |
| TOTAL | 1867 | 1858 (production −11, test +2) |

Nothing moved into a macro or a safe helper: the removed unsafe are raw receivers and raw walks that became `&mut` code
(scrape/announce/flushCloseMessages/multiscrape/tierAnnounce/scrapeAndAnnounceMore/getTier and the `&mut *tier_raw`
re-derivations, dispatch, has_callback). Diff of announcer.rs (keywords outside comments; a rewritten line counts on both
sides): 50 removed, 39 added. The added ones are the entries' scoped borrows, the gate's `unsafe fn`s (`*_gated`, `drain`,
`deliver`, `*_now`), the session/torrent-list reads and the UDP calls that remain, each with its own SAFETY line. That is above design §7's estimate (about 8-12 added,
82 → about 45): §7 assumed the entries become `&mut self` and the call shapes of the tests change; under D-697 the three
entries keep the pointer form and their internal steps stay `unsafe fn`.

## Timer and event API calls used

None new. Unchanged existing calls: `timerMaker().create()` (announcer.rs:621), `Timer::set_callback` (632),
`Timer::start_repeating(UpkeepInterval)` (638). No `start_single_shot`, no `run_in_session_thread`.
