# RF4g-1 applied (review-fix, D-102 (a)-(d): announcer.rs, announcer_udp.rs)

Files: crates/libtransmission/src/announcer.rs, announcer_udp.rs, DEVIATIONS.md. stubs/announcer_http.rs needed no edit (it names the aliases, which changed type in place).
Result: CI PASSED (ci-logs/ci-run-p2w4-RF4g-1.log, second run; the first failed only on count-unsafe: `unsafe fn` heads without a SAFETY line, added); cargo test --workspace 544 passed / 0 failed / 9 ignored (ci-logs/cargo-test-p2w4-RF4g-1.log); pass-compare 367/367/0/0, extra 7 (ci-logs/pass-compare-p2w4-RF4g-1.log); line-check OK (announcer.rs 2000, announcer_udp.rs 912); count-unsafe MISSING 0. No `//|`/`//@` line edited; no test touched.

## (a) Aliasing, raw receiver / place expressions
- R4g-1 4: applied. `publishMessage/ErrorClear/Warning/Error/PeerCounts/PeersPex` are `unsafe fn(tier: *mut tr_tier, ..)` (DEV announcer.601); no reference to the tier across `callback`; log macros get a short-lived `&tr_tier` that ends before the callback.
- R4g-1 5 / R4g-2 C2: applied. `tr_announcer_impl::announce` and `scrape` are `unsafe fn(this: *mut Self, ..)`; callers (`flushCloseMessages`, `tierAnnounce`, `multiscrape`) call `tr_announcer_impl::announce(ptr, ..)`.
- R4g-2 3: applied. `tr_announcer_impl::upkeep(this: *mut Self)`; `flushCloseMessages`, `startShutdown` also raw (they reach `announce`); timer closure, `Drop`, and the `impl tr_announcer` forwarders adjusted.
- R4g-2 4: applied. `tierAnnounce(announcer, tier_raw: *mut tr_tier)`; the local `&mut tr_tier` ends at its last use (`tier.id`) before `announce`.
- R4g-2 C1: applied. `onAnnounceDone(this: *mut Self, ..)`, `onScrapeDone(this: *mut Self, ..)`. The local `tier` reference is re-derived from `tier_raw` after `set_global_address` and after each publish helper (the helpers get `tier_raw`). DEV announcer.600.
- R4g-3 3: applied for the tracker and impl levels. `tau_tracker::{on_connection_response, upkeep, fail_all, timeout_requests, timeout_requests__2, maybe_send_requests, maybe_send_requests__2}` are raw-receiver associated fns with place-expression field access; `tr_announcer_udp_impl::{announce, scrape, upkeep, handle_message}` raw receiver, tracker reached through `*mut tau_tracker`. DEV announcer_udp.600.
- R4g-3 2: applied. The DNS thread body reads only `mediator_`, `host_lookup`, `port`, `authority` through the raw pointer (`log_name()` replaced by `&*authority`); the spawner's `addr_[ipp] = None` precedes the spawn and the future is stored with a place-expression write to `addr_pending_dns_`.
- R4g-3 C2: no reachability proof needed (per D-102).
- Not applied (not named by D-102): request-level `tau_*_request::fail/on_response` and `tau_announce_data::on_response` still take `&mut self` (the request is reached through a raw element pointer for the call). A re-entrant `tracker.upkeep` walk could read `sent_at` of the request whose callback is running; carry to the Phase 4 Miri list if the COORD wants it. The trait boundary (`impl tr_announcer_udp` / `impl tr_announcer` forwarders take `&mut self` from the dyn call) is inherent to the trait receivers.

## (b) R4g-3 1 walks
Applied. `mem::take` and the pop-front/push-back forms are gone. The walks (`fail_all`, `timeout_requests<T>`, `maybe_send_requests<T>`, impl `upkeep`, `handle_message`) are index loops re-reading the live list through a raw pointer (callbacks-statics.md item 12): callbacks see the live list and appended requests are visited. Erase is `split_off`/`pop_front`/`append`; after a callback the position is found again by element address (also fixes a latent `split_off` panic if a callback cleared the list). DEV announcer_udp.050 CORRECTED, .051 WITHDRAWN (tags removed), .100 text updated.

## (c) R4g-1 6
Applied. `tr_scrape_response_func` / `tr_announce_response_func` are `Option<Box<dyn FnMut ..>>`; udp fields `on_response_` take the alias type (no `Option<Option<..>>`), ctors store `on_response` directly, `has_callback`/`request_finished`/`on_response` test the Option; call sites pass `Some(Box::new(..))`. announcer_http.rs stub signatures unchanged (alias).

## (d) R4g-3 4
Applied. `announce`, `scrape`, `upkeep`, `handle_message`, `is_idle` are inherent methods in their own `impl tr_announcer_udp_impl` blocks at their positions; one forwarding `impl tr_announcer_udp for tr_announcer_udp_impl` right after the struct.

## Notes
- New DEV rows: announcer.600, announcer.601, announcer_udp.600; announcer.053 text updated (rows I rewrote carry current `src/` locators; the rest of the locator sweep is RF4g-2).
- `[no-equivalent: local reference alias ...]` comments, fmt DEV rows, tag order and hoists outside the lines I touched are left for RF4g-2.
