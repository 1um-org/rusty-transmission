# HK-28 changed lines (crates/libtransmission/src/tests/peer_msgs_test.rs, helper `bug04_feed_with`)

No test removed, no test renamed, no assertion touched. Line numbers are in the file after the change (commit "HK-28: rw13a post-step wait ...").

| Line(s) | Change | Reason |
|---|---|---|
| 305-308 (new) | `ours.set_nonblocking(true)` and `let mut out = Vec::new()` moved up to right after `write_all(wire)`, with a comment | the post step's bytes are now read while the test runs, so our end must be non-blocking and `out` must exist before the wait; the write of `wire` stays blocking, before the switch |
| 310-313 (new) | `read_to_end(&mut out)` into `out`, `let before = out.len()` before the post step | `before` = bytes that arrived during the 900 ms wait (handshake, bitfield, receipt messages); the post step's message is the first thing that makes `out` grow past it |
| 319 (old) `sleep(500 ms)` -> 325-328 (new) | replaced by `waitFor(&mut || { read_to_end(&mut out); out.len() > before }, milliseconds(2000))` | the 500 ms sleep was one bandwidth-pulse period; a message under 128 bytes leaves only on the next pulse (peer_io.rs flush_outbuf_soon threshold, peer_mgr.rs BandwidthTimerPeriod), so the probe could drop the peer first (D-8307). `waitFor` scales its deadline with TR_TEST_DEADLINE_SCALE (HK-22). The result is not asserted: no caller's post step is silent, and if nothing arrived the callers' assertions on the bytes fail with the contents |
| 342-343 (old, removed) | `ours.set_nonblocking(true)` and `let mut out = Vec::new()` deleted at the end | both moved up (see 305-307) |
| 351 (new, was 344) | `let _ = (&ours).read_to_end(&mut out)` unchanged text, now appends to the `out` filled during the wait | the final drain after the drop still returns everything the peer wrote, in order |

Calls without a post step (`Rw13aAct::None`) skip the whole block: their timing is unchanged (900 ms sleep, drop, drain). Callers with a post step: rw13a_send_ut_pex_bytes, rw13a_send_ut_metadata_data_and_reject_bytes (2 calls), rw13a_send_ut_metadata_request_and_reject_bytes (first call), rw13b_ut_pex_sent_on_receipt_of_handshake, rw13b_cancel_block_request_event_and_bytes, rw13b_request_blocks_and_timeout_events_and_bytes; each sends at least one message in its post step.

## Review fix (commit "HK-28: drain before the post step on the session thread (review)")

Assertions byte-identical, names kept.

| Line(s) | Change | Reason |
|---|---|---|
| 310-313 (old, removed) | off-thread `read_to_end(&mut out)` and `let before = out.len()` before `run_for_torrent` | a bandwidth pulse between this drain and the post step could flush an earlier queued message (e.g. the on-receipt ut_pex in rw13a_send_ut_pex_bytes / rw13b_ut_pex_sent_on_receipt_of_handshake) and satisfy the wait before the post step's message |
| 309-327 (new) | `let ours2 = ours.try_clone().unwrap()`; channel is `mpsc::channel::<Vec<u8>>()`; inside the post closure `read_to_end(&ours2, &mut early)` immediately before `rw13a_act(post, ..)`; `ptx.send(early)` | the drain now happens on the session thread right before the post step, so no pulse can run between drain and post step |
| after `prx.recv_timeout` (new) | `out.extend(early)`; `let before = out.len()` | bytes drained before the post step are kept in order in `out`; `before` is the length right before the post step. The `waitFor(.. out.len() > before ..)` line (2000 ms, HK-22 scaled) is unchanged |
