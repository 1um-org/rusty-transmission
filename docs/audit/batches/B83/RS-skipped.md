# B83 RS skipped items (D-691): item, module, reason (home)

Cell B83, unit RS-06 (rpcimpl.rs, rpc_server.rs, api_compat.rs). Other B83 RS units append their own rows.

| Item | Module | Reason | Home |
|---|---|---|---|
| C-string reads (`Option<&CStr>`, `CString`, `EvBuffer` RAII), `peer_host` helper, `*_c_` caches, `tr_evhttp_bind_socket` wrapper | rpc_server.rs | every site sits on an `evhttp_*`/`evbuffer_*` call | RW-31d |
| `&'static CStr` return of `tr_webGetResponseStr` | web_utils.rs (used from rpc_server.rs) | libevent/C-string item | RW-31d |
| `from_string -> Option<tr_rpc_address>` | rpc_server.rs | mutating method under its `//|` class lines (D-7102) | declared rewrite of rpc_server.rs, none scheduled |
| mid-file `use` lines to the top | rpc_server.rs, api_compat.rs | under `//| #include` lines (D-7102) | declared rewrite of the module, none scheduled |
| `is_inet_addr`, `set_url` dead code | rpc_server.rs | public-API ruling pending; test `rs06_address_type_round_trip` calls `is_inet_addr` | DC-03 (PD-3) |
| `convert_jsonrpc` branch ladder | api_compat.rs | follows C++ `if` blocks under `//|` lines (D-7102) | declared rewrite of api_compat.rs, none scheduled |
| `Error::Code(i16)` to `#[repr(i16)] enum` | rpcimpl.rs (uses in api_compat.rs, rpc_server.rs) | touches files held by the other fixer in B83 | DC-03 |
| `is_none()` + `unwrap()` on `map`, `params`, `callback` in `tr_rpc_request_exec_impl` | rpcimpl.rs | values re-used after the checks across a long function with `// [deviation]` tags; risk over benefit | DC-03 |
| `assert_error(map, code, msg)` helper; the two `switch (request_id.index())` matches | tests/rpc_test.rs | asserts and matches sit one per `//|` C line (1:1 port, D-695) | DC-03 |
| `RPC_NON_EXISTENT_PATH` const use | tests/rpc_test.rs | const is `&[u8]`, cannot be concatenated at compile time; JSON is an `sv!` literal mirroring the C raw string | DC-03 |
| blocklist file round-trip | rpcimpl.rs | `tr_blocklistSetContent` still takes a filename | DC-03 |
