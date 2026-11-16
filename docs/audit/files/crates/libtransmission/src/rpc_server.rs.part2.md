# crates/libtransmission/src/rpc_server.rs lines 1277-2549
lines: 1273 | unsafe: 90

## BUG?
- crates/libtransmission/src/rpc_server.rs:1305 — `shim::cstr_to_sv(remote_host)` runs with no null check, and remote_host stays null when `evhttp_connection_get_peer` fails, so this is UB on that path.
- crates/libtransmission/src/rpc_server.rs:1411 — `CStr::from_ptr(address)` in `is_address_allowed` has no null check, and a null peer address reaches it whenever the whitelist is enabled.
- crates/libtransmission/src/rpc_server.rs:1653,1667,1699,1772,1831 — the five log calls dereference `remote_host` unconditionally via `CStr::from_ptr`, the same null hazard as 1305; upstream passes it to fmt unchecked as well.
- crates/libtransmission/src/rpc_server.rs:1833 — the 404 path sends the raw request URI as the HTML body with no escaping, so the URI is reflected into the response (upstream line 1832 does the same).
- crates/libtransmission/src/rpc_server.rs:1331 — the reply closure captures raw `req` and `server` pointers and is only sound if `tr_rpc_request_exec` invokes it before `handle_rpc_from_json` returns and the libevent request is freed; that is not checkable in this range.
- crates/libtransmission/src/rpc_server.rs:1957 — `rpc_server_start_retry_cancel` sets `start_retry_timer = None`, dropping the boxed timer and closure at 1933 while that closure is still executing (1933 -> start_server 2025 -> cancel 2130), which is a dangling-closure hazard.
- crates/libtransmission/src/rpc_server.rs:2499 — `load()` queues `start_server` with a raw `self` pointer and keeps `&mut self` live through 2538, so session-thread writes to `httpd` and the retry fields can overlap a live `&mut`.
- crates/libtransmission/src/rpc_server.rs:2139,2546 — `Drop` calls `stop_server`, which dereferences `(*server).session` for `unique_lock`, so it is a use-after-free if the session is destroyed before the server (upstream destructor has the same order; verify owner order).
- crates/libtransmission/src/rpc_server.rs:2352 — the debug log writes the salted password hash (upstream line 2350 does the same), so credential material reaches the log.
- crates/libtransmission/src/rpc_server.rs:1908 — `format!("0{:o}", socket_mode)` prints mode 0 as "00", whereas C++ `{:#o}` prints "0" (minor divergence).
- crates/libtransmission/src/rpc_server.rs:1870 — `path_bytes[TrUnixSocketPrefix.len()..]` panics on a path shorter than the prefix, where C++ pointer arithmetic is unchecked; only the caller's `is_unix_addr` check guards it.

