# BUG-14 fixer note (TB15)

Files: `crates/libtransmission/src/session.rs`, `stats.rs` (in-module `bug14_tests`). Tests: `run cargo test -p libtransmission --lib bug14` (6 pass); `--lib session` 26 pass; `--lib stats` 2 pass. clippy -D warnings, fmt, line-check (session.rs, stats.rs) clean. unsafe lines (`grep -c unsafe`): session.rs 328 (port 326; production code 0 added, +2 are the test helpers `sess` and `log_take` in bug14_tests), stats.rs 0 (port 0).
GR logs: `ci-logs/gr-TB15-BUG-14-before.log` (6 FAILED, tests against unfixed code), `-after.log` (6 ok).

| Finding | Change | Anchor | Test |
|---|---|---|---|
| B1 | `bound_ipv4_/6_ = None` before `BoundSocket::new` (emplace order) | session.564 | `rebind_same_port_drops_old_listener_first` |
| B14 | `.max(0)` on `secondsActive` | stats.001 | `backwards_clock_gives_zero_seconds_active` |
| B15 | keep old `default_trackers_str` on parse failure, warn naming the text | session.567 | `invalid_default_trackers_keeps_old_string_and_warns` |
| B16 | `makeDirLogged` warns on dir-create failure (resume/torrents/blocklists) | session.568 | `dir_create_failure_is_logged` |
| B19 | null `event_new` result: log error, return inert BoundSocket | session.563 | none: cannot inject an `event_new` failure; covered by the existing listener tests and code check |
| B20 | load logs the parse error; save renames an unparsable settings.json to settings.json.bad (replacing an older .bad) and logs | session.565 (load log), session.566 (rename) | `corrupt_settings_json_is_logged_and_kept_as_bad` |
| B21 | stats.json / stats.benc parse failure logs a warning before zero fallback | stats.002 | `corrupt_stats_file_warns_and_gives_zeros` |

Behaviour changes needing DEV rows: session.563..568, stats.001, stats.002 (numbers chosen above session.562 / unused stats.*; paperwork to confirm free).
The save-path rename is exercised through `tr_sessionSaveSettings` (the app calls it; session close does not).
Deferred: session_test.rs (B17 blocklist loop calling `tr_blocklistSetEnabled`; B18 ASSERT on `tr_file_read` in snapshot).
