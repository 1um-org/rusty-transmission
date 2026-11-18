# UNS-06 fixer note (B54, worker)

## Changes
- web.rs: `tr_web__FetchOptions::done_func_user_data` removed. New `with_closure(url, done_func, timeout)`; the 4-arg `new` stays as compat (debug-asserts null user data, forwards). `FetchResponse::user_data` kept (always null in the web layer) because the held tests/rpc_test.rs (BUG-20 test) and ip_cache test helper build responses with it. `FetchDoneFunc` stays `Box<dyn FnMut>` (session.rs `run` impls are held by UNS-02; FnOnce would give them an unused_mut warning).
- announcer_http.rs: announce state is `SharedAnnounce` (`Arc<Mutex<AssertSend<http_announce_data>>>`) shared by the IPv4/IPv6 closures; scrape state is a `Box<scrape_data>` moved into its closure. `onAnnounceDone(&SharedAnnounce, resp)`, `onScrapeDone(&mut scrape_data, resp)`, `handleAnnounceResponse(.., log_name)`. Funnels `announce_data_mut`, `scrape_data_mut`, `session_ref` deleted; session read once in one `unsafe` block (url, useAnnounceIP, announceIP) before `fetch`. No more Box::into_raw/from_raw.
- rpcimpl.rs: `tr_rpc_idle_data` is an owned `Box` through `tr_rpc_idle_done`, `AsyncHandler`, all handlers, `add_torrent_idle_data`; fetch closures own it via `owned_done` (no void* round trip). `onBlocklistFetched_owned` is the real fn; `onBlocklistFetched(&resp)` remains as a thin wrapper reading `user_data` (needed unchanged by held tests/rpc_test.rs). rename_path callback still carries the Box as void* (torrent.rs callback API, held).
- webseed.rs: task pointer captured by the closure instead of user_data (`on_partial_data_fetched(task, resp)`); raw task ownership unchanged.
- ip_cache.rs: reverted to base (compat 4-arg path); tests/ip_cache_test.rs: response `user_data` null.
- tests/bug40_regress.rs: two UNS-06 tests (state dropped exactly once after completion; dropped exactly once when web destroyed with a pending request).

## Review round (Send)
`FetchOptions::with_closure` now takes `F: FnMut + Send + 'static` (and `send_done` for struct literals), so the compiler enforces that anything a pending request drops on the curl thread is Send. `FetchDoneFunc` itself stays non-Send (held callers web_test.rs, show.rs, rpc_test.rs, session.rs keep compiling via the 4-arg `new`). Non-Send state is wrapped in `shim::AssertSend` with SAFETY: announce (Arc<Mutex>, atomic refcount, serialised access), scrape Box, rpcimpl `owned_done`, ip_cache weak pointer; webseed task pointer uses `shim::SendPtr`. Tests: bug40_regress `uns06_shared_announce_state_is_dropped_once_across_threads`, `uns06_with_closure_requires_send`. `announce_helpers` made `pub(crate)` for the test.

## Review round 3 (leak unrun)
`web::LeakUnrun<T>` (safe, no unsafe): state owned by a done closure is dropped only on the run path (`take`/`release`, session thread); a closure dropped unrun forgets it, as the base (raw user data never freed). Used by SharedAnnounce (released when all responses are in), the scrape state, rpcimpl `owned_done`. ip_cache reverted to base. Tests: `uns06_unrun_announce_state_is_leaked_and_run_state_dropped_once`, `uns06_leak_unrun_never_drops_unrun_state`. The `announcer` filter shows `announcer_udp::bug25_unspec_request_fails_only_when_no_other_family_is_up` failing (time-dependent `tr_time()`, announcer_udp untouched, not related).

## Unsafe (scripts/count-unsafe.sh)
before -> after: announcer_http 31->9, rpcimpl 152->128, web 170->170, webseed 92->92, ip_cache 24->24. TOTAL 3332 -> 3286 (-46; the 3 Send-wrapper blocks (SharedAnnounce, scrape state, owned_done) are concentrated, the rest removed; the idle-record deref and Box::from_raw/into_raw round trips are gone, not concentrated; the one session deref in announcer_http is a single block).

## Leftovers
- `tr_web::create` still returns `Option<Box<tr_web>>`: held callers session.rs, tests/web_test.rs, show.rs (`.unwrap()`) need it.
- `FetchResponse::user_data` field and 4-arg `FetchOptions::new`: held rpc_test.rs, web_test.rs, show.rs.
- `FetchDoneFunc` FnMut not FnOnce (session.rs held).
- rpcimpl rename_path void* callback (torrent.rs held); webseed task raw pointer (needs webseed task ownership rework).
- `tr_tracker_http_announce` still takes `*mut tr_session` (announcer.rs caller not in list).

## Tests
see ci-logs/gr-B54-UNS06-after.log. GR before-proof: not possible as runtime failure (new API `with_closure` does not exist pre-change; the old design had no drop of announce state on shutdown, it leaked).

## Proposed commit message
UNS-06: web fetch done closures own their state

FetchOptions drops done_func_user_data; announcer_http (Arc<Mutex>/Box state), rpcimpl (owned Box<tr_rpc_idle_data>), webseed and ip_cache capture their state in the closure. Deletes announce_data_mut, scrape_data_mut, session_ref. unsafe 3332 -> 3286. Adds bug40_regress drop-once tests.

Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
