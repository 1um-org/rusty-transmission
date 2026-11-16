# crates/libtransmission/src/rpc_server.rs lines 1-1276
lines: 1276 | unsafe: 29

## BUG?
- crates/libtransmission/src/rpc_server.rs:575 — `limit as usize` turns a negative `i32` into a huge count, matching the implicit int-to-size_t conversion in the upstream setter, with no clamp.
- crates/libtransmission/src/rpc_server.rs:663-664 — `Drop` always calls `libdeflate_free_compressor(self.0)` even for a null pointer, whereas upstream's `std::unique_ptr` never runs its deleter on null (original line 580).
- crates/libtransmission/src/rpc_server.rs:1122,1146 — the `evbuffer_reserve_space` return value is ignored; on failure `iov.iov_base` stays null and the `else` branch at 1146 copies `content` into it.
- crates/libtransmission/src/rpc_server.rs:1122 — `content.len().max(max_compressed_len) as isize` wraps for lengths above `isize::MAX`, where upstream passes `size_t` through unchanged.
- crates/libtransmission/src/rpc_server.rs:1261 — `[server.url().len() + Web.len()..]` panics when the request URI is shorter than the prefix; upstream `substr` (line 1259) throws the same way, but here the panic can unwind into an FFI callback.

## UNSAFE
- crates/libtransmission/src/rpc_server.rs:663-664 — FFI-required — Drop guard calling `libdeflate_free_compressor`.
- crates/libtransmission/src/rpc_server.rs:1003,1006,1139,1171,1187,1217 — FFI-required — `evhttp_add_header` calls; the key/value are NUL-terminated literals or a `shim::c_str` temporary alive for the call.
- crates/libtransmission/src/rpc_server.rs:1017,1090 — FFI-required — `evbuffer_new`, freed later in the same function.
- crates/libtransmission/src/rpc_server.rs:1038,1226 — FFI-required — `evbuffer_free` of the buffer allocated in the same function.
- crates/libtransmission/src/rpc_server.rs:1021,1028,1108,1122,1154 — FFI-required — `evbuffer_add_printf`, `evbuffer_add`, `evbuffer_reserve_space`, `evbuffer_commit_space` on a live buffer with length checks stated in SAFETY comments.
- crates/libtransmission/src/rpc_server.rs:1034,1223 — FFI-required — `evhttp_send_reply` on the live request.
- crates/libtransmission/src/rpc_server.rs:1093,1096,1100,1180,1184 — FFI-required — `evhttp_request_get_*` / `evhttp_find_header` getters on the live request header tables.
- crates/libtransmission/src/rpc_server.rs:1115,1131 — FFI-required — `libdeflate_deflate_compress_bound` and `libdeflate_gzip_compress` with the server's compressor.
- crates/libtransmission/src/rpc_server.rs:1105,1261 — FFI-required — `shim::cstr_to_sv` on a raw C string from libevent (header value or request URI).
- crates/libtransmission/src/rpc_server.rs:1146 — FFI-required — `shim::copy` into the raw `iov_base` (see BUG? 1122,1146).
- crates/libtransmission/src/rpc_server.rs:1119 — removable-trivially — `mem::zeroed()` for `iovec`; the struct literal `iovec { iov_base: null_mut(), iov_len: 0 }` is safe and equivalent.

