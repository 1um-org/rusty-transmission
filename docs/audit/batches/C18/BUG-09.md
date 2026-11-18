# BUG-09: uTP limited-download tail (C18-PW)

What changed: under a download limit the request queue is at least 32 blocks (Floor), which at a low limit needs longer than the fixed 25 s `RequestTimeoutSecs` to drain, so late blocks were cancelled and re-requested (the residual tail of UB-peer_io-001, `docs/phase6/I1b.md`, `u5.md`).
- `peer_msgs.rs`: new `request_timeout_secs_for(allowed_bytes_per_sec: Option<u64>, queue_depth) -> i64` = 25 s + ceil(queue_depth * 16 KiB / rate), capped at 600 s; no limit or rate 0 keeps 25 s. `tr_peerMsgsImpl::request_blocks` computes the allowed rate (torrent limit if `uses_speed_limit`, session limit if `uses_session_limits`, the smaller) and uses it for the timeout of the blocks it queues, with `desired_request_count_` as the queue depth.
- Queue depth (`max_available_reqs`) and `check_request_timeout` are unchanged (upstream semantics); `peer_io.rs` not touched (no change needed there).
- Upstream bug: yes (UB-peer_io-001 residual; upstream has the same fixed 25 s timeout and Floor 32). The change is a recorded fix; no `[deviation]` or `[upstream-bug]` anchor comment added (paperwork worker decides rows).
- Not covered by unit tests: the wiring inside `request_blocks` (needs a live peer); the COORD's `scripts/u11.sh` gate measures it.

Tests: `tests/bug09_regress.rs`: bug09_no_limit_keeps_base_timeout, bug09_limit_scales_timeout_with_queue_drain_time, bug09_fast_limit_adds_at_most_a_second_and_is_capped. Before: compile error (function missing), `ci-logs/gr-C18-BUG-09-before.log`; after: 3 passed, `ci-logs/gr-C18-BUG-09-after.log`. Module tests (andshake rypto eer ebseed mse bug08 bug09 peer_io): 101 passed. fmt, clippy -D warnings, line-check peer_msgs, devcheck 0 findings.

Files: peer_msgs.rs, tests/bug09_regress.rs, tests/mod.rs.
`grep -c unsafe` peer_msgs.rs: 96 (after BUG-08) -> 96 (after BUG-09); A11 base 99.
