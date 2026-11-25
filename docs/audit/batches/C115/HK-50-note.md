# HK-50: daemon test binaries can give two daemons the same port (BUG-115 folded in as HK-52, test side)

## Cause
Test binaries run in parallel as separate processes. `rw25_daemon.rs` `two_free_ports` bound 127.0.0.1:0 twice and dropped the sockets before the daemon bound (the port is free for the whole spawn-to-bind gap). `rw31e_daemon.rs` `held_port` (HK-48) holds a bound, non-listening SO_REUSEADDR socket, but another binary's daemon also sets SO_REUSEADDR and listens on that port fine, so it does not exclude it. rw31e's session-close then reached rw25's daemon a (the 389/390 symptom of A106; BUG-115).

## Forcing evidence (worker 120-E1)
Branches C120-B115-E (head) and C120-B115-E-port (port): the forced collision failed 10/10 on both; the shim run had 0 hits. Logs: `bug115-C120-e1-*.log` on C120-B115-E.

## Fix (test files only)
`crates/daemon/tests/common/ports.rs` (`mod common;`): a port is handed out only after (a) an exclusive non-blocking flock on `<temp_dir>/rt-daemon-test-ports/port-<n>`, fd kept to process exit (kernel frees it, no stale claims), a failed claim skips the port; and (b) the held SO_REUSEADDR socket and the in-process set, as in HK-48. Used by every test file that picks a daemon port: rw25_daemon.rs, rw31e_daemon.rs, bug89_daemon.rs. bug50b_writers.rs and uns19_daemon.rs spawn the daemon but pass no port. Other crates' tests (libtransmission, utils) do not spawn the daemon binary.

## Forcing on the fix
Scratch branch C120-H50-force (never merged): E1's patch, with the forced rw31e test asking the helper for daemon a's port P. The helper refuses (`H50 REFUSED port` 10 times in the log) and the test takes another port. `hk50-forced.log`: 10/10 rounds, rw25 and rw31e rc 0. `hk50-control.log`: 10/10. Unit runs (`hk50-unit.log`): bug89 1, rw25 7, rw31e 6 passed.

## Review fixes (C120-H50b)
`try_claim` panics with path and error on any claim dir/file/flock error other than a lock conflict (was: returned false, `held_port` looped forever); probe sockets get FD_CLOEXEC right after creation so spawned daemons do not inherit them; doc comment corrected. Logs: `hk50b-*`.

## Changed lines (no assertion changed, no test removed)
- rw25_daemon.rs: the `two_free_ports` fn (9 lines) replaced by `mod common; use common::ports::two_free_ports;`. Reason: the dropped-probe window.
- bug89_daemon.rs: same replacement, same reason.
- rw31e_daemon.rs: the statics HANDED_OUT/HELD, `held_port` and `two_free_ports` (about 57 lines) moved unchanged in behaviour to the helper, plus the flock claim; replaced by `mod common; use ...`. Reason: cross-process exclusion.
