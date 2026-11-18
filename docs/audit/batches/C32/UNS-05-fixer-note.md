# UNS-05 fixer note (C32-SES)

Behaviour-preserving: same threads, same order, same lifetime checks (closures still re-resolve the torrent by id).

## Changes
- shim/ptr.rs, shim/mod.rs: new `SendPtr<T>` (safe `new`, `get`; its one `unsafe impl Send` here); `AssertSend` kept.
- torrent.rs: remove user data -> `SendPtr`; `on_piece_checked` and `on_verify_done` closures capture `(tor_id, SessionPtr)`.
- session_thread.rs: work queue is `Mutex<VecDeque<Box<dyn FnOnce()+Send>>>` (std mutex, was shim::Mutex + UnsafeCell<LinkedList>), drained with `mem::take`; `unsafe` for push/swap removed; thread spawn passes `(Arc<Shared>, SendPtr<event_base>)`. Anchor `[deviation: session_thread.012]` (existing row covers work_queue_ with its mutex).
- web.rs (Impl ptr), verify.rs (worker ptr), torrent_magnet.rs (`SessionPtr`), announcer_udp.rs (tracker ptr), webseed.rs ~992 (only that hunk: `SessionPtr` + `SendPtr`s): `unsafe { AssertSend::new }` replaced by safe wrappers.

## Retained AssertSend (payload is not a pointer, so a Send assertion is genuinely needed)
- session.rs:4411 (`FetchDoneFunc` + `FetchResponse`, non-Send closure), session.rs:6634 (`Box<dyn Timer>`), torrent.rs:7655 (rename callback `Box<dyn FnMut>`), session_thread.rs test ~843 (`Arc<Mutex<Box<dyn tr_session_thread>>>`). Making these safe needs `+ Send` on public callback/Timer types: out of scope.

## DEFERRED (files held by other tracks, compile unchanged)
- peer_io.rs:2282,2283,2288,2310,2349,2350,2356,2370; port_forwarding_upnp.rs:517,1171; session_modes.rs:69; tests/peer_msgs_test.rs; tests/cache_test.rs; tests/p6_ue_regress.rs.
- Test files in my block (c30_tor_regress, tb17_regress, web_test, torrent_magnet_test, cache_session_thread_test) keep their test-side AssertSend (no API changed).

## Tests
`cargo test -p libtransmission --lib -- torrent session_thread magnet verify web announcer_udp c30_tor_regress tb17 cache_session_thread`: 110 passed before and after, same test names. Logs: ci-logs/gr-C32-UNS-05-{before,after}.log. fmt, clippy -D warnings, line-check on the 7 changed upstream files, devcheck 0 findings.

## Unsafe (scripts/count-unsafe.sh)
torrent.rs 332->329, session_thread.rs 24->21, torrent_magnet.rs 8->7, verify.rs 6->5, web.rs 171->170, announcer_udp.rs 121->120, webseed.rs 93->92, session.rs 333->333, shim/ptr.rs +1 (SendPtr impl, with SAFETY). TOTAL 3589->3578 (-11).
