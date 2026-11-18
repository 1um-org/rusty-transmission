# RW-23 rpc_server ownership (fixer note, cell A35)

Branch A35-RW23, base A29 (046335bf). Files: `crates/libtransmission/src/rpc_server.rs`, `crates/libtransmission/src/tests/rpc_test.rs` (tests appended at the end). Public API used by session.rs unchanged in names, argument types and behaviour (`tr_rpc_server::new/load/start`, the `&mut self` setters, `&self` getters). Return types of `settings()`, `url()`, `whitelist()`, `username()`, `get_salted_password()` changed from `&T` to `Ref<'_, T>` (source compatible for every session.rs call; `settings().save()` etc. compile unchanged).

## What changed
- `tr_rpc_server` is now `{ inner: Rc<Inner> }` (rpc_server.rs ~`pub struct tr_rpc_server`). `Inner { session, weak_self, cfg: RefCell<Config>, ev: RefCell<EvState>, login_attempts_: Cell, start_retry_counter: Cell, generation: Cell }`. `Config` = settings and the derived whitelist/c-string/bind-address/web-dir state; `EvState` = httpd, the trampoline argument, the retry timer. No `RefCell` borrow is held across a libevent call: stop_server takes the httpd out of the cell (`mem::take`) before dropping it, the retry timer is taken out of the cell while it is started or stopped (`with_retry_timer`), and every `cfg` borrow is local.
- Construction: `tr_rpc_server::new` builds the `Rc` with `Rc::new_cyclic` (no `Box::into_raw`/`from_raw` dance), then `load` and `start` run on the finished handle. `start_server`, `stop_server`, `restart_server`, `start_retry`, `start_retry_cancel` are `Inner` methods taking `&self` (the free functions `start_server(*mut tr_rpc_server)` etc. are gone; `rpc_server_start_retry`/`_cancel` became `Inner::start_retry`/`start_retry_cancel`).
- Trampoline pointer: the only pointer libevent holds is `Weak::into_raw(weak_self.clone())` passed to `evhttp_set_gencb`, kept in `EvState::gencb_arg` and reclaimed (`Weak::from_raw`) by stop_server after the evhttp is freed. `handle_request` is now a safe `extern "C" fn`: it null-checks the request, borrows the Weak (`ManuallyDrop`), upgrades it, and answers 503 if the server is gone (not reachable while the server drops stop_server first).
- Reply closures and the retry timer capture a `Weak<Inner>`. The BUG-21 `alive_: Rc<Cell<bool>>` flag became `generation: Cell<u64>` bumped by every start and stop; a reply closure holds a `ReplyToken { Weak, generation }` and drops the reply when the server is dropped or the generation moved (same behaviour as the flag; anchor rpc_server.265 kept). Work queued to the session thread (set_enabled, set_port, start) goes through `Inner::run_in_session`, which queues a `SessionWeak` (one `unsafe impl Send`, used only on the session thread, same rule as the raw pointer it replaces).
- `EvRequest(NonNull<evhttp_request>)` + `EvBuf` (owned evbuffer, freed by Drop) wrap every libevent request call used by the handlers (peer, headers, command, uri, host, body, reply); accessors null-check and copy. All handlers (`send_simple_response`, `make_response`, `serve_file`, `handle_web_client`, `handle_rpc*`, `isHostnameAllowed`, `test_session_id`, `is_authorized`, `is_address_allowed`) take `EvRequest` / `&Inner`; the former `pub` free functions are private now (their only user is this file; nothing in other files referenced them: `rpc_gzip` stays `pub`).
- `Drop for tr_rpc_server` stops the server first (same shutdown order) and skips stop_server only for a null session (unit tests).
- Header values are cut at the first NUL (as the old C strings were), so `send_simple_response`, `Location`, session id, version, date headers produce the same bytes.

## Behaviour
Identical HTTP status/headers/bodies, shutdown order (stop_server first, then fields), reply inside callback. Only addition: the unreachable 503 in the trampoline when the Weak is dead. All `[deviation: rpc_server.N]` anchors kept (set identical to before: 35 ids); the `//|` lines are untouched (line-check OK, 1257 lines).

## Tests (logs: ci-logs/gr-A35-RW-23-{before,after}.log)
- New behaviour locks over a real loopback socket in `tests/rpc_test.rs`: `RpcTest_Rw23HttpHandshakeAndReply` (409 + session id + rpc version, 200 reply sent from the rpc callback with Content-Type, 404 escaped body, OPTIONS 200, 501, 301 Location, Server/X-Frame-Options headers), `RpcTest_Rw23DisableStopsTheListenerAndEnableRestarts`, `RpcTest_Rw23PortChangeRestartsTheListener`, `RpcTest_Rw23SessionCloseWithRequestInFlight`. Before: 4 passed on the unmodified code (the old code had no observable defect for these paths, so they are locks, not fail-before tests). After: 4 passed.
- New ownership tests in `rpc_server::rw23_tests` (9): reply token dies with the server / does not keep it alive / dies on stop or restart, construction starts nothing, handle drop, retry timer helper, `EvRequest::new(null)`, trampoline with a null request, EvBuf. They cannot compile before (`Inner`, `ReplyToken`, `EvRequest`, `EvBuf`, safe `handle_request` do not exist in the old code), which is the "cannot compile before" case; they pass after.
- Existing tests adapted only where the API changed: `bug21_tests::bare_server` (builds the handle around `Inner`; the ManuallyDrop/`drop_in_place` cleanup is gone because Drop now handles a null session), same assertions.
- After run: `cargo test -p libtransmission --lib -- rpc_server rpc_test Rw23 uns23_gzip session_test`: 66 passed, 0 failed, 2 ignored (pre-existing DISABLED_ tests).
- fmt --check clean; `clippy -p libtransmission --all-targets -- -D warnings` clean; line-check OK; devcheck: 1739 DEV rows, findings 0.

## Unsafe (scripts/count-unsafe.sh)
rpc_server.rs: 120 unsafe / 119 SAFETY before, 52 unsafe / 52 SAFETY after. TOTAL 3631 -> 3563. No other module touched.

## Records the paperwork worker should write
- DEVIATIONS: rows whose text names `alive_` or the raw `server_mut` pointer: rpc_server.158 (`arg` is now the leaked `Weak<Inner>`) and rpc_server.265 (liveness flag is now the `generation` counter / `ReplyToken`) should get reworded; anchors are still in the code. Optional new row rpc_server.269 for the trampoline's 503 on a dead Weak (not reachable) and rpc_server.270 for the `Ref<'_, T>` return types of the config getters (id free: last used 268 on A29/B31).
- LEDGER: no change (the `//|` lines are kept; module is not 1:1-dropped).
- UPSTREAM_BUGS: none.

## Limitations / DEFERRED
- DEFERRED: none; session.rs/rpcimpl.rs/daemon.rs untouched.
- The setters stay `&mut self` and `RefCell`/`Weak` are not thread-safe: a setter called from a foreign thread (tests, daemon main thread) while the session thread handles a request can race on the cells. The old code raced on the plain fields the same way; the design (RW-23) accepts it. The closures queued to the session thread clone the `Weak` on the caller thread.
