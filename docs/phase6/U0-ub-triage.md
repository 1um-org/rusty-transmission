# U0c: UPSTREAM_BUGS triage for Phase 6

Source: `UPSTREAM_BUGS.md` (80 `UB-*` entries on HEAD, not 79), Phase 4 handover "Not fully met / open", and `docs/upstream-watch/worklist-4.1.x.md` (50 changed files, `origin/4.1.x` = 53ae3d6). Analysis only; no code changed.

Result: **19 FIX** (incl. UB-peer_io-001 = U5), **61 LEAVE**, **6 FIX units** (U-A to U-F, 18 bugs) plus U5 (UB-peer_io-001) and U6 (completion.rs Cells), neither grouped here.

Criteria used: FIX = reachable from untrusted or user input in real use (RPC, peer wire, tracker/web responses, files on disk incl. torrent/resume/blocklist, CLI args) and causes hang, crash/panic, wrong data, invalid output, memory UB or lost settings, or a Rust panic/UB that C++ lacks, with a local (one module) small fix. LEAVE = test-only, vacuous assertion, unreachable (evidence given), cosmetic, race with no deterministic failing test, or already fixed upstream / by the translation.

## 1. Notes that apply to all units

- Each fix needs a regression test that fails on current `port` HEAD (assert the fix, run once before applying it, record the failure in `docs/phase6/<unit>.md`).
- Rows marked "worklist: yes" sit in modules that `scripts/upstream-watch.py` flags as `applies`; a P6 edit there can conflict with applying the 4.1.x hunks. Run those units after, or together with, the watch application (U-F), never in parallel with it. Hunks in `rpcimpl.rs` (announce-list setters, Rust lines ~2086-2175) are far from `tr_rpc_request_exec_batch` (line ~5229), so U-B merges cleanly if rebased.
- Two entries are fixed upstream in 4.1.x and must NOT be fixed separately: UB-utils-003 (`if (!!otop)` -> `if (!otop)`) and UB-show-300 (`<=` -> `<`), both in `utils/show.cc` hunks that the watch track already maps to `crates/utils/src/show.rs`.
- Race hygiene (optional unit, not proposed as FIX): UB-log-001, UB-crypto_utils_openssl-001, UB-makemeta-003, UB-verify-001, UB-web-002, UB-announce_list-001 are non-input-driven data races with no deterministic failing test. If the owner wants them closed, the evidence would be a Miri/TSan run, not a unit test; touches `log.rs`, `crypto_utils_openssl.rs`, `makemeta.rs`, `verify.rs`, `web.rs`, `announce_list.rs` (worklist: yes). Kept out of the FIX set.
- Debug builds still abort on faithful `TR_ASSERT`s for crafted inputs (D-163(c)); that is not a UB-* entry and stays "ship release builds".

## 2. All entries