## UNSAFE
- crates/libtransmission/src/rpc_server.rs:1284,1337,1345,1351,1354,1357,1369,1372,1376,1478,1536,1607,1638,1641,1677,1680,1693,1702,1727,1744,1803,1808 — FFI-required — libevent request, header, command and evbuffer calls on the live `req`; each needs its own SAFETY comment.
- crates/libtransmission/src/rpc_server.rs:1298,1634 — FFI-required — `libevent` `evhttp_connection_get_peer` out-parameter; the `*const`→`*mut` pointer cast is the R4.13 cast from the const-declared `remote_host`.
- crates/libtransmission/src/rpc_server.rs:1288,1624 — removable-trivially — declare `remote_host` as `*mut c_char` to match libevent's `char**` out-parameter and drop the cast at 1298 and 1634 (the `const` form is a C++ `char const*` mirror).
- crates/libtransmission/src/rpc_server.rs:1305,1411,1502,1564,1730,1869,1653,1667,1699,1772,1831 — FFI-required — `CStr::from_ptr` / `cstr_to_sv` reads of libevent-owned C strings; removable-with-refactor (one null-checked `peer_host()` returning `Option<&CStr>` at the boundary) would also fix the null hazards in BUG?.
- crates/libtransmission/src/rpc_server.rs:1542,1539 — FFI-required — `evhttp_find_header` returns a header C string that is compared against the session id via `CStr::from_ptr`.
- crates/libtransmission/src/rpc_server.rs:1591 — FFI-required — `handle_request` is the `extern "C"` libevent generic callback and must stay `unsafe extern "C" fn`.
- crates/libtransmission/src/rpc_server.rs:1444,1864 — FFI-required — `std::mem::zeroed()` for `sockaddr_storage` and `sockaddr_un` buffers passed to libevent and libc.
- crates/libtransmission/src/rpc_server.rs:1451,1890,1915,1879,1903,2169,2019,2040,2044,2075,2116,2424 — FFI-required — libevent and libc calls (`evutil_parse_sockaddr_port`, `evconnlistener_new_bind`, `evhttp_bind_listener`, `unlink`, `chmod`, `evhttp_bind_socket`, `evhttp_new`, `evhttp_set_allowed_methods`, `evhttp_free`, `evhttp_set_gencb`, `libdeflate_alloc_compressor`).
- crates/libtransmission/src/rpc_server.rs:1619,1708,1721,1723,1930,1933,1939,1942,1946,1957,1960,2031,2037,2048,2051,2058,2060,2063,2068,2080,2083,2119,2150,2156,2160,2165,2178,2189,1348,1331,2259 — removable-with-refactor (make `login_attempts_` and `start_retry_counter` `Cell`s so `handle_request` and `start_server` need only `&tr_rpc_server`, and move the session-thread callbacks onto owned state reached through an id instead of raw `*mut tr_rpc_server`) — reason: most of these are `(*server).field` reads and writes through a raw pointer that the code only needs as a shared reference.
- crates/libtransmission/src/rpc_server.rs:1708,1721 — removable-with-refactor (`login_attempts_` as `Cell`) — the write through `server_mut` while the shared `server` is in scope is benign only because the shared ref is not reused before rebinding at 1723.
- crates/libtransmission/src/rpc_server.rs:2254,2292,2499 — removable-with-refactor (give `run_in_session_thread` a typed `FnOnce + Send` closure instead of fn-pointer plus raw tuple args) — reason: the raw `this` pointer escapes onto the session thread.
- crates/libtransmission/src/rpc_server.rs:1331,1542,1783,2037,2139 — removable-with-refactor (pass `&tr_session` through the call instead of dereferencing the stored `session` raw pointer each time) — reason: `(*server.session)` is re-derived at every use.
- crates/libtransmission/src/rpc_server.rs:2428,2430 — removable-with-refactor (construct the `Box` first and queue `start_server` from the caller after `new` returns, removing `into_raw`/`from_raw` and the `(*this_ptr)` deref) — reason: `load()` publishes `self` to the session thread during construction.
- crates/libtransmission/src/rpc_server.rs:1933 — removable-with-refactor (timer closure captures an owned id, not a raw server pointer) — same refactor as the `(*server)` group above.

## RUSTIFY
- crates/libtransmission/src/rpc_server.rs:1288,1295,1624,1630 — the `get_peer` out-parameter pattern is written out twice; a helper returning `(host, port)` removes the C-style out-params.
- crates/libtransmission/src/rpc_server.rs:1310,1385,1655,1669,1684,1713,1746,1774,1812,1833 — `send_simple_response` takes a nullable `*const c_char` body as a sentinel for "no body"; `Option<&CStr>` expresses that directly.
- crates/libtransmission/src/rpc_server.rs:1389,1390,1391,1392,1393,1394 — HTTP status codes are untyped `i32` module constants (integer-as-enum); an enum or `http::StatusCode` would replace them.
- crates/libtransmission/src/rpc_server.rs:1426,1433,1525,1742,1785,1806,1811,2318 — C strings are built by hand with `Vec::push(0)` and `as_ptr()`; `CString` would carry the NUL invariant.
- crates/libtransmission/src/rpc_server.rs:1870,1872,1873,1874,1875 — manual byte-copy loop into `sun_path` with a hand-computed truncation length; `copy_from_slice` on a clamped slice is simpler.
- crates/libtransmission/src/rpc_server.rs:1441,1457,1852 — C++ camelCase free-function names (`isIPAddressWithOptionalPort`, `isHostnameAllowed`, `bindUnixSocket`) are kept; snake_case is idiomatic Rust.

