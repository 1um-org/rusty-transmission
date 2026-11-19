# BUG-82 fixer note (A73)

Bug: `webseed.rs` `request_spans` pushed the first `Fetch` before `Publish(SentRequest)`. A fetch that completes inline
(bad URL, deviation web.610) published `Rej` and `UnsetRequests` first; the wishlist's `on_got_reject` then reset nothing,
the late `SentRequest` removed the blocks from `unrequested`, and they were never offered again.

Fix: in `request_spans`, `set_span` and `Publish(SentRequest)` now come before `request_next_chunk` (upstream order,
webseed.cc request_blocks). `request_next_chunk` does not read `active_requests`. No `//|` lines touched.

Changed existing-test lines (rw10_webseed_golden.rs, `rw10WebseedRequestBlocksDefersTheInlineFailureOfABadUrl`):
- wait predicate: added `&& any Sent` (the wait now needs two Rej and the Sent). Reason: assert the order.
- added `assert_eq!(ev, [Sent{0,32768}, Rej(0), Rej(1)])`. All existing asserts unchanged. Fails 3/3 before the fix
  (order Rej, Rej, Sent), passes after.

(b) production-shaped test: not feasible. A webseed URL reaches the swarm only through `tr_urlIsValid`, the same parser
`tr_web::fetch` uses, so a torrent cannot carry a URL that fails inline; an attempt with "not a url" gave
`webseed_count() == 0`. Reliance on (a), which creates the webseed directly as the rw10 tests do. The path is reachable in
production only through other inline completions.

Paperwork: DEVIATIONS rows web.610 / webseed rows do not describe the old order (no row found by grep in this tree).
Unsafe count: unchanged (see ci-logs/unsafe-*-A73-BUG82.log).

## Review (opus): ACCEPT

- Comment nits fixed: the doc comment above `request_spans` now says the span is marked requested and `SentRequest` is published first, then its first fetch is queued; the "upstream order" comment now says it matches upstream's observable order (upstream webseed.cc:281-284 calls request_next_chunk before set_span/publish, but upstream web.cc fetch always queues, so the result always arrives after SentRequest; here a bad URL completes inline, so the publish must come first). `//` comment lines only in webseed.rs.
- Reach: test-only in practice. `tr_web::fetch` completes inline only when the URL does not parse (web.rs:756-764, DEV web.610). Shutdown and web_ None drop the fetch without calling the done function. Every production webseed URL passes `tr_urlIsValid` (magnet_metainfo.rs:498, torrent_metainfo.rs:911), which uses the same parser, and makeUrl only appends a percent-encoded path. So the stall (the wishlist loses blocks when GotRej precedes SentRequest) was reachable only by the test. The fix restores upstream order for robustness.
