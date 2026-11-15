# RF5g-1 applied (D-124, all items)

Files: crates/libtransmission/src/rpc_server.rs, crates/libtransmission/src/rpcimpl.rs (libdeflate include), DEVIATIONS.md. No `//|`/`//@` line changed, added, dropped or reordered (git diff of those lines: 0; line-check OK rpc_server.rs 1257, rpcimpl.rs 3041). No signature changed, no caller touched. No new DEV id (no ids in 300-349 needed).

## R5g-1
1. rs:715/717 libevent includes: applied, tag `[no-equivalent: already imported]` (rs ~714-716).
2. POSIX headers: applied. `use libc;` after `<sys/socket.h>` (rs 702), `already imported` on sys/stat, sys/un, unistd.
3. Anonymous namespace: applied, tag `[no-equivalent: anonymous namespace; items are private]` at both namespaces (4 lines).
4. R4.18 wrapping ops: applied at the 3 reported sites (`wrapping_sub/_add` in the const TrUnixAddrStrLen, `TrUnixAddrStrLen.wrapping_sub(1)`, `url().len().wrapping_add(Web.len())`) plus the same pattern found in bindUnixSocket (`sun_path.len().wrapping_sub(1)`).
5. unsafe in `tr_logAddWarn!` argument: applied, hoisted to `let remote_host_sv` with its own SAFETY line (handle_web_client).
6. `use` placement (D-044): applied; the use block moved after the first `#include` of the cc section; duplicate `use tr_libevent_sys::*;` removed.
7. `"..."sv` to `sv!("...")`: applied (TrUnixSocketPrefix, Web, `"?#"`, DefaultPage, the 7 Types entries).
COORD libdeflate: applied kept-library form `use tr_libdeflate_sys::*;` after the include in rpc_server.rs and rpcimpl.rs:158-160 (precedent: `use tr_curl_sys::*;` after `<curl/curl.h>` in web.rs/utils.rs; blocklist.rs has no libdeflate include, so the precedent is the kept-library form generally). The `tr_libdeflate_sys::` path qualifiers were dropped so the glob is used (no unused-import warning).

## R5g-2
1. handle_rpc: applied, passes `server_mut` (D-070 provenance).
2. SAFETY notes: applied. All 72 generic notes rewritten with the real reason of each site (0 left; count-unsafe offenders: none).
3. `_WIN32` in bindUnixSocket: applied. The branch is not translated: `//|` lines kept under `[no-equivalent-block: out-of-scope platform]`, `#else`/`#endif` tagged `[no-equivalent: preprocessor directive]`, cfg blocks removed. tr_evhttp_bind_socket was already in this form. DEV .154 covers other branches (libevent version, REQUIRE_SESSION_ID), so it is kept (text and locators corrected) and a CORRECTION row .154 is added (no withdrawal).
4. fmt sites: applied. Six untagged sites tagged `[deviation: rpc_server.151]` (start_server, stop_server, host whitelist, load x2, serving-from) and row .151 locators regenerated. `_()` sites (Whitelist enabled, Password required): `__!(..)` is the translated `_` macro (utils.rs:53), same as announcer.rs:2343; no tag, no DEV.
5. Accepted as is.
6. DEV .156 text corrected (103 on macOS, 107 on Linux).
7. HTTP constants at 3 call sites: applied.
C1. `impl Drop for tr_rpc_server`: R4.7 text applied: "if a class has any member whose destruction order matters ... declare the struct fields in reverse of the C++ order only when upstream's destructor, or a member destructor, reads another member. Tag it `// [gap: drop order]` on the struct and ask the orchestrator. Otherwise use declaration order." Upstream's destructor runs `stop_server(this)`, which reads httpd, start_retry_timer, bind_address_, session, so: struct fields reversed (BF5g `*_c_` buffers first), `// [gap: drop order]` tag on the struct, constructor literal reordered to match (R4.8 declaration order). Destructor body first (impl Drop unchanged). ORCHESTRATOR: confirm this reading ("destructor reads members" counts).
C2. D-096 trailer used.

## Evidence
build --all-targets OK; clippy `-D warnings` OK; fmt clean; cargo test 618 passed/0 failed/9 ignored; CI PASSED (ci-logs/ci-run-p2w5-RF5g-1.log); count-unsafe MISSING 0 (unsafe 3627, SAFETY 3620; offenders none); count-stubs 0; devcheck rpc_server rpcimpl session: checked 119, bad 1 (the withdrawn session_id.005 only). Builds under the D-064 lock, foreground, released.
