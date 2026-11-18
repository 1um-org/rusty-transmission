# A56 FIX: RW-23 listener test (Rw23PortChangeRestartsTheListener)

Cause: the failure was `assert_ne!(p1, p2)` (left == right == 41341), not the listener. `rw23_free_port()` bound
`127.0.0.1:0`, read the port and dropped the listener. Two calls in a row can get the same ephemeral port back
once the first listener is closed (the OS is free to reuse it), and parallel tests on other threads can also
draw the same port. Listener restart code in rpc_server.rs is not involved; no listener change was needed.

Fix (test only): `rw23_free_port()` now records every port it returns in a process-wide set and never returns
one twice, so `p1 != p2` always and no two RW-23 tests share a port. No retry or sleep.

Could not reproduce the old failure on demand (it depends on the OS reusing a port), so no "before" log.

Evidence: ci-logs/gr-A56-FIX-rw23-50x.log, 50/50 runs of `RpcTest` (30 tests) with `--test-threads=8`, all passing.