## DRY / YAGNI / KISS
- crates/libtransmission/src/rpc_server.rs:1653,1667,1699,1772,1831 — the same `tr_logAddWarn!(shim::fmt_runtime(..."Rejected request from {host}"...))` block is written four times with the same `remote_host` argument; a `log_rejected(remote_host, reason)` helper removes the copies.
- crates/libtransmission/src/rpc_server.rs:1287,1296,1623,1634 — the peer-host lookup (`evhttp_connection_get_peer` with its out-params) is duplicated between `handle_web_client` and `handle_request`; one helper serves both.
- crates/libtransmission/src/rpc_server.rs:1432,1433,1524,1525 — each request allocates a NUL-terminated copy of every whitelist entry; storing the NUL-terminated form once in `parse_whitelist` (line 2217) avoids per-request allocation.
- crates/libtransmission/src/rpc_server.rs:1425,1424 — `native.clone()` copies a buffer that is only used here and could be moved.
- crates/libtransmission/src/rpc_server.rs:1594,1596,1774,1812 — `HttpErrorUnauthorized` and `HttpErrorForbidden` are local constants that duplicate the module status table at 1389-1394, and the literals 421 and 409 bypass that table.
- crates/libtransmission/src/rpc_server.rs:1968,2019,2063 — `tr_evhttp_bind_socket` is now a one-line wrapper around `evhttp_bind_socket` after the Windows branch was dropped; call libevent directly at 2063.
- crates/libtransmission/src/rpc_server.rs:1964,1965 — `use` declarations sit mid-file; move them to the top of the module.
- crates/libtransmission/src/rpc_server.rs:2457,2460,2463 — `load()` clones three settings strings only to satisfy the borrow checker before calling the setters; pass the values through or restructure the setters.
- crates/libtransmission/src/rpc_server.rs:2318,2333,2349 — `whitelist_c_`, `username_c_` and `salted_password_c_` duplicate the strings already held in `settings_`; confirm their readers outside this range, as they may be removable.
- crates/libtransmission/src/rpc_server.rs:2058,2068,2165,2178,2375,2468,2482,2493 — `bind_address_` is `Option<Box<...>>` but is always `Some` after construction, so each access is `.as_ref().unwrap()`; a plain `Box` removes eight unwraps.
- crates/libtransmission/src/rpc_server.rs:2233,2274,2301,2314,2329,2343,2359,2372,2382,2406,2437 — each `tr_rpc_server` method sits in its own `impl tr_rpc_server {}` block from the C++ mapping; one impl block suffices.
- crates/libtransmission/src/rpc_server.rs:2104,2105,2107 — `if ServerStartRetryCount == 1` branches on a compile-time constant to pick the plural; the text can be selected once with no branch.
- crates/libtransmission/src/rpc_server.rs:2236,1930,2189 — about 40 `unsafe { (*server).field }` sites repeat the same deref with a SAFETY comment each; one accessor on the server type would consolidate them.

## COMPLEXITY
- crates/libtransmission/src/rpc_server.rs:1591 `handle_request` — about 16 branches (two null checks, brute-force `&&`, IP check, OPTIONS, auth plus inner anti-brute-force `if`, five-way location chain), nesting depth 3.
- crates/libtransmission/src/rpc_server.rs:2025 `start_server` — about 7 branches (httpd check, unix/TCP ternary, `!success`, retry-counter check, else), nesting depth 3.
- crates/libtransmission/src/rpc_server.rs:2438 `load` — about 10 branches (url suffix, bind-parse failure, unix, is_enabled, whitelist, password/else-if, web_client_dir), nesting depth 3.
- crates/libtransmission/src/rpc_server.rs:1457 `isHostnameAllowed` — about 7 branches (password, whitelist off, null host, IP, localhost x2, any-match).
- crates/libtransmission/src/rpc_server.rs:1852 `bindUnixSocket` — about 4 branches (lev null, chmod failure) plus one copy loop.
- crates/libtransmission/src/rpc_server.rs:2136 `stop_server` — about 4 branches.

## REWRITE?
no — this is a faithful line-by-line port of libevent callbacks; the gains are local (non-Option `bind_address_`, `Cell` login counter, shared peer-host helper, typed status codes, and typed session-thread closures), not a rewrite.
