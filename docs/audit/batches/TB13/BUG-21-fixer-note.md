# BUG-21 fixer note (A05-B6, B8, B10, B11, B12, B13)

Changes (crates/libtransmission/src):
- rpc_server.rs A05-B6 [rpc_server.265]: field `alive_: Rc<Cell<bool>>` (new per `start_server`, cleared at the top of `stop_server`, so also on Drop/session close); `handle_rpc_from_json` clones it into the reply closure, which returns without touching `req`/`server` when it is clear.
- A05-B8 [rpc_server.266]: `load()` returns `want_start` (`#[must_use]`) instead of queueing `start_server` itself; new `tr_rpc_server::start(&mut self)` does the `run_in_session_thread`; callers `tr_rpc_server::new` and `tr_session::setSettings` (session.rs ~5193) call it after `load` returned true. Log order change: "Serving RPC..." info lines now precede the server's start (it is queued after the password/whitelist lines, as before, but now strictly after load).
- A05-B10 [rpc_server.261]: `simple_response_body()` HTML-escapes `& < > " '` in the text (the 404 URI); `send_simple_response` adds the bytes with `evbuffer_add` (no format string). The URI is kept in the 404 body, escaped.
- A05-B11 [rpc_server.263]: `set_password` debug log no longer prints the salted hash.
- A05-B12 [rpc_server.264]: `bindUnixSocket` returns false with a warning when the path does not fit `sun_path` (old: silent truncation).
- A05-B13 [rpc_server.262]: `rpc_socket_mode_text()` gives "0" for mode 0.
- Not done: no separate test for A05-B6 and A05-B8 (they need a live session plus an async RPC; B8 is a signature change so a test cannot compile on the parent). The GA daemon test (slow URL torrent_add, then session_close) named in the plan is the check for B6.

Tests (rpc_server.rs `mod bug21_tests`, helpers were introduced with the old behaviour first so each test compiled and failed before the fix): `socket_mode_text_matches_alt_form_octal`, `simple_response_body_escapes_the_text`, `set_password_does_not_log_the_salted_hash`, `bind_unix_socket_rejects_an_over_long_path`.
Before (ci-logs/gr-TB13-BUG-21-before.log): 4 failed (`left: "00" right: "0"`, `the salted password hash was written to the log`, `an over-long unix socket path was accepted`, body contained raw `<script>`). After (gr-TB13-BUG-21-after.log): `bug21_tests` 4 passed; rpc filter 26 passed 2 ignored; session filter 21 passed; clippy --workspace -D warnings, fmt, line-check OK.
unsafe count (grep -c unsafe) port -> branch: session.rs 326 -> 326; rpc_server.rs 119 -> 126 (production 122: three Cell/Rc accesses through the raw server pointer for `alive_`; the other +4 are in the test module and each has a SAFETY comment).
Upstream-inherited: y for all six (rpc-server.cc:1832, :944, :672 for B10/B11/B12; B6 and B8 per review rows A05-B6 y, A05-B8 n [Rust-only aliasing]); B13 n.
Forbidden-file note: nothing needed outside rpc_server.rs and session.rs.