| ID | Rust file | kind | Class | Reason / unit |
|---|---|---|---|---|
| UB-bitfield-001 | `libtransmission/src/bitfield.rs` | assertion-vacuous | LEAVE | vacuous assertion (debug-only TR_ASSERT never fails); no behaviour change |
| UB-tr_strbuf-001 | `libtransmission/src/tr_strbuf.rs` | logic | LEAVE | moved-from buffer is unusable in Rust; cannot be reached |
| UB-tr_arc4-001 | `libtransmission/src/tr_arc4.rs` | ub-integer | LEAVE | unreachable: callers pass fixed non-empty keys |
| UB-crypto_utils-001 | `libtransmission/src/crypto_utils.rs` | logic | LEAVE | unreachable: all callers pass a non-zero bound (peer-mgr.cc:2184 guards n != 0; pad() maxlen is a constant) |
| UB-log-001 | `libtransmission/src/log.rs` | race | LEAVE | race on log level; no deterministic failing test (see race hygiene note) |
| UB-log-002 | `libtransmission/src/log.rs` | ub-memory | LEAVE | unreachable: time is now(), not input |
| UB-benc-001 | `libtransmission/src/benc.rs` | logic | LEAVE | compile-time only, const overload never instantiated |
| UB-utils-001 | `libtransmission/src/utils.rs` | ub-integer | LEAVE | Rust char is u8, so the signed-char UB does not exist |
| UB-utils-002 | `libtransmission/src/utils.rs` | logic | LEAVE | cosmetic: ratios are never negative in real use (only the -1/-2 sentinels occur) |
| UB-variant_benc-001 | `libtransmission/src/variant_benc.rs` | ub-memory | LEAVE | unreachable: benc writes only float-narrowed doubles (<= 3.4e38, 46 chars) or inf; RPC/JSON never reaches benc doubles; Rust panics only on an impossible input |
| UB-quark-001 | `libtransmission/src/quark.rs` | ub-memory | LEAVE | unreachable: quarks come only from tr_quark_new |
| UB-crypto_utils_openssl-001 | `libtransmission/src/crypto_utils_openssl.rs` | race | LEAVE | race, effect is an idempotent re-init; no test |
| UB-tr_strbuf-002 | `libtransmission/src/tr_strbuf.rs` | ub-memory | LEAVE | unreachable: callers index within size() |
| UB-file_piece_map-001 | `libtransmission/src/file_piece_map.rs` | ub-memory | LEAVE | unreachable: peer requests are bounds-checked (peer-msgs.cc:2067 requires length >= 1 and byte <= total_size), webseed/inout offsets are below total size |
| UB-file_posix-001 | `libtransmission/src/file_posix.rs` | logic | FIX | unit U-C (section 3) |
| UB-file_posix-002 | `libtransmission/src/file_posix.rs` | logic | FIX | unit U-C (section 3) |
| UB-file_posix-003 | `libtransmission/src/file_posix.rs` | logic | LEAVE | unreachable: all callers pass valid lock operations |
| UB-file_posix-004 | `libtransmission/src/file_posix.rs` | logic | LEAVE | root cause of UB-inout-001; fixed there (inout.rs) so file_posix keeps its upstream contract that verify.rs relies on (num_read > 0) |
| UB-observable-001 | `libtransmission/src/observable.rs` | logic | LEAVE | unreachable: no caller move-assigns over a live tag |
| UB-getopt_test-001 | `libtransmission/src/tests/getopt_test.rs` | ub-memory | LEAVE | test-only |
| UB-announce_list-001 | `libtransmission/src/announce_list.rs` | race | LEAVE | latent race, no second-thread caller in 4.1.4 (CORRECTION in entry); module on worklist |
| UB-announce_list-002 | `libtransmission/src/announce_list.rs` | ub-memory | LEAVE | unreachable: all stored URLs were validated by tr_urlParseTracker; module on worklist |
| UB-announce_list-003 | `libtransmission/src/announce_list.rs` | ub-memory | LEAVE | unreachable: same invariant as -002; module on worklist |
| UB-torrent_metainfo-001 | `libtransmission/src/torrent_metainfo.rs` | logic | LEAVE | cosmetic: misleading log text, return value is unused by callers; module on worklist |
| UB-torrent_metainfo-002 | `libtransmission/src/torrent_metainfo.rs` | logic | FIX | unit U-F (section 3) |
| UB-web_utils-001 | `libtransmission/src/web_utils.rs` | logic | FIX | unit U-E (section 3) |
| UB-makemeta-001 | `libtransmission/src/makemeta.rs` | logic | FIX | unit U-E (section 3) |
| UB-makemeta-002 | `libtransmission/src/makemeta.rs` | logic | FIX | unit U-E (section 3) |
| UB-clients-001 | `libtransmission/src/clients.rs` | ub-memory | LEAVE | unreachable: only caller passes the 20-byte peer id |
| UB-clients-002 | `libtransmission/src/clients.rs` | ub-memory | LEAVE | benign: reads a byte still inside the peer id |
| UB-clients-003 | `libtransmission/src/clients.rs` | ub-memory | LEAVE | unreachable: only caller passes 20 bytes |
| UB-clients-004 | `libtransmission/src/clients.rs` | ub-memory | LEAVE | unreachable: callers pass a fixed non-zero buflen |
| UB-api_compat-001 | `libtransmission/src/api_compat.rs` | logic | LEAVE | dead branch, output identical: non-free-space total_size falls through to the lookup table |
| UB-torrent_files-001 | `libtransmission/src/torrent_files.rs` | logic | LEAVE | cosmetic log text |
| UB-torrent_files-002 | `libtransmission/src/torrent_files.rs` | logic | LEAVE | unreachable: every caller joins path elements with a "/" before the call, so the truncated byte is the separator (checked torrent-metainfo.cc:108, :308, :504, :537) |
| UB-magnet_metainfo-001 | `libtransmission/src/magnet_metainfo.rs` | ub-memory | LEAVE | unreachable: parseBase32Hash validates characters first |
| UB-magnet_metainfo-002 | `libtransmission/src/magnet_metainfo.rs` | logic | LEAVE | by design: v2-only magnets are rejected (torrents.cc:50); feature, not a defect |
| UB-torrent_metainfo-003 | `libtransmission/src/torrent_metainfo.rs` | logic | LEAVE | cosmetic: extra "unexpected:" warnings for ignored per-file keys; module on worklist |
| UB-makemeta-003 | `libtransmission/src/makemeta.rs` | race | LEAVE | race (checksum_piece_/cancel_), no deterministic failing test (race hygiene note) |
| UB-makemeta-004 | `libtransmission/src/makemeta.rs` | logic | LEAVE | dead code |
| UB-blocklist-001 | `libtransmission/src/blocklist.rs` | logic | FIX | unit U-A (section 3) |
| UB-blocklist-002 | `libtransmission/src/blocklist.rs` | ub-integer | LEAVE | unreachable: bin_file_ always ends in ".bin" (constructed with the suffix) |
| UB-tr_dht-001 | `libtransmission/src/tr_dht.rs` | ub-memory | LEAVE | debug-only assertion expression, one-byte over-read inside TR_ASSERT_MSG |
| UB-tr_dht-002 | `libtransmission/src/tr_dht.rs` | logic | LEAVE | cosmetic: bootstrap line with a bad port is kept with port 0 (harmless ping to port 0) |
| UB-port_forwarding_upnp-001 | `libtransmission/src/port_forwarding_upnp.rs` | ub-memory | LEAVE | Rust reads null as empty string, no crash |
| UB-port_forwarding_natpmp-001 | `libtransmission/src/port_forwarding_natpmp.rs` | logic | LEAVE | needs a NAT-PMP router mock to test and the state machine retries; low impact; fix would be local but no practical regression test |
| UB-port_forwarding_upnp-002 | `libtransmission/src/port_forwarding_upnp.rs` | logic | LEAVE | cosmetic log text |
| UB-web-001 | `libtransmission/src/web.rs` | abi | LEAVE | already solved by the translation (value passed as i64) |
| UB-web-002 | `libtransmission/src/web.rs` | race | LEAVE | race on task lists, no deterministic failing test (race hygiene note) |
| UB-ip_cache-001 | `libtransmission/src/ip_cache.rs` | other | LEAVE | lock-order inversion with the destructor, low confidence, destructor runs with no other owner |
| UB-bandwidth-001 | `libtransmission/src/bandwidth.rs` | logic | LEAVE | only reachable with a tiny explicit now (tests) |
| UB-bandwidth-002 | `libtransmission/src/bandwidth.rs` | logic | LEAVE | unreachable: the bandwidth tree is built internally (session > group > torrent > peer), never from input |
| UB-inout-001 | `libtransmission/src/inout.rs` | other | FIX | unit U-C (section 3) |
| UB-verify-001 | `libtransmission/src/verify.rs` | concurrency | LEAVE | race (destructor poll), the sleep call is an opaque barrier; no deterministic test |
| UB-session_alt_speeds-001 | `libtransmission/src/session_alt_speeds.rs` | ub-memory | LEAVE | unreachable: time is now(); the hang from a bad end minute is UB-rpc-400 |
| UB-torrent_magnet-001 | `libtransmission/src/torrent_magnet.rs` | logic | FIX | unit U-F (section 3) |
| UB-handshake-101 | `libtransmission/src/handshake.rs` | logic | LEAVE | unreachable: peer read buffer is capped at RcvBuf (8 KiB, peer-io.cc:465), well below 65536 |
| UB-handshake-102 | `libtransmission/src/handshake.rs` | logic | LEAVE | unreachable: same cap as -101 |
| UB-peer_mgr_wishlist-001 | `libtransmission/src/peer_mgr_wishlist.rs` | ub-memory | LEAVE | not shown reachable: spans come from next() out of each candidate's own unrequested set, so the set is non-empty; optional hardening (empty guard) if the file is touched |
| UB-announcer-200 | `libtransmission/src/announcer.rs` | logic | LEAVE | latent: no caller passes a null errmsg |
| UB-resume-150 | `libtransmission/src/resume.rs` | ub-memory | FIX | unit U-A (section 3) |
| UB-session-550 | `libtransmission/src/session.rs` | ub-memory | LEAVE | Rust uses u8, negative index does not exist |
| UB-session-551 | `libtransmission/src/session.rs` | logic | FIX | unit U-A (section 3) |
| UB-rename_test-200 | `libtransmission/src/tests/rename_test.rs` | ub-memory | LEAVE | test-only |
| UB-handshake_test-250 | `libtransmission/src/tests/handshake_test.rs` | ub-memory | LEAVE | test-only |
| UB-move_test-200 | `libtransmission/src/tests/move_test.rs` | ub-memory | LEAVE | test-only |
| UB-move_test-201 | `libtransmission/src/tests/move_test.rs` | ub-memory | LEAVE | test-only |
| UB-move_test-202 | `libtransmission/src/tests/move_test.rs` | ub-memory | LEAVE | test-only |
| UB-utils-003 | `utils/src/show.rs` | ub-optional | LEAVE | fixed upstream in origin/4.1.x (show.cc `if (!otop)`); apply via the upstream-watch track (show.rs on worklist), do not fix separately |
| UB-edit-300 | `utils/src/edit.rs` | ub-memory | FIX | unit U-D (section 3) |
| UB-edit-301 | `utils/src/edit.rs` | logic | FIX | unit U-D (section 3) |
| UB-show-300 | `utils/src/show.rs` | ub-library | LEAVE | fixed upstream in origin/4.1.x (show.cc `<` instead of `<=`); apply via the upstream-watch track |
| UB-remote-350 | `utils/src/remote.rs` | ub-library | LEAVE | already solved by the translation (arguments passed as i64) |
| UB-remote-100 | `utils/src/remote.rs` | ub-memory | LEAVE | cosmetic: Rust formats a zeroed tm for an unrepresentable server time, no crash |
| UB-rpc-400 | `libtransmission/src/rpcimpl.rs` | logic | FIX | unit U-B (section 3) |
| UB-rpc-401 | `libtransmission/src/rpcimpl.rs` | logic | FIX | unit U-B (section 3) |
| UB-rpc-402 | `libtransmission/src/rpcimpl.rs` | logic | FIX | unit U-B (section 3) |
| UB-session-552 | `libtransmission/src/session.rs` | logic | FIX | unit U-A (section 3) |
| UB-utils-004 | `libtransmission/src/utils.rs` | ub-integer | FIX | unit U-D (section 3) |
| UB-peer_io-001 | `libtransmission/src/peer_io.rs` | logic | FIX | unit U5 (section 3) |

