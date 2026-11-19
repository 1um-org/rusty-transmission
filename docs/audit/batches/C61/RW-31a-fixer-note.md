# RW-31a fixer note (D-6710), C61-RW31

Commits: 0dc3842b golden tests (on the libevent code); this commit the change.

## Changes
- sys_net.rs: `sys_make_listen_socket_reuseable` = `sys_setsockopt(SOL_SOCKET, SO_REUSEADDR, &1i32)` (no unsafe of its own); `sys_make_socket_nonblocking` = one libc `fcntl` F_GETFL/F_SETFL block (std cannot set O_NONBLOCK on a raw fd we do not own: `from_raw_fd` takes ownership and closes it); `sys_close` = libc `close` (OwnedFd would need the unsafe `from_raw_fd`). No evutil_* call is left in libtransmission/src apart from the unrelated tr-libevent-sys event API. Callers (net.rs, tr_udp.rs, tr_lpd.rs) unchanged: they go through the sys_* wrappers, so no edits there.
- rpc_server.rs `isIPAddressWithOptionalPort`: `crate::net::parse_sockaddr_port(host).is_some()` (the RW-08 std port, DEV net.031); fn made `pub(crate)` for the golden test.
- tools/difftest session_modes.rs `make_socketpair`: `UnixStream::pair` + `set_nonblocking` + `into_raw_fd`, no unsafe.
- peer_socket.rs: the two miri-ignore reasons reworded (close is now libc close; ignore kept, a Miri re-run by the COORD may lift it).
- evutil_inet_ntop/pton and sockets: already done by RW-08 (handover/coord-58.md).

## Tests
- net_test.rs: `rw31a_evutil_socket_helpers` (SO_REUSEADDR 0 -> set, idempotent; nonblocking recv gives -1/EAGAIN; close makes the fd EBADF; invalid fd -1 for both), `rw31a_is_ip_address_with_optional_port_table` (0/1 per row of the 110 rw08 inputs, captured on the old code). Green before (ci-logs/gr-C61-RW-31a-golden-before.log) and after (gr-C61-RW-31a-after.log: net_test 47, tr_udp 8, tr_lpd 10, lpd 11/3 ignored, peer_socket 4, rpc 54/2 ignored; all ok). rw08_from_string_table untouched and green.
- fmt, clippy -D warnings (workspace all-targets), line-check (rpc_server, peer_socket), devcheck 0: gr-C61-RW-31a-checks.log.

## Behaviour differences
- libevent logged `[warn] fcntl(fd, F_GETFL): ...` on a failed nonblocking call; the new helper returns -1 silently (log text only).
- difftest make_socketpair: UnixStream::pair sets CLOEXEC, the old socketpair did not (the harness execs nothing).
- reuseable error return: -1 as before.

## Unsafe (scripts/count-unsafe.sh; difftest is outside its scope)
- sys_net.rs 26 -> 25, rpc_server.rs 51 -> 49, others unchanged. TOTAL 2577 -> 2574.
- Removed sites: 3 real (rpc_server zeroed + evutil_parse_sockaddr_port call; sys_net reuseable), 2 only moved (sys_net.rs sys_make_socket_nonblocking evutil -> libc fcntl, sys_close evutil -> libc close); plus 1 real in difftest session_modes.rs (not counted by the script).

## DEFERRED / RIPPLES
- DEFERRED: none. RIPPLES: none beyond the allowed lines (rpc_server.rs visibility line; no session.rs edit).
- Suggested rows: DEV note under net.031 that rpc_server.rs:1670 now also uses parse_sockaddr_port (no new anchor added); LEDGER: RW-31a done.
