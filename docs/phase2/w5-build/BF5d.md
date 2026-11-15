# BF5d: build-fix, sub-wave 5d (session)

Method: followed docs/phase2/w5-build/BF5d-brief.md. `session` registered with tools/gen-mods (the `#[path]` line of tests/mod.rs for torrents_test restored after regeneration), stubs/session.rs deleted, stubs/rpc_server.rs created, then `cargo check -p libtransmission --tests` (D-104 lock, container) until clean (syntax was already clean; about 130 resolve/type errors), then CI. Translation-error fixes are not DEVs (D-093(a)).

## Changes per file (classification)

- `src/lib.rs`: `session` registered (gen-mods), `stubs/rpc_server.rs` registered. Registration.
- `src/stubs/session.rs`: deleted. DEV session.001-009, peer_mgr.654, announcer.501: WITHDRAWN rows + CORRECTION rows.
- `src/stubs/rpc_server.rs` (new): `tr_rpc_server`, `tr_rpc_server__Settings` with the 24 members listed in T5d-6/7/9/10, `unimplemented!` bodies. DEV rpc_server.001. `*_c_str` accessors stand for upstream `.c_str()` (D-106(b)). stubs/rpcimpl.rs unchanged (session.rs names nothing new from rpcimpl).
- `src/session.rs` (translation errors): imports (`shim::{milliseconds, nanoseconds, seconds, HasCStr, RecursiveMutex, SharedPtr, CStrTemp}`, values, transmission, `tr_dht::tr_dht`, `tr_lpd::tr_lpd` explicit to beat the module/trait ambiguity); `config_dir_/resume_dir_/torrent_dir_/blocklist_dir_` are `Vec<u8>` (were `String`; makeXxxDir return `Vec<u8>`); `scriptFilename` returns `&mut Vec<u8>`; default-argument/width fixes (`peer_limit_* as usize`, `TrDefaultPeerPort as u16`, `tr_diffserv_t::new__2`, `operator_int()`, `Speed::new__2(kbyps as u64, ..)`, `umask as mode_t`, tr_sessionGet/SetPeerLimit casts); `stats()`/`stats__2()` return `tr_stats` (header `auto&`); `getBandwidthGroup(..sv())`; `tr_rand_int(..) as u16`; `<dyn tr_lpd>::create` etc. for the five `create` calls; `bound_ipv4_/bound_ipv6_` are `Option<Box<tr_session__BoundSocket>>` and `bind_address` result passed by reference; `onCanRead` is `extern "C"` and the event flags are cast to `i16`; `queue_session_thread/run_in_session_thread` call the object-safe `queue/run` of `dyn tr_session_thread`; `WebMediator::run` wraps the `FnMut(&Response)` in an `FnOnce(Response)` closure; `ip_cache_.get()` for `update_addr`; missing `impl tr_session {` around `closeImplPart2`; `verifier_` reset builds `Box::from_raw(tr_verify_worker::new())`; `mut num_wanted`; `tr_sys_dir_create__2(&Vec<u8>)`; new fields `blocklist_url_c_: CStrTemp` and `script_c_: [CStrTemp; 3]` (D-106(b), DEV session.400/401), set in the constructor and refreshed in `setBlocklistUrl` / `setScript`; 130 `// SAFETY:` notes added.
- `src/session.rs` DEVs: session.500 (`time_point_cast` written as `time_point::new(duration_cast<seconds>(..))`), session.501 (`done_cv.wait(lock)` is `wait_any(&session_mutex_)`).
- `src/serializer.rs`: DEV serializer.012: `FieldsTuple` impls for 17..64 fields (Settings has 61), `Converters__Dispatch for tr_log_level`.
- `src/tr_lpd.rs`: DEV tr_lpd.018: `TorrentInfo` fields `pub`.
- `src/announcer.rs`: `tr_session::set_global_address((*this).session, ..)` (raw receiver, D-097(c)); translation fix.
- `src/torrent.rs` (8 sites), `src/webseed.rs` (1): `tr_session::run_in_session_thread(session_ptr, closure, args)` (raw receiver); translation fix.
- `src/tr_utp.rs`: `addIncoming(tr_peer_socket::new__3(&addrport, utp_sock))`; CORRECTION tr_utp.009.
- `src/announcer_http.rs`: DEV announcer_http.501: `fetch` called through a `*mut` cast of the `const` session pointer (2 sites).
- `src/tests/test_fixtures.rs`: `tr_sessionClose(self.session_, DeadlineSecs)` (raw pointer argument; no test body or assertion changed).
- `DEVIATIONS.md`: locators of 83 active rows re-derived by script (part-file paths to src paths, lines to tag lines); WITHDRAWN/CORRECTION rows above; new rows listed above. No existing row deleted or rewritten except locators.