## 3. FIX units

Files are disjoint across units, so U-A to U-F, U5 and U6 can run in parallel (separate `CARGO_TARGET_DIR` per D-602). Worklist column = module is in `docs/upstream-watch/worklist-4.1.x.md`.

### U-A: input files on disk (blocklist, resume, settings), 4 bugs

Files: `libtransmission/src/blocklist.rs`, `resume.rs`, `session.rs`. G3: `scripts/disk-compat.sh`. Worklist: none of the three.

| Bug | Fix idea | Regression test idea | Risk |
|---|---|---|---|
| UB-blocklist-001 (`parseCidrLine`, blocklist.rs ~l.666) | The Rust has `assert!(pflen < 32)`, so a valid `1.2.3.4/32` line (or `/33`) panics the daemon while importing a blocklist from the web (C++: UB; on x86 the mask becomes 0 and blocks all of IPv4). Treat `/32` as mask `u32::MAX`, reject `> 32` with `None` | unit test `parseCidrLine(b"1.2.3.4/32")` returns the single-address range and `/33` returns `None`; panics today | low |
| UB-resume-150 (`resume.rs` ~l.1219, `time_checked` list) | Guard `ll.unwrap()[0]` with `ll.unwrap().first()...unwrap_or(0)`; an empty list means base 0 | load a `.resume` whose `progress.time_checked` entry for a file is an empty list; today panics, after: loads | low |
| UB-session-551 (`session.rs` ~l.4814, `message-level`) | Read with `value_if::<i64>` instead of `bool`; bool accessor only accepts 0/1, so `--log-level=debug` / settings.json `message-level` 3-5 are ignored by the daemon (daemon.cc only inserts the key, it never calls `tr_logSetLevel`) | init a session with `message-level` = 4 and assert `tr_logGetLevel() == 4` (restore the level after); fails today | low (more log output when users asked for it) |
| UB-session-552 (`session.rs` `bandwidthGroupRead`, l.3835-3915) | Group limits are written as doubles and read back with `value_if::<i64>`; accept an `f64` too (cast to i64) | write `bandwidth-groups.json` with `"download_limit": 77.0`, run `bandwidthGroupRead`, assert the group limit is 77 KB/s; 0 today | low |