## RUSTIFY
- crates/libtransmission/src/rpc_server.rs:573 — `set_anti_brute_force_limit(limit: i32)` takes a signed int for a count; take `usize` (and see BUG? 575).
- crates/libtransmission/src/rpc_server.rs:803-812 — `tr_rpc_address_type(pub u8)` with `TR_RPC_INET_ADDR`/`TR_RPC_UNIX_ADDR` consts is an integer-as-enum; make it a real `enum`.
- crates/libtransmission/src/rpc_server.rs:830,918 — `from_string` returns `bool` as an error code while the reason is logged inline at 842-847; return `Result` or `Option`.
- crates/libtransmission/src/rpc_server.rs:949,960 — `to_string(port: tr_port)` uses `port.empty()` as a "no port" sentinel; take `Option<tr_port>`.
- crates/libtransmission/src/rpc_server.rs:1012,1025,1189 — `send_simple_response(text: *const c_char)` with a null sentinel (passed as `std::ptr::null()` at 1189); take `Option<&CStr>`.
- crates/libtransmission/src/rpc_server.rs:1046,1057-1065,1081 — `mimetype_guess` returns `*const c_char` from a raw-pointer table; return `&'static CStr`, since `c"..."` literals already are one.
- crates/libtransmission/src/rpc_server.rs:1166 — `add_time_header(key: *const c_char)` takes a raw key; take `&CStr`.
- crates/libtransmission/src/rpc_server.rs:1200 — `tr_file_read(filename, &mut content, Some(&mut error))` is an out-param pair; return `Result<Vec<u8>, tr_error>`.
- crates/libtransmission/src/rpc_server.rs:1265 — `sv_find_first_of` returns an npos-style sentinel that is then clamped with `.min(len)`; use `position`/`split`.
- crates/libtransmission/src/rpc_server.rs:1038,1226 — manual `evbuffer_free` after each `evbuffer_new`; an RAII owner with `Drop` removes the paired manual free.
- crates/libtransmission/src/rpc_server.rs:1119 — `mem::zeroed()` for `iovec` where a struct literal works (see UNSAFE).
- crates/libtransmission/src/rpc_server.rs:921-925 — `is_some()` followed by `unwrap()`; use `if let Some(address)`.
- crates/libtransmission/src/rpc_server.rs:381,635 — `#[repr(C)]` on `Settings` and `tr_rpc_server` holding `Vec` and `Box<dyn Timer>`; no FFI-by-layout use is visible in range.
- crates/libtransmission/src/rpc_server.rs:643 — `session: *mut tr_session` raw back-pointer with no lifetime model; leave as is unless the owner is made explicit.

## DRY / YAGNI / KISS
- crates/libtransmission/src/rpc_server.rs:72-87,96-111 — `Settings::new()` and `new__2()` duplicate the same struct literal; `new__2` can call `new()` and then `load`.
- crates/libtransmission/src/rpc_server.rs:193-224,226-379 — the `Fields` tuple plus 14 near-identical `Field__MemberPtr` impls (about 150 lines); a macro would generate them.
- crates/libtransmission/src/rpc_server.rs:1003,1006,1139,1187,1217 — five raw `evhttp_add_header` unsafe calls with the same shape; one `add_header(headers, &CStr, &CStr)` helper removes the repetition.
- crates/libtransmission/src/rpc_server.rs:424-476,497-607,820-858,890-968 — one-method `impl` blocks per accessor closed by `} }`; merge into one impl per type.
- crates/libtransmission/src/rpc_server.rs:425-607 — 14 getters on `tr_rpc_server` forward directly to `settings_`; callers could use `settings()` (callers not checked).
- crates/libtransmission/src/rpc_server.rs:638-640,648-649 — `*_c_` NUL-terminated caches and `whitelist_`/`host_whitelist_` duplicate the `settings_` strings (391, 395, 382-397); the cache refresh is manual, and the duplication is not verified beyond this range.
- crates/libtransmission/src/rpc_server.rs:871-878 — `tr_unix_addr::new()` duplicates `Default::default()`.
- crates/libtransmission/src/rpc_server.rs:72,892 — `let mut this = ...; this` pattern; return the value directly.

## COMPLEXITY
- crates/libtransmission/src/rpc_server.rs:1087 make_response — ~4 branches, nesting depth 3 (1102, 1105, 1134, 1141).
- crates/libtransmission/src/rpc_server.rs:918 tr_rpc_address::from_string — 3 branches (921, 931, 941).

## REWRITE?
no — mechanical port with repeated boilerplate and avoidable unsafe glue; refactor the items above rather than rewrite, and fix the 1122/1146 null-copy hole first.