## Stub items

stubs/rpc_server.rs (24 items): Settings::{new, new__2, save}; tr_rpc_server::{new, load, settings, port, set_port, is_enabled, set_enabled, is_whitelist_enabled, set_whitelist_enabled, set_whitelist, whitelist_c_str, username_c_str, set_username, is_password_enabled, set_password_enabled, get_salted_password_c_str, set_password, set/get_anti_brute_force_limit, set/is_anti_brute_force_enabled}. DEV ids: rpc_server.001.

## Carries (W4/5c)

- D-081: `tr_session::unique_lock` is `pub unsafe fn unique_lock(this: *const tr_session) -> RecursiveRawGuard` (session.rs:2051).
- D-097(c)/D-103 C2: `set_global_address(this: *mut tr_session, addr: &tr_address)` (session.rs:2969); caller announcer.rs:2333 updated.
- D-111(j): `torrents()` keeps `&mut self` (session.rs:2009); torrent `stats(&mut self)` (torrent.rs:5305) callers compile unchanged. `tr_announcerAddBytes` is still the free function reached from peer_mgr.rs (2513, 2929, 2994), not through session.
- No scheduled test reaches an rpc_server stub at run time (no `unimplemented` panic in the log).

## Evidence

- `ci-logs/ci-run-p2w5-BF5d.log`: CI PASSED (fmt, build, clippy -D warnings, test, line-check, count-unsafe).
- `ci-logs/cargo-test-p2w5-BF5d.log`: 571 passed / 0 failed / 9 ignored.
- `ci-logs/pass-compare-p2w5-BF5d.log`: 395 expected, 394 passed, 0 failed, 1 missing (`TorrentsPieceSpanTest.exposesFilePieceSpan`, D-110), 7 extra.
- count-unsafe: unsafe 3281, SAFETY 3273, MISSING 0. count-stubs: 2 files (rpcimpl, rpc_server), 25 items.
- devcheck (listed modules + serializer, tr_lpd): 0 new mismatches; remaining output is the known one-pipe WITHDRAWN rows (peer_io.001/002, peer_mgr.001/.154/.300/.350/.351/.401-.403/.655, torrents.001, announcer.502) plus session_id.005, webseed.003 and serializer.001 (withdrawn rows).

## Notes for review

1. `tr_sessionGetDownloadDir/ConfigDir/IncompleteDir` (session.302) return `downloadDir().c_str().as_ptr()` of a temporary `CStrTemp`: dangling pointer. Only the blocklist URL and scripts got stored NUL copies; the directory getters need the same.
2. `script_c_/blocklist_url_c_` are refreshed in `setScript/setBlocklistUrl` and the constructor, not when `settings_.load` / `setSettings` rewrite the fields.
3. `tr_session::fetch(&mut self)` (session.100) vs the `const` callers: two `*const -> *mut` casts in announcer_http.rs (announcer_http.501); aliasing question for the RF.
4. `closeImplPart2` reset of `verifier_` builds a fresh worker instead of destroying it (session.350 form); `tr_session::new` builds a `Box` via `into_raw/from_raw` with placeholder mediators (session.457).
5. 130 generic `// SAFETY:` notes were added mechanically in session.rs; they should be sharpened by the review.
6. gen-mods regeneration of tests/mod.rs drops the `#[path]` line of torrents_test (restored by hand; same as BF5c note 5).