### U-B: RPC and JSON output, 3 bugs

Files: `libtransmission/src/session_alt_speeds.rs`, `rpcimpl.rs`, `variant_json.rs`. G3: `scripts/rpc-diff.sh` (the three `docs/phase4/U3-rpc.md` 6.4 groups `hang-alt_speed_time_end-1/-60`, `batch-empty` and the 1e100 ratio group are expected to flip to "bug-fix difference"), plus `scripts/smoke-webui.sh`. Worklist: `rpcimpl.rs` yes (different region), the other two no.

| Bug | Fix idea | Regression test idea | Risk |
|---|---|---|---|
| UB-rpc-400 (`session_alt_speeds.rs` `update_minutes`, l.567-588) | `session_set alt-speed-time-end` of -1 (or settings.json) makes `size_t end` ~2^64 and the loop never ends, hanging the daemon. Clamp begin and end into `[0, MinutesPerDay)` when stored/used (fixes RPC and settings.json together) | `set_end_minute(usize::MAX)` then `update_minutes`/`is_active_minute` returns within a timeout (run in a thread with a deadline); hangs today | low |
| UB-rpc-401 (`rpcimpl.rs` `tr_rpc_request_exec_batch`, l.5229) | An empty batch `[]` never calls the callback, so the HTTP request hangs. If `n_requests == 0`, call the callback once with a JSON-RPC `Invalid Request` error response | exec a `[]` batch and assert the callback fires once with error -32600; never fires today | low |
| UB-rpc-402 (`variant_json.rs` `Double`, l.697 / rapidjson shim writer) | Non-finite doubles (`seed_ratio_limit` 1e100 narrowed to a float inf) print nothing, giving `"seed_ratio_limit":,`; write `null` instead (valid JSON) | serialise a variant dict with `f64::INFINITY` and NaN, then parse the output; invalid JSON today | low |

