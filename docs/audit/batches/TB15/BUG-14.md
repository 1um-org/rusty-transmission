# BUG-14: session behaviour (TB15, D-2101)

Unit: SESSION-B1, B14, B15, B16, B17, B18, B19, B20, B21. Fix commit: c4b35a8 (fixer note: `docs/audit/batches/TB15/BUG-14-fixer-note.md`).

## What changed
- B1 (session.rs ~5361, ~5387): listener rebind resets `bound_ipv4_`/`bound_ipv6_` before `BoundSocket::new`, so the old socket is dropped before the same port is bound. DEV session.564.
- B14 (stats.rs ~390): `secondsActive` is clamped to 0 when the wall clock steps backwards. DEV stats.001.
- B15 (session.rs ~7108): an unparsable default-trackers string keeps the old value and logs a warning. DEV session.567.
- B16 (session.rs ~7979): directories that cannot be created (config, resume, torrents, blocklists) are logged. DEV session.568.
- B19 (session.rs ~4493): a null `event_new` result logs an error and gives the inert BoundSocket. DEV session.563.
- B20 (session.rs ~4685, ~4739): load logs an unparsable settings.json; save renames it to settings.json.bad (replacing an older .bad) before writing the defaults. DEV session.565, session.566.
- B21 (stats.rs ~291): an unparsable stats.json or stats.benc logs a warning before the zero fallback. DEV stats.002.
- Tests: in-module `bug14_tests` in session.rs and stats.rs (test-only helpers, two with SAFETY notes). No production unsafe added.

## Deviation rows
DEVIATIONS.md: session.563, session.564, session.565, session.566, session.567, session.568, stats.001, stats.002. All are inherited from upstream C++ (UPSTREAM_BUGS.md "Fixed in audit", BUG-14 notes).

## Tests (cargo test -p libtransmission --lib bug14)
- session::bug14_tests::rebind_same_port_drops_old_listener_first (B1)
- stats::bug14_tests::backwards_clock_gives_zero_seconds_active (B14)
- session::bug14_tests::invalid_default_trackers_keeps_old_string_and_warns (B15)
- session::bug14_tests::dir_create_failure_is_logged (B16)
- session::bug14_tests::corrupt_settings_json_is_logged_and_kept_as_bad (B20)
- stats::bug14_tests::corrupt_stats_file_warns_and_gives_zeros (B21)

## Evidence
- GR before (unfixed parent): `ci-logs/gr-TB15-BUG-14-before.log`, 6 FAILED, 0 passed.
- GR after (fix): `ci-logs/gr-TB15-BUG-14-after.log`, 6 ok.
- Fixer: `--lib session` 26 pass; `--lib stats` 2 pass; clippy -D warnings, fmt, line-check clean.
- unsafe (`grep -c unsafe`): session.rs 328 (port 326; the +2 are the test helpers `sess` and `log_take`); stats.rs 0 (port 0).

## Not done in this unit
- B19 test: `event_new` failure cannot be injected; covered by code check and the existing listener tests.
- B17 and B18 (tests/session_test.rs:372-379, 779-781): deferred until A11-BUG-17 is on port.

## Ledger
LEDGER.csv notes added to the session.cc row (104) and stats.cc row (106); the header rows (105, 107) are unchanged.
