# HK-35 part 1: port steal in rw31d_common.rs (B103-hk35)

Mechanism: `free_port()` bound 127.0.0.1:0, dropped the socket and returned the port. Between the drop and the RPC server's bind the kernel may give that ephemeral port to an outgoing connection or another process; the test then talks to a foreign socket (seen: rw31d_access a48, "expected one response, got 0", rw31d_common.rs:172). The in-process HANDED_OUT list does not cover other processes or outgoing connections. The daemon helper `two_free_ports()` (C87, D-19047) has the same gap (not changed here).

Rejected attempt (commit 1714f815): take ports from 20000..30000, below the Linux and macOS ephemeral ranges. It narrows the window (no outgoing connection can get such a port) but does not close it: another process can still bind a fixed port in that range, and anything else may listen there.

Accepted design (opus 103-D2), a held probe on Linux: `held_port() -> (u16, Option<socket2::Socket>)` binds an IPv4 STREAM socket with SO_REUSEADDR to 0.0.0.0:0 and never listens; the port is deduplicated against the same HANDED_OUT list as `free_port`. The RPC server and the peer listener bind with SO_REUSEADDR (rpc_http.rs sys_make_listen_socket_reuseable, net.rs), so on Linux they can bind and listen on a port held by a bound, non-listening REUSEADDR socket, while bind(0) and the outgoing connects of other processes never get it, and a connect with no listener is refused. On macOS BSD semantics refuse the server's bind, so the socket is dropped at once (today's behaviour). `RpcSession` keeps the two sockets in a private `_hold` field, filled in `start()` for the rpc and peer ports; `Drop::drop` closes the session first, then the fields drop. `free_port()` keeps its signature (still used by w19, rw31d_web_listener.rs:618) and shares the HANDED_OUT static; see the w19 case below.

No test body changes: every rw31d_* test goes through `RpcSession::start` (g4_start, g5_start_unix included); no `RpcSession { .. }` literal exists outside `start`.

Evidence the runner must show (scripts/port-steal-stress.py from branch B103-rep): on the base, at least 1 failure; on the fix, 0 failures, with the a48 skip line visible; control run 0; the full rw31d_* set 5 times under the stress, 0 failures.

## w19 case (F10, free_port holds its probe)

With only `RpcSession::start` holding its ports, the whole `tests::rw31d_` filter under stress failed 5/5 on `w19_busy_port_is_retried_until_free` ("expected one response, got 0"): w19 (a D-697 body, not changed) takes a plain `free_port()`, binds its own blocker, the server retries, the blocker is released, and a foreign listener took the port in between. Before this change, w19 alone under the stress: 19/20 failures (ci-logs/B103-F10/w19-before).

Fix, helper only: `free_port()` now calls `held_port()` and, on Linux, stores the bound, never-listening SO_REUSEADDR probe (0.0.0.0) in a private `static HELD: Mutex<Vec<socket2::Socket>>` for the rest of the test process. No other process can get the port from bind(0) or an outgoing connect; w19's blocker (std `TcpListener::bind` sets SO_REUSEADDR on Unix) and the server's bind+listen still succeed, so w19 keeps its meaning (busy port, retry, listen when freed). A process-lifetime hold is acceptable: a test process takes a few dozen ports, the sockets never listen and die with the process. macOS is unchanged: the probe is dropped at once (BSD semantics refuse the server's bind, so no hold is attempted there).

Evidence: ci-logs/B103-F10/ (summary.txt per label).

## Evidence

- a48, before: on 9cfddafc (no fix), port-steal stress 100 runs gave 90 failures "expected one response, got 0" with the getaddrinfo -9 warn; accept-and-close count 46+44 = failures; control 0/100 with the skip line (branch B103-rep 57176633, ci-logs/repeat-B103/h1/e3-stress-{a,b}, e3-control-{a,b}).
- a48, after (RpcSession held probe): stress 0/100, skip line in all 100, accepted_closed 0 (ci-logs/B103-T1/hk35/ on B103-int). In the standard container a48's body never runs (no IPv6); the fix only turns the foreign-listener reply into a refused connect, so the test reaches its skip path.
- w19, before (free_port not held): stress 19/20 failures (ci-logs/B103-F10/w19-before); after free_port holds: 0/20; whole tests::rw31d_ filter under stress 5/5 failing (all w19) before, 0/5 after, plus 1 clean run without stress.
- Open: IPv6-container run of a48/w18 on the cell head (with and without stress) to show the holder does not block the server's "::" bind (to follow).
- IPv6 container slowness (ip6 global-address query, 10 s web shutdown wait, same as upstream): recorded as HK-40 in docs/audit/PLAN-units-hk.md (D-10906); no change.
