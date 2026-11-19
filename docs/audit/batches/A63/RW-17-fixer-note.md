# A63 RW-17 fixer note: session C-API takes references

Base 59c94ae1 (port 742688e5 + file list). Design: `handover/wide-files.md` "## RW-17"; prototype applied, then phase 2 (d0598b7b), then the review fixes below (review of d0598b7b rejected it).

## What changed (final)
- 85 of the 119 raw `tr_session*`/`tr_blocklist*` C-API fns in session.rs are safe and take `&tr_session` / `&mut tr_session` (their `# Safety` docs, null asserts, body `unsafe` blocks and orphan `// SAFETY:` lines went). 34 stay raw `unsafe fn` (list below). The 4 fns that were already safe at 742688e5 (GetDefaultSettings, GetSettings, LoadSettings, Init) are unchanged in kind.
  - `tr_sessionGetRawSpeed_KBps(Option<&tr_session>, ..)`; nullable inputs are `Option<&[u8]>` (None = upstream nullptr = ""): SetDownloadDir, SetIncompleteDir, SetScript, SetRPCWhitelist/Password/Username, `tr_blocklistSetURL`, and the raw `tr_blocklistSetContent(*mut tr_session, Option<&[u8]>)`. `tr_sessionSaveSettings(&tr_session, &[u8], &tr_variant)`.
  - `session_c_bytes_or_empty` is NOT deleted (the d0598b7b note was wrong): it stays for the raw `tr_sessionSetDefaultTrackers`. The `[deviation: session.408]` comment no longer names it (tag kept).
  - getters still return the session-owned NUL copies (`*const c_char`, D-111(b)).
