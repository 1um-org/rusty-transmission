# UNS-09a fixer note (A52)

Unsafe (scripts/count-unsafe.sh, `unsafe` keywords): peer_socket.rs 14 -> 2; peer_io.rs 52 -> 43; tr_utp.rs, handshake.rs untouched (9, 44); crate total 3437 -> 3416.

## Changed
- peer_socket.rs: the union + `type_` become `enum tr_peer_socket__handle { None, Tcp(fd), Utp(NonNull<UTPSocket>) }` (Default = None). Its `Drop` does the close (n_open_sockets decrement, `tr_net_close_socket`, `utp_set_userdata(null)` + `utp_close`), once. `tr_peer_socket::close()` just assigns `None`; moves are `mem::take` (source keeps None); no `mem::zeroed`. Accessors `handle.tcp()` / `handle.utp()`. `try_read/try_write` return `Result<usize, tr_error>` (Err = error set; the count is always 0 then, so the trace text is unchanged). Remaining unsafe: `utp_write` (FFI) and the utp half of the handle's Drop (FFI, one block).
- peer_io.rs: `new()` builds the Box and calls `set_socket` on it (no `Box::into_raw`/`from_raw`); `set_socket` is a plain move `self.socket_ = socket_in`, one `event_base()` read for both events; `reconnect` and `get_socket__1` take one `&mut tr_session` for open + new socket; `new_outgoing` copies the transport list once (no per-element unsafe re-read); `utp_error_name()` helper replaces two raw table reads (`.get(i)`, out of range gives an empty name); `try_read/try_write` callers use the Result; p6 tests use `UnixStream::pair` (3 unsafe fewer).
- Test: peer_socket.rs `handle_tests` (default None, drop closes, move leaves None and closes once, close resets).

## Left raw (reason)
- `tr_peerIo::try_write/try_read/did_write_wrapper/can_read_wrapper/on_utp_*`, `call_error_callback`, the flush callback in `create` (`*mut tr_peerIo`): re-entrant (owner callbacks can re-enter or free the io, D-075(e)); `SharedPtr::from_box_cyclic` stays (set_socket registers the object address with libevent/libutp, so the object must be at its final heap address; `make_shared_cyclic` would move it after set_socket).
- `unique_lock(session)` sites: provenance by design (D-080/D-081). FFI (event_*, utp_*, libutp callbacks).
- `&tr_session` once per fn: not done where the session is reached by `&mut` through `tr_net_open_peer_socket` or must stay raw for `unique_lock`; done in reconnect/new_outgoing.
- No ripples into other files. fmt_runtime lines untouched.

## Paperwork (not edited here)
New code comments tagged `UNS-09a:` (not `[deviation:]`) for: handle enum replaces union+type_, Result signatures of try_read/try_write, `new()` without the raw round trip. A DEV row (peer_socket.00x) may be added by paperwork.

## Tests (container, -- --test-threads=4)
lib `peer_io` 3, `peer_socket` 4, `handshake_test` 7, `peer_msgs_test` 17, `utp` 4: all pass. build --workspace --all-targets, clippy -D warnings, fmt --check, line-check (peer_socket, peer_io) clean. Logs in ci-logs/*-A52-UNS09*.log.

## Review fix-up
- `new()` is back to `Box::into_raw` / `set_socket` via the raw pointer / `Box::from_raw` (two SAFETY-commented unsafe blocks restored), so the pointer registered with libevent/libutp comes from the final allocation (Stacked Borrows: a Box move would invalidate it). peer_io unsafe count: +2 versus the first UNS-09a cut (see count below). `// [deviation: peer_io.122]` tag restored above `write()`.
peer_io unsafe lines (grep -c unsafe): 44 before fix-up, 46 after.
