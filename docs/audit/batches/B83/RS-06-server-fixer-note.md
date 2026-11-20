# B83 RS-06b: rpc_server and api_compat rustification (fixer 85-2, branch B83-S, base 25902279)

Files: `crates/libtransmission/src/rpc_server.rs`, `api_compat.rs`, new `tests/rs06_server_api_compat.rs`, `tests/mod.rs` (one line).
No `//|` or `//@` line changed, moved or inserted (`git diff 25902279 | grep '^[-+] *//[|@]'` empty; `line-check` OK on both files). No libevent call site touched. No deviation tag removed.

## RS-06 items for these two files
| Item | Status |
|---|---|
| `tr_rpc_address_type(u8)` to `#[repr(u8)] enum` (variants keep the C names, re-exported) | done |
| `HttpStatus` enum (200 204 301 401 403 404 405 409 421 503; the literals 409, 421, 503 and the `HttpError*` consts); `send_simple_response` takes it | done. `HTTP_OK`/`HTTP_NOCONTENT` stay as `i32` consts derived from the enum because the `req.reply(..)` lines are libevent call sites (RW-31d) |
| `api_compat::Style(u8)` to `#[repr(u8)] enum` with `#[default] Tr4` | done |
| api_compat `match` visitor (`convert_keys__lambda`, `operator_call__2..__9`) | done as a `get_if` chain over four nested fns (variant.rs is not ours; a real `match` needs `Val` access) |
| lookup helper for the four `convert_key` loops (and the two `convert_string` loops) | done: `find_api_key`, `find_string_pair` |
| encryption fix-up once | done: `convert_encryption_in` replaces four iter/find blocks |
| `State::new` + `Default` to `#[derive(Default)]`; dead ternary arm to `TR_KEY_total_size` (UB-api_compat-001 tag kept) | done |
| `convert_files_wanted_response` pyramid to guard clauses (`let ... else`, `skip(1)`, `matches` on variant by `get_if__2().is_some()`) | done |
| `convert_jsonrpc` / `convert_key` complexity | partly: convert_key loops collapsed; the `convert_jsonrpc` branch ladder follows C++ `if` blocks under `//|` lines and is skipped (D-7102) |
| `Settings::new` / `new__2` duplicate literal | done (`new__2` calls `new`) |
| `tr_unix_addr::new` vs `Default` | done (derive); `repr(C)` dropped on it and on `State` |
| 14 hand-written `Field__MemberPtr` impls | done: one `settings_member_ptr!` macro, 14 rows |
| five "Rejected request" log copies | done: `log_rejected(message, host)`; message ids stay literals at the call sites |
| `bind_address_: Option<Box<_>>` | nothing to do: already a plain field at this base |
| item 9 C-string reads (`Option<&CStr>`, `CString`, `EvBuffer` RAII), `peer_host` helper, `*_c_` caches, `tr_evhttp_bind_socket` wrapper | skipped: every site sits on an `evhttp_*`/`evbuffer_*` call; home RW-31d |
| `from_string -> bool` to `Option<tr_rpc_address>` | skipped: mutating method under its `//|` class lines (D-7102) |
| mid-file `use` lines to the top | skipped: they sit under `//| #include` lines (D-7102) |
| `is_inet_addr`, `set_url` dead code | skipped: public-API ruling pending (home: final dead-code unit) |
| `Option` callback param of `tr_rpc_request_exec*` (B15) | not in these files (rpcimpl.rs, other fixer) |

## Tests (no existing test line changed, none removed)
- Existing set (`tests::api_compat_test tests::rpc_test tests::phase6_regress tests::rw22_regress rpc_server:: api_compat::`): 61 passed, 2 ignored before; the same 61 after.
- New, written first and run on the unchanged code (`ci-logs/gr-B83-S-before.log`: 67 passed, 2 ignored): `tests::rs06_server_api_compat` (4: every predefined quark through 7 message shapes in both styles, digests recorded from the old code; 55 fixed messages incl. encryption in every container, sort/filter strings, crazy keys, files `wanted` table/object; literal spot checks; Style order/default) and `rpc_server::rs06_tests` (2: HttpStatus codes + `tr_webGetResponseStr` phrases + `simple_response_body`; address type round trip).
- After (`ci-logs/gr-B83-S-after.log`): 68 passed, 2 ignored (one more test, `rs06_http_status_unauthorized_and_forbidden`, written with the 401/403/503 enum members). The digests are unchanged.
- The only line of a golden that differs between the before and after runs is the body of `rs06_tests::status_codes` (old: the `HTTP_*` consts and literals; new: `HttpStatus` members mapped by `code()`); it is my own new test.
- Fixed-message outputs of the old code: `ci-logs/gr-B83-S-fixed-messages-dump.txt`.
- clippy `--workspace --all-targets -D warnings` rc 0, fmt check rc 0, devcheck 0 findings, line-check OK (`ci-logs/*-B83-S.log`).
- ASan (container, `ci-logs/asan-B83-S-groups.log`): rpc_server and tests::rs06_server_api_compat clean; tests::api_compat_test, rpc_test, phase6_regress, rw22_regress rc 1 with the harness-class leak only, as on the base (`ci-logs/asan-p4.log` base rows show the same `+LEAK`).
- Not run (COORD gates): GRPC byte-equal, GS, full ASan.

## Unsafe (D-685)
Method of `scripts/count-unsafe.sh`. api_compat 0 / 0. rpc_server 51 / 53: +2 are test-only (`CStr::from_ptr(tr_webGetResponseStr(..))` in the two new HttpStatus tests, each with `// SAFETY:`). Production unchanged. Removed 0, moved 0. Total 1753 -> 1755 (tests 510 -> 512, production 1243 unchanged).