### U-C: disk I/O, 3 bugs

Files: `libtransmission/src/inout.rs`, `file_posix.rs`. G3: `scripts/disk-compat.sh`, `scripts/swarm.sh` (seeding scenarios), `scripts/miri.sh file_posix` (in miri-list). Worklist: no (open_files.rs, next to inout, is on the list but is not touched).

| Bug | Fix idea | Regression test idea | Risk |
|---|---|---|---|
| UB-inout-001 (`inout.rs` `read_entire_buf` l.126 / `read_or_write_bytes` l.292; root: UB-file_posix-004, `tr_sys_file_read_at` returns false with no error at EOF) | A file shorter than recorded (truncated outside the daemon) makes `tr_ioRead` succeed with stale buffer contents, so garbage is uploaded to peers. In `read_entire_buf`, when the read returns false with no error set, set an `EIO`/short-read error so the existing "Couldn't read" path fires | torrent whose data file is truncated after verify; `tr_ioRead` must report an error, not 0; returns success today | med (changes torrent error handling for truncated files; check verify and the swarm run) |
| UB-file_posix-002 (`file_posix.rs` `tr_sys_path_copy`, l.540) | The user-space fallback runs only for errno 0/EXDEV/EINVAL, so `copy_file_range` returning ENOSYS/EOPNOTSUPP/EPERM (old kernels, NFS, seccomp) fails blocklist import, magnet `.torrent` copy and cross-device data moves. Also fall back for those errnos | pull the errno predicate into a small pure fn and unit test it (ENOSYS/EOPNOTSUPP/EPERM must fall back); the real syscall cannot be forced to fail | low |
| UB-file_posix-001 (same function) | `set_from_errno` is recorded before the fallback and left set after it succeeds (true returned with an error set). Clear the error when the fallback copy succeeds | force the fallback path (same pure fn / seam) and assert the error is empty on success | low |