- `set_in_session_thread(session, unchanged, set)` (raw `unsafe fn`, home RW-19) replaces the four toggle closures (PeerPort, DHT, UTP, LPD); same order on the session thread.
- initImpl owned form (D-667 ruling 3): `tr_session__init_data` owns `config_dir`, `settings`, `done: mpsc::Sender<()>`; it moves into the session-thread closure; `initImpl(&mut self, data: &tr_session__init_data)`. Review fix 4: `done` is now sent by that closure AFTER `initImpl` returned, i.e. after its session-lock guard and its `&mut self` have ended (upstream's waiter reacquires the lock before `tr_sessionInit` returns, so it never runs while initImpl still holds it). The `//| data.done_cv.notify_one();` line now carries a `[deviation: session.501]` comment instead of the send. No regression test: the window (send, then guard drop, on the session thread) is a few instructions on another thread; neither the lock state nor a reference's end is observable from the waiting thread without an instrumentation hook in session.rs/session_thread.rs, and a timing test would pass on the old code too. The fix is structural (visible in the closure).
- BUG-55a doctests: unchanged from d0598b7b (5 pass).
- rpcimpl.rs: 11 `sess_get!` sites and 22 `sess_set!` sites are plain calls. `sess_get!` (base text) stays for `tr_blocklistGetRuleCount`; `sess_set!` stays for the raw setters (now incl. `tr_sessionSetCacheLimit_MB`). `tr_blocklistSetContent` call at :3011 is the base form (raw `session`, own `unsafe` + SAFETY) with `Some(filename.sv())`.
- daemon.rs: the 4 call lines of the fns kept raw (:1640 GetConfigDir, :1652 ReloadBlocklists, :1776 ConfigDirIsContended, :1796 SetRPCCallback) are back to the base form. Changed vs base: :901 GetRawSpeed `.as_ref()` (runs on the session thread), :1801 and :2080 SaveSettings `&config_dir_`.
- Tests: the call lines of the fns kept raw are back to the base form (blocklist_test, rpc_test identical to base for them; session_test's 3 IsRPCEnabled lines keep `&*`). Golden tests `tests::session_test::rw17::*` (4) unchanged in assertions; their calls of the re-rawed fns pass the raw pointer.
- No `//|`/`//@` line changed (`git diff 742688e5 | grep '^[-+] *//[|@]'` empty).

## Review fixes (d0598b7b rejected)
1. HIGH `setSettings__2` -> `tr_sessionSetCacheLimit_MB(this, ..)` again (base raw call); `tr_sessionSetCacheLimit_MB` is raw with its base field-level body (`(*session).cache...set_limit(&(*session).torrents_, ..)`); the cache trim -> `tr_ioWrite` -> `&mut *tor.session` no longer meets a live `&mut tr_session` from this path. The RPC path (`sess_set!` with the closure's `tgt: &mut tr_session`) is as at base; home RW-22/RW-19.
2. MED `tr_sessionSetRPCEnabled`, `tr_sessionSetRPCPort`: raw again (base bodies); rpc_test call lines base form. Home RW-19.
3. MED `tr_blocklistSetContent`, `tr_sessionReloadBlocklists`: raw again (emit `Blocklists::changed_` -> peer_mgr `on_blocklists_changed` reads `(*self.torrents_)`). Also `tr_blocklistSetEnabled` (same emit via `Blocklists::set_enabled`), `tr_sessionSetRPCCallback` and `tr_sessionGetConfigDir`/`tr_sessionConfigDirIsContended` (daemon main thread while the session thread runs). Call forms restored at rpcimpl.rs:3011 and daemon.rs. Home RW-19.
4. LOW-MED initImpl `done`: see above.
5. LOW the needless `unsafe {}` blocks with stale SAFETY lines in now-safe fns are gone: `tr_sessionSetAltSpeed_KBps`, `tr_sessionSetAltSpeedFunc`, `tr_sessionGetAllTorrents` (SetCacheLimit_MB and SetRPCPort are raw again with their base blocks). session.408 comment fixed.
6. Systematic pass: table below. Additionally kept raw by it: `tr_sessionSetIncompleteDirEnabled`, `tr_sessionIsIncompleteDirEnabled`, `tr_sessionGetPaused`, `tr_sessionIsUTPEnabled` (they take the session lock inside: the BUG-15a cross-thread readers/writers, like GetPeerPort/IsPexEnabled) and `tr_blocklistGetRuleCount` (lazy blocklist file load through RefCell, called from blocklist_test's thread).

## Kept raw `unsafe fn` (34), with homes
- RW-18: `tr_sessionSet`.
- RW-19 (design, 17-1): `tr_sessionClose`, `tr_sessionLoadTorrents`, `tr_sessionFetch`, `tr_sessionSetPeerPort`, `tr_sessionSetPeerPortRandom`, `tr_sessionSetPexEnabled`, `tr_sessionSetDHTEnabled`, `tr_sessionSetUTPEnabled`, `tr_sessionSetLPDEnabled`, `tr_sessionSetPortForwardingEnabled`, `tr_sessionSetDefaultTrackers`, `tr_sessionUseAltSpeed`, `tr_sessionUseAltSpeedTime`, `tr_sessionSetAltSpeedBegin/End/Day`.
- RW-19 (phase 2, BUG-15a lock inside): `tr_sessionGetPeerPort`, `tr_sessionIsPexEnabled`, `tr_sessionLock`.
- RW-19 (review, re-entrant or cross-thread): `tr_sessionSetCacheLimit_MB`, `tr_sessionSetRPCEnabled`, `tr_sessionSetRPCPort`, `tr_blocklistSetContent`, `tr_sessionReloadBlocklists`, `tr_blocklistSetEnabled`, `tr_sessionSetRPCCallback`, `tr_sessionGetConfigDir`, `tr_sessionConfigDirIsContended`, `tr_sessionSetIncompleteDirEnabled`, `tr_sessionIsIncompleteDirEnabled`, `tr_sessionGetPaused`, `tr_sessionIsUTPEnabled`, `tr_blocklistGetRuleCount`.

## Systematic pass: every fn still safe
Rule applied: raw if (b) is yes, or if (a) is yes and the body does more than plain field access (lock, emit, hop, lazy load, I/O). Plain field getters/setters stay safe even when a test thread calls them (as before, where each call derefed the raw fixture pointer for the access). Only callers in tests are cross-thread for these; no production non-session-thread caller (daemon, web/curl threads) calls a safe fn except `tr_sessionSaveSettings` (see its row). None of them reaches a callback, mediator, observer/emit, `run_in_session`, cache or io path: rpc_server setters only touch the `RefCell` config and log; `update_bandwidth` only takes the bandwidth node mutex and calls `tr_sessionUsesAltSpeed` (a field read); stats use the clock only.

| fn | body / callees | (a) non-session-thread caller while the session thread runs | (b) callback/mediator/emit/run_in_session/cache/io path to a raw session | verdict |
|---|---|---|---|---|
| `tr_sessionGetEncryption` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetEncryption` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetDefaultSettings` | no session; builds a map | n/a (no session param) | no | safe (already safe at 742688e5) |
| `tr_sessionGetSettings` | settings_ / alt_speeds_ save, rpc cfg RefCell borrow, log level | yes: via SaveSettings (daemon), tests | no | safe (already safe at 742688e5) |
| `tr_sessionLoadSettings` | no session; file read | n/a (no session param) | no | safe (already safe at 742688e5) |
| `tr_sessionSaveSettings` | GetSettings + file write + bandwidthGroupWrite (raw from the given `&`) | yes: daemon main thread (start/stop), tests | no | safe, reference form from base (session was `&tr_session` at 742688e5); home RW-19 |
| `tr_sessionInit` | no session param; creates it (raw blocks inside) | n/a (no session param) | no | safe (already safe at 742688e5) |
| `tr_sessionSetDownloadDir` | settings_ + NUL copy | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetDownloadDir` | NUL copy pointer | tests only: c30_tor_regress, move_test, test_fixtures, session_test | no | safe (plain field access) |
| `tr_sessionSetIncompleteFileNamingEnabled` | settings_ / alt_speeds_ field | tests only: move_test, rename_test | no | safe (plain field access) |
| `tr_sessionIsIncompleteFileNamingEnabled` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetIncompleteDir` | settings_ + NUL copy | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetIncompleteDir` | NUL copy pointer | tests only: move_test, session_test, test_fixtures | no | safe (plain field access) |
| `tr_sessionSetPeerPortRandomOnStart` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetPeerPortRandomOnStart` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetPortForwarding` | port_forwarding_ impl state field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetRatioLimited` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetRatioLimit` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionIsRatioLimited` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetRatioLimit` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetIdleLimited` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetIdleLimit` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionIsIdleLimited` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetIdleLimit` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetSpeedLimit_KBps` | settings_ + update_bandwidth (bandwidth mutex) | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetSpeedLimit_KBps` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionLimitSpeed` | settings_ + update_bandwidth (bandwidth mutex) | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionIsSpeedLimited` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetAltSpeed_KBps` | alt_speeds_ settings + update_bandwidth (bandwidth mutex); no mediator | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetAltSpeed_KBps` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionUsesAltSpeedTime` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetAltSpeedBegin` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetAltSpeedEnd` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetAltSpeedDay` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionUsesAltSpeed` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetAltSpeedFunc` | two callback fields | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetPeerLimit` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetPeerLimit` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetPeerLimitPerTorrent` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetPeerLimitPerTorrent` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetPaused` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetDeleteSource` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetRawSpeed_KBps` | top_bandwidth_ read (bandwidth mutex) | no: daemon hops to the session thread; test | no | safe |
| `tr_sessionGetAllTorrents` | torrents_ vector copy | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionIsDHTEnabled` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionIsLPDEnabled` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetCacheLimit_MB` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetCompleteVerifyEnabled` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionIsPortForwardingEnabled` | port_forwarding_ impl is_enabled_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_blocklistIsEnabled` | settings_ flag | tests only: blocklist_test, session_test | no | safe (plain field access) |
| `tr_blocklistExists` | blocklists_ vector len | tests only: blocklist_test | no | safe (plain field access) |
| `tr_blocklistSetURL` | settings_ + NUL copy | tests only: session_test | no | safe (plain field access) |
| `tr_blocklistGetURL` | NUL copy pointer | tests only: session_test | no | safe (plain field access) |
| `tr_sessionIsRPCEnabled` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetRPCPort` | rpc cfg RefCell read | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetRPCWhitelist` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetRPCWhitelist` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetRPCWhitelistEnabled` | rpc_server cfg RefCell field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetRPCWhitelistEnabled` | rpc_server cfg RefCell field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetRPCPassword` | rpc_server cfg RefCell field + tr_logAddDebug | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetRPCPassword` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetRPCUsername` | rpc_server cfg RefCell field + tr_logAddDebug | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetRPCUsername` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetRPCPasswordEnabled` | rpc_server cfg RefCell field + tr_logAddDebug | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionIsRPCPasswordEnabled` | rpc_server cfg RefCell field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetScriptEnabled` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionIsScriptEnabled` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetScript` | settings_ + NUL copy | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetScript` | NUL copy pointer | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetQueueSize` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetQueueSize` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetQueueEnabled` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetQueueEnabled` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetQueueStalledMinutes` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetQueueStalledEnabled` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetQueueStalledEnabled` | settings_ / alt_speeds_ field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetQueueStalledMinutes` | settings_ / alt_speeds_ field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetAntiBruteForceThreshold` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionGetAntiBruteForceThreshold` | rpc_server cfg RefCell field | tests only: session_test | no | safe (plain field access) |
| `tr_sessionSetAntiBruteForceEnabled` | rpc_server cfg RefCell field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetAntiBruteForceEnabled` | rpc_server cfg RefCell field | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetQueueStartCallback` | two callback fields | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetRatioLimitHitCallback` | two callback fields | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetIdleLimitHitCallback` | two callback fields | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetMetadataCallback` | two callback fields | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionSetCompletenessCallback` | two callback fields | tests only: move_test | no | safe (plain field access) |
| `tr_sessionGetStats` | session_stats_ + clock | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionGetCumulativeStats` | session_stats_ + clock | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |
| `tr_sessionClearStats` | session_stats_ + clock | no (session thread: rpcimpl, torrent.rs, C API) | no | safe |


## Unsafe (scripts/count-unsafe.sh; baseline ci-logs/ci-A59r.log TOTAL 2385; log ci-logs/unsafe-A63-RW17-fix-after.log)
| module | 742688e5 | d0598b7b | now |
|---|---|---|---|
| session.rs | 460 | 259 | 286 |
| rpcimpl.rs | 35 | 33 | 35 |
| tests/session_test.rs | 116 | 118 | 118 |
| blocklist_test, rpc_test, move_test, rename_test, c30_tor_regress, torrent.rs, daemon.rs | unchanged | unchanged | unchanged |
| TOTAL | 2385 | 2184 | 2213 (-172) |

D-685 accounting (now vs 742688e5):
- Really removed: session.rs 176 (85 `unsafe fn` + their body blocks + 2 initImpl blocks); rpcimpl.rs 0 by grep (`sess_get!` stays; 11 macro-hidden get sites and 22 `sess_set!` sites became plain calls, the macros are counted once).
- Moved: 0 (the d0598b7b `&mut *this` in setSettings__2 is gone; the base raw call is back).
- Added: 2 (`set_in_session_thread` `unsafe fn` and its block; the 4 toggle blocks stay as calls to it: code moved, no site removed). New test code: 2 net in session_test (golden tests).
- Review fixes vs d0598b7b: session.rs +27 = +33 (14 fns back to raw with their base text: 14 `unsafe fn` + 19 body blocks) - 2 (the d0598b7b blocks of SetCacheLimit_MB/SetRPCPort they replace) - 3 (needless blocks removed) - 1 (setSettings__2 `&mut *this`); rpcimpl.rs +2 (`sess_get!` body and the :3011 block, both base text).

PD-8 +284 (D-674):
- Taken back here: ~174 (net session.rs -174, all in the C-API section).
- Left with homes: ~70 sites in the 34 raw fns and their `sess_set!`/`sess_get!` callers: RW-18 (`tr_sessionSet`), RW-19 (all other raw fns above, `set_in_session_thread`). rpcimpl rest -> RW-22; SESSION-B13 lock callbacks and Mediator `timer_maker` -> small unit after C61/B60/RW-13b, or RW-19.

## Tests (container, rusty-transmission/dev)
- Golden tests: `ci-logs/gr-A63-RW17-before.log` (4/4, unchanged code), `-after.log` (d0598b7b), `ci-logs/gr-A63-RW17-fix-after.log` (4/4).
- Modules `cargo test -p libtransmission --lib -- session rpc blocklist move_test rename_test bug15a c30_tor cache inout`: `--test-threads=1` 145 passed, 2 ignored (`ci-logs/test-A63-RW17-fix-modules-serial.log`). With `--test-threads=4`: 145 passed in the first run (`-fix-modules.log`, before the GetRuleCount change); after it, 144/1 in two runs (`-fix-modules2.log`): `rpc_server::bug21_tests::set_password_does_not_log_the_salted_hash` ("the debug line was not captured"), the BUG-69 log-state race (session-creating tests set the process-global log level/queue in initImpl without `global_state_lock`); rpc_server.rs is not touched; alone it passes (`-fix-bug21.log`, 4/4), serial all pass.
- `cargo test --doc -p libtransmission session::`: 5 passed (`ci-logs/doc-A63-RW17-fix-session.log`).
- `cargo test -p daemon`: ok (`ci-logs/test-A63-RW17-fix-daemon.log`).
- `cargo check --workspace --all-targets`: rc 0, 0 warnings (`ci-logs/check-A63-RW17-fix-workspace.log`).
- clippy `-D warnings`: rc 0 (`ci-logs/clippy-A63-RW17-fix.log`). fmt `--check`: rc 0 (`ci-logs/fmt-A63-RW17-fix.log`).
- count-unsafe: rc 0 (no MISSING).

## Integration
- B60 hunks: rpcimpl.rs (ours :3011 is next to B60's :3037) and session.rs :8705.
- C61-RW25 rewrites daemon.rs: of our 7 call lines only 3 still differ from base (:901, :1801, :2080). Whoever integrates second rebases them.
