# BUG-21: rpc_server lifetime and hygiene (A05-B6, A05-B8, A05-B10, A05-B11, A05-B12, A05-B13)

Fixer commit 15a7176 (sonnet fixer note: docs/audit/batches/TB13/BUG-21-fixer-note.md). Records: D-1902; the unsafe growth is D-1906 (BUG-16a commit a96cd74).

## Changes (crates/libtransmission/src)
- rpc_server.rs (A05-B6) [rpc_server.265]: `alive_: Rc<Cell<bool>>`, new per `start_server`, cleared at the top of `stop_server` (so also on Drop and session close). The reply closure of `handle_rpc_from_json` clones it and returns without touching `req` or `server` when it is clear.
- rpc_server.rs (A05-B8) [rpc_server.266]: `load()` returns `want_start` (`#[must_use]`) instead of queueing `start_server`; new `start(&mut self)` does the `run_in_session_thread`. Callers `tr_rpc_server::new` and `tr_session::setSettings` (session.rs:5193) call it after load returned true. Log order: the "Serving RPC..." info lines now come before the server start.
- rpc_server.rs (A05-B10) [rpc_server.261]: `simple_response_body()` HTML-escapes `& < > " '`; `send_simple_response` adds the bytes with `evbuffer_add`.
- rpc_server.rs (A05-B11) [rpc_server.263]: `set_password` debug log no longer prints the salted hash.
- rpc_server.rs (A05-B12) [rpc_server.264]: `bindUnixSocket` rejects a path that does not fit `sun_path` with a warning and returns false (was: silent truncation).
- rpc_server.rs (A05-B13) [rpc_server.262]: `rpc_socket_mode_text()` gives "0" for mode 0.
- session.rs: only the `load`/`start` call site at 5193 [rpc_server.266].

## Rows
- DEVIATIONS: rpc_server.261, .262, .263, .264, .265, .266 (all p6-fix). rpc_server.260 belongs to BUG-16a (commit 7cbc365) and is recorded there.
- UPSTREAM_BUGS: A05-B6, B10, B11, B12. B8 and B13 are "n" in the review rows (Rust-only), so no upstream note.
- DECISIONS: D-1902.

## Tests (rpc_server.rs `mod bug21_tests`)
- `socket_mode_text_matches_alt_form_octal`: fails on the parent (`left: "00" right: "0"`), passes after.
- `simple_response_body_escapes_the_text`: fails on the parent (raw `<script>` in the body), passes after.
- `set_password_does_not_log_the_salted_hash`: fails on the parent (hash in the log), passes after.
- `bind_unix_socket_rejects_an_over_long_path`: fails on the parent (over-long path accepted), passes after.
- Helpers were introduced with the old behaviour first, so each test compiled and failed before the fix.

## No failing-before test, and why
- A05-B6: needs a live session plus an async RPC whose fetch finishes after the server is dropped; the GA daemon test (slow URL torrent_add, then session_close) named by the plan is the check.
- A05-B8: a signature change of `load`; the test cannot compile on the parent.

## Evidence
- ci-logs/gr-TB13-BUG-21-before.log: 4 failed, 0 passed (the four bug21_tests above).
- ci-logs/gr-TB13-BUG-21-after.log: bug21_tests 4 passed; rpc filter 26 passed, 2 ignored; session filter 21 passed.
- ci-logs/mod21.log: same results, plus clippy --workspace -D warnings, fmt, line-check OK.
- unsafe count (grep -c unsafe), port -> branch: session.rs 326 -> 326, rpc_server.rs 119 -> 126 (3 production lines for the liveness access through the raw server pointer, 4 in the test module, each with a SAFETY note; D-1906).
- Upstream line refs: the review rows cite rpc-server.cc:1832 and :1025, which do not exist in the 1045-line upstream file; the refs used are the lines of the same code in that file (189-198, 294, 359, 367-372, 395, 672, 694-695, 944, 979, 1014).
