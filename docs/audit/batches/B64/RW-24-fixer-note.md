# RW-24 fixer note (B64, worker 64-RW24)

Status: the curl move and the PORT-01 remote.rs rows are done as one green commit. The rest of the RW-24 design (typed `Opt` enum, option table, `send_request -> Result`, `Mode` consts, bounded `flush` loop beyond the existing 409 retry) is NOT done: left for a second session (remote.rs is 7100 lines, the getopt/table work is a separate large change).

## Crate choice (user ruling 3)
`curl` 0.4.51 + `curl-sys` (default features off, system libcurl): already vendored and used by web.rs since RW-09; no new crate dir (`cargo vendor --locked` output equals `vendor/`).

## What changed
- remote.rs: `Easy2<Collector>` replaces raw `CURL*`; `write_func`/`parse_response_header` are safe fns called from `Collector::{write,header}`; `HeaderState` carries session id and network style and is copied back into `RemoteConfig` right after `perform` (before the 409 retry reads it). `flush_attempt` uses `&mut RemoteConfig` directly (the raw `cfg` pointer is gone). Handle is dropped (header list freed by the crate).
- PORT-01 remote.rs rows done: POST, NETRC, HTTPAUTH, VERBOSE, SSL_VERIFYHOST/PEER, TIMEOUT now go through typed curl-crate setters; `get_timeout_secs` returns `u64` (was i64), no i64 reaches a `long` argument.
- libtransmission: `utils.rs` global init/cleanup uses `curl_sys::{curl_global_init, curl_global_cleanup, CURLE_OK, CURL_GLOBAL_*}`; `announcer_http.rs` use line dropped (nothing used it); `//|` lines untouched.
- crates/tr-curl-sys removed (dir, README section, dep lines; workspace member is the `crates/*` glob); Cargo.lock regenerated (-1 package). deny.toml and docs/audit/crates.md had no mention.
- Link test re-homed as `global_init_easy_init_and_version` in `crates/utils/tests/rw24_curl_link.rs` (same assertions, `curl_sys` bindings).
- Golden tests `crates/utils/tests/rw24_remote_golden.rs` + `rw24_golden/*.txt`: 7 cases (`-l`, `-j -l`, `-si`, `-st`, `-t 1,2 -i`, `-if -ip -it`, session-set with `-n`), stdout, stderr, exit code and raw request bytes (both the 409 and the retry) against an in-process stub. Passed on unchanged code (ci-logs/gr-B64-RW24-before.log) and after (gr-B64-RW24-after.log), byte-identical.

## Unsafe (scripts/count-unsafe.sh)
- remote.rs 64 -> 22: 43 sites really removed, 0 only moved, 1 new (CURLOPT_NETRC_FILE: the curl crate has no setter; `curl_sys::curl_easy_setopt` on `Easy2::raw()`, SAFETY comment above).
- utils.rs 5 -> 5, announcer_http.rs 9 -> 9 (moved to `curl_sys`, not removed). TOTAL 2116 -> 2074.

## Behaviour changes needing DEV rows
1. Timeout is sent as CURLOPT_TIMEOUT_MS (crate converts the Duration); same effect, 60 s / 300 s.
2. `-n user:pass` is set with CURLOPT_USERNAME/PASSWORD split at the first ':' instead of CURLOPT_USERPWD (same semantics); non-UTF-8 auth/URL/user-agent bytes become U+FFFD (lossy); unix socket path and netrc path keep their bytes.
3. CURLAUTH_ANY via `Auth::auto(true)` (same bits). POSTFIELDS now copied with an explicit size (no NUL scan; payload is NUL-free JSON).
4. `-V/--debug` trace: the crate's default debug callback would differ from libcurl's; `Collector::debug` reproduces libcurl's default (text `* `, header in `< `, header out `> `, no body data). Not covered by a golden test.
5. Existing DEV tags remote.350, .351, .357, .361, .362, .651 kept in place with updated comment text (line numbers in DEVIATIONS.md shift); `[deviation: remote.651]` now also sits above `write_func` and `parse_response_header`. No tag removed.

## Reported, outside my file list
- `tools/u10d/Cargo.lock` still lists tr-curl-sys (tools/u10d is not a workspace member; not touched).
- `cargo deny check`: advisories, bans, sources ok; licenses FAILED on all workspace crates "unlicensed" (pre-existing dev-image config, same for every tr-* crate; not caused by this change).
- docs/audit/PLAN-units-rewrites.md RW-24 status and PORT-01 status line need the paperwork update (remote.rs rows done).

## Left (second commit, not done)
typed `Opt` enum + option table for the getopt arms, `send_request -> Result`, `Mode` consts, `print_field/yes_no/fmt_limit` helpers.