### U-D: command line tools, 3 bugs

Files: `utils/src/edit.rs`, `libtransmission/src/utils.rs`. G3: `scripts/difftest-lib.sh` (utils of edit/remote), `scripts/difftest-parsers.sh` (utils parsing). Worklist: no (`show.rs` is on it but untouched).

| Bug | Fix idea | Regression test idea | Risk |
|---|---|---|---|
| UB-edit-300 (`edit.rs` ~l.326) | `-d` removing the last tier erases `announce-list`, then the "use next tracker as announce" block reads the dangling `announce_list` (Rust use-after-free via raw pointer; common case: torrent with one tracker in both `announce` and `announce-list`). Re-find `announce-list` in the dict after the removals (null if absent) | edit a single-tracker torrent with `-d <that tracker>`; run under ASan (`scripts/asan.sh`) or assert the output has no `announce`/`announce-list` and no crash | low |
| UB-edit-301 (`edit.rs` l.764, l.783) | `changed = addURL(..)` / `= setSource(..)` overwrite earlier `changed |=`, so `-d X -a Y` where `-a` is a no-op loses the `-d` change (file not saved, wrong count). Use `|=` | run edit with `-d` of an existing tracker plus `-a` of an already present one; assert file written and count == 1; not written today | low |
| UB-utils-004 (`utils.rs` `tr_num_parse_range`, l.1236) | `i <= INT_MAX` is always true for `2147483647` (`remote -t 2147483647`), so the loop never ends and the vector grows until killed. Iterate with an `i64` (or break when `i == high`) | `tr_num_parse_range("2147483647") == [2147483647]`, run in a thread with a deadline (hangs/OOM today); keep `"1-3"` etc. | low (`1-2147483647` still allocates 8 GB by design) |

### U-E: torrent creation and tracker names, 3 bugs

Files: `libtransmission/src/makemeta.rs`, `web_utils.rs`. G3: `scripts/difftest-parsers.sh` (web_utils), `scripts/difftest-lib.sh` (create). Worklist: no.

| Bug | Fix idea | Regression test idea | Risk |
|---|---|---|---|
| UB-makemeta-001 (`makemeta.rs` `blocking_make_checksums`, l.808-823) | The inner read loop ignores the result; a file shorter than scanned (or unreadable) leaves `n_read == 0` and spins forever, and `cancel_` is not checked inside it. If `n_read == 0`, set an error and return false (close the fd) | build a metainfo for a file, truncate it before `blocking_make_checksums`, assert it returns false with an error within a deadline; hangs today | low |
| UB-makemeta-002 (`makemeta.rs` `TorrentFile` ordering / `walkTree`) | Two files in one folder differing only by case collide in the `BTreeSet` and the later one is silently dropped from the torrent. Add the exact name as a tie-breaker so both are kept (order of non-colliding names unchanged) | directory with `a.txt` and `A.txt`; assert the builder lists 2 files; 1 today (case-sensitive FS only) | low |
| UB-web_utils-001 (`web_utils.rs` `getSiteName`, l.670-674) | The registrable-domain offset is taken in the lowercased copy but applied to the original `host`; when lowercasing changes the byte length the site name is cut wrongly and, if the offset exceeds `host.len()`, the slice panics (tracker host comes from torrents/magnets). Compute the offset against the same buffer or clamp it to `host.len()` | `getSiteName` for a host with a leading character whose lowercase has a different UTF-8 length (e.g. U+0130 followed by `.example.co.uk`); confirm it panics/misnames today, otherwise demote to LEAVE and record that | low |

