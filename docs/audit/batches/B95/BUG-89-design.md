# BUG-89 design note: daemon start-up race (B95, track B, D-19047)

## Problem (measured on c4fc9827)
- The RPC server is built inside `tr_session::new` (session.rs ~8410, upstream session.cc constructor member
  initialiser `rpc_server_{ std::make_unique<tr_rpc_server>(this, ...) }`). Its constructor calls `load()` and then
  `start()`, which queues `start_server` on the session thread (rpc_server.rs ~2607-2612, ~2747). So the server can bind
  and answer while main is still inside `tr_session::new`, i.e. before `tr_sessionInit` returns.
- The daemon registers its callback only after `tr_sessionInit` returns (daemon.rs ~827; upstream daemon.cc:888 then
  :904). A `session-close` answered in between reaches `rpcNotify` with no callback: 200, ignored, the daemon keeps
  running.
- `rpc_func_` / `rpc_func_user_data_` are plain fields: written by `tr_sessionSetRPCCallback` on main, read by
  `rpcNotify` on the session thread, with no synchronisation (data race in our code).
- Regression evidence on the base (test `crates/daemon/tests/bug89_daemon.rs` plus the debug hook only):
  `left: None right: Some(0)` / `test result: FAILED. 0 passed; 1 failed` (log: "Listening for RPC" at 17:14:50.199,
  "Loading settings" at 17:14:54.200, the 200 arrived in between and the daemon never exited).

## Forms considered

