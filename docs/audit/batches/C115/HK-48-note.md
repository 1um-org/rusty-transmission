# HK-48: rw31e_daemon held ports

1. Old `two_free_ports` bound two probe listeners on 127.0.0.1:0 and dropped them on return, before the daemon child bound: the port was free for the whole spawn-to-bind gap, so a parallel test's probe, daemon (peer or outgoing socket) or a second call could take it; the daemon's first RPC bind then failed and retried after 5 s (rpc_server.rs:2142-2152) while a request could reach the other test's daemon.
2. New `held_port` (after HK-35): a bound, never-listening SO_REUSEADDR socket on 0.0.0.0 kept in a static until the test process exits, plus a process-wide set of handed-out ports (two tests, or -p and -P, never get the same port).
3. Cross-process: the held socket never listens, so bind(0) and outgoing connects of other processes never pick its port and a request to it is refused; the daemon still binds it because the RPC listener (rpc_conn.rs `Listener::bind_tcp` -> `bind_socket(.., reuse = true)`) and the peer listener (net.rs `sys_make_listen_socket_reuseable`) set SO_REUSEADDR (Linux semantics; this test file is Linux only).
4. Result: the first bind cannot lose its port, so the 5 s retry is not entered.
5. Evidence: hk48-serial.log (300 runs, --test-threads=1) and hk48-parallel.log (100 runs, default threads), rc files 0; script hk48-repeat.sh. A demonstration of the old race was not made (it was 300/300 green on the old code too, D116-diagnosis.md; the window is closed by construction).

## Addendum (HK-50)
(i) HK-50 shows A106's 389/390 symptom, so "closed by construction" did not explain that failure (D-19079).
(ii) Correction (D-19085): a bound, non-listening SO_REUSEADDR socket does not keep another binary's daemon off the port. Cross-process exclusion is the flock claim of HK-50 (crates/daemon/tests/common/ports.rs).