### U-F: modules on the upstream-watch worklist, 2 bugs (run with or after the 4.1.x application)

Files: `libtransmission/src/torrent_metainfo.rs`, `torrent_magnet.rs` (both `applies` in the worklist, hunks elsewhere in the same files). G3: `scripts/difftest-parsers.sh`, `scripts/disk-compat.sh`. Worklist: yes for both.

| Bug | Fix idea | Regression test idea | Risk |
|---|---|---|---|
| UB-torrent_metainfo-002 (`torrent_metainfo.rs` `MetainfoHandler::Int64`, `piece length`) | `piece length` is narrowed to `u32` without a range check, so 2^32 + 16384 parses as 16384 (and -1 as 4 GiB); an untrusted .torrent is accepted with a layout other clients reject. Reject values outside `1..=u32::MAX` with the existing "invalid 'piece length'" error | parse a torrent with `piece length` 4294983680; accepted today, `false`/EINVAL after | low (could reject a crafted torrent that parsed before; real torrents unaffected) |
| UB-torrent_magnet-001 (`torrent_magnet.rs` `set_metadata_piece_helpers`, upstream torrent-magnet.cc:182) | The webseed vector is built and dropped, so `ws=` webseeds of a magnet are lost from the saved `.torrent`. Insert it as `TR_KEY_url_list` | build the saved metainfo from a magnet with a `ws=` URL; the resulting dict has `url-list`; absent today | med (saved file bytes differ from the C++ reference for such magnets; confirm the 4.1.x branch did not already change this block) |

### U5: UB-peer_io-001 (own unit, not grouped)

`libtransmission/src/peer_io.rs`; worklist: no. Call `utp_read_drained()` after the pulse-path read (patch `ci-logs/u11-p4-drained.patch`, `docs/phase4/U11-stall.md` section 6); uTP downloads under a speed limit run 5-15x slower with 15-120 s stalls. Regression scenario per U11-stall section 6. Risk: med (swarm behaviour). G3: `scripts/swarm.sh` mixed uTP scenarios, `scripts/u11.sh`.

### U6: cross-thread Cells in `completion.rs` (own unit, not grouped; not a UB-* entry)

`libtransmission/src/completion.rs` (Phase 4 open item): `size_when_done_` and `has_valid_` are `std::cell::Cell<Option<u64>>` (l.377, 379) that the verify thread writes while other threads read, same as upstream, no panic path. Fix idea: atomics or a `Mutex` around the cached values. Regression test idea: a compile-time `Sync` assertion on the type plus a threaded stress test (Miri flags the race today). Worklist: no. Risk: low.

## 4. Summary

| Unit | Bugs | Files | Worklist |
|---|---|---|---|
| U-A | UB-blocklist-001, UB-resume-150, UB-session-551, UB-session-552 | blocklist.rs, resume.rs, session.rs | no |
| U-B | UB-rpc-400, UB-rpc-401, UB-rpc-402 | session_alt_speeds.rs, rpcimpl.rs, variant_json.rs | rpcimpl.rs |
| U-C | UB-inout-001, UB-file_posix-001, UB-file_posix-002 | inout.rs, file_posix.rs | no |
| U-D | UB-edit-300, UB-edit-301, UB-utils-004 | utils/edit.rs, utils.rs | no |
| U-E | UB-makemeta-001, UB-makemeta-002, UB-web_utils-001 | makemeta.rs, web_utils.rs | no |
| U-F | UB-torrent_metainfo-002, UB-torrent_magnet-001 | torrent_metainfo.rs, torrent_magnet.rs | yes, both |
| U5 | UB-peer_io-001 | peer_io.rs | no |
| U6 | (completion.rs Cells) | completion.rs | no |
