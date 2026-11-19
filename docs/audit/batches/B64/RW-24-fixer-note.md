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

# Part 2 (second session): option table, send_request, bounded flush

Decision: remote.rs is declared rewritten. Marker is now `//@ rewritten-from: utils/remote.cc` (PLAN.md §4; it is the only marker in the file, so "every section" is one line) and all 3650 `//|` mapping lines are removed (file 7154 -> 3129 lines). `[deviation: x.N]`, `[no-equivalent: ...]` and `[upstream-bug: ...]` tags are kept. Tags removed: `remote.403` (the raw-pointer closure that picked the args map is gone). `remote.409`-`.415` (bad-integer/number messages) now sit on their table rows.

## What changed (crates/utils/src/remote.rs)
- One static table `SET_OPTS: &[SetOpt]` (opt code, mode mask, optional side, key, `ValueKind`, optional companion key) replaces the five `step_mode` match blocks (session-set, torrent-set, torrent-set|add, session|torrent, all three; about 1100 lines). `-d -D -u -U -pr` have one row per side (torrent when `-t` given, else session). On/off pairs are separate rows. `get_opt_mode` asks the table for these options. `apply_set_opt` picks the map (add / torrent / session) from the mode exactly as before, then writes via `write_value`; error messages and `status |= EXIT_FAILURE` are unchanged, a companion key (`-enabled`, `-limited`, `-mode`) is written only when the first value parsed.
- `send_request(rpcurl, config, method, params, id) -> c_int` replaces 12 hand-built `{jsonrpc, method, params, id}` maps (remove, start/stop, torrent actions, session-get/close/stats, port-test, blocklist, move/find, rename, groups). It returns the exit status (the code's error type is the c_int status, not Result).
- `flush`: the 409 recursion is a bounded `for attempt in 0..2` loop over `flush_once` (which returns `(status, session_rejected)`); same output, same "rejected twice" failure. `Option<Easy2>` juggling and `tr_curl_easy_cleanup` removed (handle drops at end of `flush_once`).
- `rpcurl` is `&[u8]` through `process_args`/`flush` instead of `*const c_char` (removes `cstr_to_sv` unsafe); `unsafe` raw-pointer `targs`/`sargs` and the closure at the all-three arm are gone. Two unit tests only changed call shape (`url.as_bytes()` instead of a CString pointer); assertions are the same.
- `yes_no` / `enabled` helpers replace 15 inline `if b { "Yes" } else { "No" }` / Enabled-Disabled expressions.

## Not done (KISS, reason)
- Typed `enum Opt` for getopt: the 106-row `Options` table and the meta/get/action arms still use the integer codes; an enum would touch every arm without removing duplication or unsafe. `Mode` stays plain `MODE_*` consts (own consts, no crate; nothing to add).
- `print_field` / `fmt_limit`: the print_* functions are layout-specific one-offs; only `yes_no`/`enabled` were worth sharing.

## Unsafe in remote.rs (scripts/count-unsafe.sh)
Before 22 (SAFETY 23), after 6 (SAFETY 7): 16 sites really removed, 0 moved. Left: shim::copy_n/OutputIt (3, rpc_parse_list), libc::isdigit (1), shim::format_to_n/slice_from_raw_parts (2, format_date), curl_easy_setopt NETRC_FILE (1, no crate setter) (the first two groups are on the second-session list of shim users, home unit shim removal; the setopt stays per part 1). Workspace TOTAL 2074 -> 2058 (this file only).

## Tests
Golden tests widened from 7 to 32 (`crates/utils/tests/rw24_remote_golden.rs`, goldens `tests/rw24_golden/set_*.txt`, `req_*.txt`): session-set on/off option groups, values (`-alt-speed-*`, time/days, transports, encryption), `-d/-D/-u/-U/-pr` in session and torrent mode, torrent-set on/off/unlimited/bandwidth, tracker add/remove, files/priorities/labels/group, `-a magnet` with set options, both error paths (`-pr x -e y -gsr z -gisl q`; `-t 1 -tr x -sr y -isl z`), and requests for `-r`, `--remove-and-delete`, `-s`, `-S`, `-v`, `--reannounce`, `-pt`, `--blocklist-update`, `--list-groups`, `--exit`, `--move`, `--find`, `--rename`. Blessed on the unchanged code; before log ci-logs/gr-B64-RW24-p2-before.log (32 + 1 pass), after ci-logs/gr-B64-RW24-p2-after.log (32 + 1 pass), goldens byte-identical (stdout, stderr, exit, request bytes). `cargo test -p utils` ok (ci-logs/utils-B64-RW24-p2-test.log), `cargo check --workspace --all-targets` + `clippy -D warnings` ok in the dev container (ci-logs/clippy-B64-RW24-p2.log), fmt ok. `tools/difftest/lib-remote.sh` needs the C++ reference build: left to the gate.

## Behaviour changes needing a DEV row
None: output and request bytes identical on all 32 goldens.

# Fix round (review of part 1, items 1, 2, 4)

## Item 1: goldens (generated on the old code)
The test stub (`start_stub(challenge)`) answers `401` + `WWW-Authenticate: Basic realm="x"` until the request carries `Authorization`, only for the auth cases (other goldens unchanged). New cases: `-n u:p:w` (`auth_colon.txt`), `-n u` (`auth_user_only.txt`), no `-n` against a challenging server (`auth_401.txt`, prints "Unexpected response: "), connection refused (`refused.txt`, "Unable to send request to 'http://127.0.0.1:PORT/transmission/rpc/': Could not connect to server"); `auth_set.txt` re-blessed with the 401 round. All five were generated by the test binary built from 1187d130^ (temporary detached worktree under target/b64-scratch-RW24, removed with `git worktree remove`, its target dir deleted); all 36 goldens pass on the fixed head (ci-logs/gr-B64-RW24-fix-after.log, utils-B64-RW24-fix-test.log). Old code sends `Authorization: Basic dTo=` for `-n u` (user "u", empty password); the new code matches. `-V/--debug` has no golden (accepted).
Also fixed: `req_s.txt` and `req_S.txt` collided on case-insensitive macOS (git held one file, containing the `-S` output, so `-s` failed in the container). Renamed to `req_start.txt` / `req_stop.txt`; `req_start.txt` is derived from the stop file (method name, length 48), not blessed from the new code.

## Item 2: byte-exact options
`set_bytes_opt` (in `flush_utils`, as in web.rs; bytes up to the first NUL, like `c_str()`) sets CURLOPT_URL, USERAGENT, USERPWD (verbatim, no split code) and NETRC_FILE on `easy.raw()`. One unsafe with SAFETY above; the former separate NETRC_FILE unsafe now goes through it. remote.rs unsafe 6 -> 6 (0 removed, 0 moved, 0 new vs part 2). TOTAL 2058 (count-unsafe.sh, no offenders). Session-id header still goes through `List::append(&str)`: non-UTF-8 bytes in a server-supplied session id become U+FFFD (keeping the bytes needs a raw curl_slist plus manual free, more unsafe) -> DEV row.

## Item 4: tools/u10d/Cargo.lock
NOT changed. `cargo update -p libtransmission --offline` in tools/u10d succeeded but rewrote far more than tr-curl-sys (adds curl, curl-sys, base64, ...; removes tr-libpsl-sys, tr-openssl-sys, tr-wildmat-sys: the lock was already stale before this unit). Reverted per instruction; needs its own regenerate.

## Item 3 and behaviour changes needing DEV rows (paperwork)
DEV rows describing code that is gone or changed: remote.350 (curl init: now `Easy2::new` + typed setters, USERAGENT via set_bytes_opt), remote.351 (session-id header: crate `List`, lossy for non-UTF-8), remote.354 (header-list free / cleanup: handle drops, crate frees), remote.357 (header callback no longer writes through `config`: HeaderState copied back), remote.361 (CURLOPT_HTTPAUTH CURLAUTH_ANY: `Auth::auto(true)`; withdraw as reviewed), remote.362 (POSTFIELDS: `post_fields_copy`), remote.651 (write/header callbacks now `Collector` methods), remote.403 (tag removed with the raw-pointer closure, part 2).
New DEV rows: (a) TIMEOUT sent as TIMEOUT_MS (equivalent); (b) `Easy2::new` also sets NOSIGNAL=1, a CLOEXEC opensocket callback and ERRORBUFFER (not visible); (c) non-UTF-8 session-id bytes lossy (see item 2); (d) `-V` trace reproduced by `Collector::debug`, not golden-tested. USERPWD/URL/USERAGENT lossy change from part 1 is withdrawn (now byte-exact).

## PORT-01 rows done (remote.rs)
POST, NETRC (+NETRC_FILE), HTTPAUTH, VERBOSE, SSL_VERIFYHOST/PEER, TIMEOUT (typed setters, `u64` seconds), USERPWD/URL/USERAGENT (byte-exact helper, a `char*` option, no int/long involved).
- B64 RW-24 tags round: devcheck anchors remote.1624-1627 added, withdrawn remote.361 tag removed, libc::isdigit replaced by u8::is_ascii_digit (one unsafe fewer), Side comment reworded.
