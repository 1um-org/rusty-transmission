# RF5l-1 applied (D-141 (a)-(e))

Files: crates/daemon/src/daemon.rs, crates/daemon/src/daemon_posix.rs, DEVIATIONS.md (locators only). No `//|`/`//@` line changed, no code dropped.

## (a) Aliasing: raw `this: *mut tr_daemon` receivers (all applied; rule form, so no DEV row)
Signatures changed (old `&mut self`/`&self` to `unsafe fn ...(this: *mut tr_daemon, ...)`, each with a SAFETY note giving the true reason):
- daemon.rs:842 `reopen_log_file(this, filename: *const c_char) -> bool`
- daemon.rs:899 `report_status(this)`
- daemon.rs:928 `pub periodic_update(this)`
- daemon.rs:1583 `pub reconfigure(this)`
- daemon.rs:1661 `pub stop(this)`
- daemon.rs:1673 `pub start(this, foreground: bool) -> i32`
- daemon_posix.rs:116 `pub(crate) setup_signals(this, sig_ev: &mut *mut event) -> bool` (stores the caller's `this` as the event argument, no cast from a temporary `&mut`)
- daemon_posix.rs:209 `pub(crate) cleanup_signals(this, sig_ev: *mut event)`
- daemon_posix.rs:243 `pub spawn(this, foreground, exit_code, error) -> bool`

Callers and uses:
- start: the `config_dir`/`settings`/`settings_map` references are gone; each use is a short place expression through `this` (config_dir_, settings_ and the map re-derived per statement), each with a SAFETY line.
- parse_args (stays `&mut self`, not in the D-141 list): `map_ptr` removed; the null check stays up front and the map is re-derived at the top of every loop iteration; case 'e' calls `tr_daemon::reopen_log_file(self, optstr)` with the map unused afterwards (R5l-2 F1, daemon.rs ~1087, ~1187).
- reconfigure, periodic_update, report_status, stop, reopen_log_file: every field access is `(*this).field`.
- Callbacks `periodic_update` and `on_rpc_callback` (daemon.rs ~789, ~802) and `handle_signals` (daemon_posix.rs ~85, ~94) pass the raw pointer to `tr_daemon::periodic_update/stop/reconfigure(...)`.
- tr_main (daemon.rs:2199): `let this: *mut tr_daemon = &mut daemon;` derived once; init/handle_error go through `(*this)` short reborrows, spawn gets `this`.
- init, handle_error stay `&mut self`/`&self` (not in the list); no live reference spans a receiver call.
- Phase 4 Miri list: the daemon event loop chain (tr_main, spawn, start, setup_signals, handle_signals, reconfigure, stop, periodic_update, on_rpc_callback) is recorded here as D-141 requires.

## (b) Rule fixes (applied)
- R5l-3 F2/F7: both `if (init; cond)` sites now use the outer-block form, one statement per line: the lock-wait `deadline` block in start (daemon.rs ~1730) and the pidfile-free watchdir `dir` block (~1900), plus tr_main `error` (~2210). Every `if (init; cond)` in the files: those three (the `dir` one was a third instance of the same shape).
- R5l-3 F3: `[deviation: daemon.251]` tag added at every `stderr` use: daemon.rs:771, 880, 2147 (declaration at 15). DEV daemon.251 locators now `15, 771, 880, 2147`.

## (c) R5l-1 F4 (applied)
DEV daemon.250 locator changed in place to `upstream/libtransmission/utils.h:83`; text unchanged.

## (d) Cosmetics (all applied)
- R5l-1 F1 (daemon.rs:762 SAFETY now names tr_logGetQueue), F2 (Options is a const, constant promotion stated, ~441), F3 (indent of the `if c == b'g'` body, ~445-452).
- R5l-3 F4: default-argument comment on `generic_rescan_interval()` (~1925). F5: SAFETY texts of event_new/event_del/event_free corrected (no more `one_sec`). F6: SAFETY texts of tr_sessionSaveSettings, `my_session_ = session`, tr_sessionClose corrected (no more tr_ctor).

## (e) R5l-2 COORD 2
`shim::strings::c_str(MyName)` accepted as D-093(a); no change, no DEV.

## Locators
All DEV daemon.150-160 and 200-213 locators moved in place to their tag lines (text untouched); daemon.250/251 as above. devcheck `daemon daemon_posix`: 0 mismatches.

## Evidence
- line-check: daemon.rs OK (2 sections, 1206 lines), daemon_posix.rs OK (1 section, 195 lines).
- CI: `CI PASSED` (ci-logs/ci-run-p2w5-RF5l-1.log); daemon lib and bin built; workspace tests unchanged; count-unsafe ok.
- Smoke: ci-logs/smoke-p2w5-RF5l-1.log, `--version` and `-d --config-dir /tmp/tr-smoke-5l` exit 0, output identical to BF5l.
