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
| five "Rejected request" log copies | done: `log_rejected!` as `macro_rules!` (fix round 1, F2: `file!()`/`line!()` of the log record stay at each call site, as before); message ids stay literals at the call sites |
| `bind_address_: Option<Box<_>>` | nothing to do: already a plain field at this base |
| item 9 C-string reads (`Option<&CStr>`, `CString`, `EvBuffer` RAII), `peer_host` helper, `*_c_` caches, `tr_evhttp_bind_socket` wrapper | skipped: every site sits on an `evhttp_*`/`evbuffer_*` call; home RW-31d (libevent/C-string items) |
| `from_string -> bool` to `Option<tr_rpc_address>` | skipped: mutating method under its `//|` class lines (D-7102); home: declared rewrite of rpc_server.rs, none scheduled (RW-31d replaces the evhttp half only) |
| mid-file `use` lines to the top | skipped: they sit under `//| #include` lines (D-7102); home: declared rewrite of rpc_server.rs / api_compat.rs, none scheduled |
| `is_inet_addr`, `set_url` dead code | skipped: public-API ruling pending; home DC-03 (PD-3). `rs06_address_type_round_trip` calls `is_inet_addr`, so DC-03 must list that test |
| `&'static CStr` return of `tr_webGetResponseStr` (web_utils.rs) | not in these files; home RW-31d (libevent/C-string items; the `response_text` helper below is the only reader) |
| api_compat `convert_jsonrpc` branch ladder | skipped (D-7102, `//|` if-blocks); home: declared rewrite of api_compat.rs, none scheduled (no rewrite unit exists) |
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

## Fix round 1 (review RS-06b-review1.md, fixer 85-5)
- F1: `fn response_text(code: i32) -> &'static CStr` in rpc_server.rs holds the single `unsafe { CStr::from_ptr(tr_webGetResponseStr(..)) }`; `send_simple_response` and the two `rs06_tests` call it. The two test-only unsafe of 655e13bd are gone.
- F2: `log_rejected` is `macro_rules! log_rejected` (same body, defined before `send_simple_response`, the first use is above the old fn position); the five call sites read `log_rejected!(__!(..), &remote_host)`.
- F3: `rs06_all_sort_and_filter_rows` (all 10 sort and 8 filter rows, both spellings in, both keys, both styles, against a literal table) and `rs06_unmanaged_string_values_convert` (maps built with `tr_variant::unmanaged_string`, so the `&'static [u8]` dispatch arm runs; sort_mode, filter_mode and encryption, both styles). Existing `FIXED` and its digest unchanged. Both pass on the base files (25902279 api_compat.rs and rpc_server.rs checked out temporarily, not committed): `ci-logs/gr-B83-S5-base.log` 6 passed (4 old + 2 new); after, `ci-logs/gr-B83-S5-after.log` 70 passed, 2 ignored (68 before this round + 2 new).
- F4: homes named above; skipped items of the cell in `RS-skipped.md` (D-691).
- Changed lines of existing tests: none (tests/rs06_server_api_compat.rs only gets appended lines; `rs06_tests` in rpc_server.rs: the two `unsafe { CStr::from_ptr(..) }` lines now call `response_text(code as i32)`, reason F1; assertions equal).
- Checks: clippy `--workspace --all-targets -D warnings` rc 0 (`gr-B83-S5-clippy.log`), fmt check rc 0, devcheck 0 findings, line-check OK, `git diff 25902279 | grep '^[-+] *//[|@]'` empty, ASan `rpc_server` and `tests::rs06_server_api_compat` rc 0 clean (`gr-B83-S5-asan.log`).
- F5 for paperwork (not mine): DEV rpc_server.250 (DEVIATIONS.md:1259) is stale. It says the HTTP_OK/HTTP_NOCONTENT/HTTP_MOVEPERM/HTTP_NOTFOUND/HTTP_BADMETHOD macros "become module-level i32 constants (200, 204, 301, 404, 405)". It should say: the libevent HTTP_* macros are not generated by tr-libevent-sys, so the status codes are a `#[repr(i32)]`-style `HttpStatus` enum (Ok 200, NoContent 204, MovePerm 301, Unauthorized 401, Forbidden 403, NotFound 404, BadMethod 405, Conflict 409, MisdirectedRequest 421, ServiceUnavailable 503) with `code()`; `HTTP_OK` and `HTTP_NOCONTENT` stay as `i32` consts derived from the enum for the `req.reply(..)` libevent call sites. (The name-fix remark on EVHTTP_REQ_* and evbuffer_iovec stays.) The five rpc_server.151 rows (log_rejected) should say the helper is now a macro.

## Unsafe (D-685)
Method of `scripts/count-unsafe.sh`. api_compat 0 / 0. rpc_server 51 / 51 after fix round 1 (F1: the 655e13bd count of 53 is superseded; the one production `CStr::from_ptr(tr_webGetResponseStr(..))` moved from `send_simple_response` into `response_text`, a move under D-685, not a removal; tests add 0). Removed 0, moved 1. Total 1753 -> 1753 (tests 510, production 1243 unchanged, `scripts/count-unsafe.sh`).