| # | Form | Pros | Cons | unsafe delta | C-API impact |
|---|------|------|------|--------------|--------------|
| A | Daemon calls `tr_sessionSetRPCCallback` earlier (no library change) | daemon-only | impossible: there is no session before `tr_sessionInit` returns, and the server may already answer inside it | 0 | none |
| B | Only make the pair a synchronised field (Mutex) | fixes the data race | leaves the gap: goal (1) not met | -2 | none |
| C | New `tr_sessionInitWithRPCCallback(config_dir, mq, settings, func, user_data)`; it stores the pair right after `tr_session::new` returns, before `run_in_session_thread(initImpl)` | small; `tr_sessionInit` keeps its signature | NOT sound: `start_server` is already queued inside `tr_session::new`, so the session thread can answer a request between the constructor's end and the store (narrow, but the same race) | ~0 | add one fn |
| D | C, plus the pair passed into the constructor: new sibling constructor `tr_session::new_with_rpc_func(config_dir, settings_dict, func, user_data)` whose struct literal initialises the pair; `tr_session::new` keeps its signature and delegates with `(None, null)`; the pair becomes one `Mutex<(tr_rpc_func, *mut c_void)>` | the callback is in the session object before `tr_rpc_server::new` queues `start_server`, so the queue hand-off orders it before any request; the Mutex makes later `tr_sessionSetRPCCallback` calls (any thread) race-free; no existing public signature changes | needs the constructor header lines of `tr_session::new` (session.rs ~8297-8300), outside the ranges granted for this unit | about -2 (two `unsafe` reads in `rpcNotify` become one locked copy; the setter's two writes become one) | add one fn (`tr_sessionInitWithRPCCallback`); `tr_sessionSetRPCCallback` unchanged in shape |
| E | Latch: `rpcNotify` blocks until init has published the callback | no constructor change | session thread waits on main: deadlock risk if the constructor ever waits on the session thread; sessions built without `tr_sessionInit` (unit tests) would hang on the first notify | +1 or more | none |
| F | Delay `start_server` until init ends (or until a callback is set) | closes the gap for every client | changes rpc_server.rs (not allowed for this unit) and the documented start order of the whole library | n/a | behaviour change |
| G | Pending notifications recorded while no callback is set, replayed when init stores one | no constructor change | replay runs the callback late and out of order; extra state; differs most from upstream | +1 | none |

## Chosen: D (granted by COORD 96; D-10210)
- Only D both guarantees the order (goal 1) and removes the data race (goal 2) without changing an existing public
  signature and without touching rpc_server.rs. C alone is the form fully inside the granted ranges, but it is not sound
  (the constructor already queues the server start).
- Shape: `tr_sessionInit` (unchanged signature) and the new `tr_sessionInitWithRPCCallback` share one body (the `//|`
  lines stay above it); the body calls `tr_session::new_with_rpc_func`; `tr_session::new` stays and delegates. The daemon
  calls `tr_sessionInitWithRPCCallback(..., Some(on_rpc_callback), &self.stop)` and no longer calls
  `set_rpc_callback` after the init. `rpcNotify` copies the pair out under the lock and calls without holding it (the
  callback may re-enter `tr_sessionSetRPCCallback`).
- Records: UPSTREAM_BUGS UB-daemon-002 (upstream daemon.cc:888/:904 same order); DEVIATIONS session.613 (the pair is one
  Mutex field, the constructor/init take the callback) and daemon.260 (the callback is passed to the init).
- The contended-config-dir path: with the callback set early, a session-close there only stores the stop flag in
  `StopHandle` (a field of the boxed `DaemonRt`, which outlives the session thread joined by `tr_sessionClose`); start()
  then returns its error as before.

## rw31e_daemon.rs settings.json wait (C87, D-19047)
- With D, every request the server can answer finds the callback already set, so a session-close sent before
  settings.json exists stops the daemon at the next status tick. The product then guarantees the order; the wait in the
  three session-close tests is no longer needed for correctness and stays as a harmless guard (it only delays the first
  request until start-up is done; it also keeps the tests independent of this fix). Not changed or removed.

## Implementation (B95-89, D-10210..D-10213)
- session.rs (c4fc9827 ranges 2955-2975, 3715-3725, 4864-4990, 7695-7715, 8290-8360 only): rpcNotify copies
  `(func, user_data)` out of `rpc_func_: Mutex<(tr_rpc_func, *mut c_void)>`; the guard is a temporary of that
  statement, so the lock is released before the callback runs (no lock across the callback, which may re-enter the
  session and call tr_sessionSetRPCCallback). tr_sessionSetRPCCallback stores both values in one locked write.
  `tr_session::new` delegates to the new `tr_session::new_with_rpc_func` (pair set in the struct literal, before
  `tr_rpc_server::new` queues the start); `tr_sessionInit` delegates to the new `tr_sessionInitWithRPCCallback` (the
  `//|` lines stay above its body). Existing public signatures unchanged.
- Poisoning: `lock().unwrap_or_else(PoisonError::into_inner)`. The lock only guards two Copy values and nothing that
  can panic runs while it is held, so poisoning cannot happen in practice; reading/writing through it adds no panic
  path that upstream lacks.
- daemon.rs: start() calls `tr_sessionInitWithRPCCallback(..., Some(on_rpc_callback), &self.stop)`; the private
  `SessionRef::set_rpc_callback` and its call after the init are removed.
- Test hook `bug89_test_gap` (daemon.rs) stays: `#[cfg(debug_assertions)]` only, env `TR_DAEMON_BUG89_GAP_MS`, documented
  at the hook and in the test header; a release binary has no hook.
- Records: DEV session.613, DEV daemon.260, UB-daemon-002 (fixed in port).

## Evidence
- Before (c4fc9827 + test + hook): `left: None right: Some(0)` / `test result: FAILED. 0 passed; 1 failed`.
- After (B95-89): `test bug89_session_close_in_startup_gap_stops_daemon ... ok` /
  `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.13s`.
- `cargo test -p daemon`: 26 passed, 0 failed (lib 8, bug50b 2, bug89 1, rw25 7, rw31e 6, uns19 2).
- libtransmission `tests::rw18_regress tests::rw31d_web_listener tests::bug86_regress` (all users of
  tr_sessionSetRPCCallback): `68 passed; 0 failed; 1 ignored` (the ignore is the existing UB-daemon-001 W22 cfg).
- fmt check rc 0; devcheck 0 findings; count-unsafe 1812 -> 1808 (-4).

## Status
Done on B95-89, lands with B95. rw31e_daemon.rs: only a stale doc comment is reworded (see "Changed lines of existing tests"); its settings.json wait stays as a harmless guard.

Re-export of `tr_sessionInitWithRPCCallback` in transmission.rs is deferred (file held by track A); its home is the next unit that touches transmission.rs.

## Changed lines of existing tests
`crates/daemon/tests/rw31e_daemon.rs`, doc comment of `session_id` (comment lines only, no code line changed):
- Old: "First waits until main has registered the RPC callback (D-19047): main writes conf/settings.json right after set_rpc_callback, and a session-close that arrives before that gets its 200 but never stops the daemon."
- New: "First waits until main has written conf/settings.json. Kept as a harmless guard (D-10210..D-10213): since BUG-89 the RPC callback is set inside tr_sessionInit, before the server answers, so a session-close can no longer be lost in a startup gap."
- Reason: set_rpc_callback no longer exists and the described startup gap is fixed by BUG-89 (review-BUG-89, required item 1).

## Changed test lines after review
`crates/daemon/tests/bug89_daemon.rs` (test written by BUG-89, changed in B95g; D-10240):
- `free_port()` replaced by `two_free_ports()` (both probe listeners held at once, as in rw25_daemon.rs, HK-31).
- `start()` takes `peer_port` and passes it to `-P`, instead of calling `free_port()` a second time.
- `bug89_session_close_in_startup_gap_stops_daemon` gets `(rpc_port, peer_port)` from `two_free_ports()`.
- Reason: two sequential free_port() calls could return the same port for `-p` and `-P`.
