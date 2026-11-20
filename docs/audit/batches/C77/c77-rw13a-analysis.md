# C77 r3: rw13a_send_ut_metadata_data_and_reject_bytes failure, mechanism

Analyst (opus, read-only), 2026-11-20. Code read at C61 8eb6f6d2 (worktree target/wt/C61). Logs: target/wt/C61/ci-logs/hang-C77r3-serial-run50-fail.log, hang-C77r3-rerun-rw13a-send.log, hang-C77r3-rw10-rw13a.log.load.

## Verdict

**(A) test timing.** The test's fixed 500 ms sleep after the post step is exactly one bandwidth-pulse period, and the reject message is flushed only by that pulse. The race is in test code and product code that are identical on port 85de65ce and on C61. B74 (D) is ruled out: the sleeps are the same in 35e0e9e1 (round 1 base), dc8fc247, 85de65ce and 8eb6f6d2. B74 first scaled them (0c0755c0) and then put them back unscaled (18d9ac2c), so the net change is zero. The bridge (B) carries the pulse timer, so it is on the path. It does not create the race, and it can only shift its rate slightly (see below). (C) does not apply: the product behaviour is upstream's design.

## Mechanism (evidence)

1. The test calls `bug04_feed_with` (peer_msgs_test.rs:262-345). It writes `wire`, then `sleep(900 ms)` (l.305). It runs the post step (`add_next_metadata_piece`) on the session thread, waits for it to finish (`prx`), then `sleep(500 ms)` (l.319). Then a `run_in_session_thread` probe drops the peer, and the test reads what reached the socket. Bytes still in the peer io's `outbuf_` at the drop are lost. Both sleeps are fixed and unscaled. There is no waitFor.
2. Second half of the test: the peer requests piece 999. `parse_ut_metadata` (peer_msgs.rs:3466-3470) queues it, because the torrent is complete and public. The post step's `add_next_metadata_piece` (peer_msgs.rs:4680) finds no metadata piece 999 and calls `protocol_send_message`. That puts the 33-byte reject into `outbuf_` synchronously.
3. `write_bytes` calls `flush_outbuf_soon` (peer_io.rs:1902), a zero-delay single-shot timer. Its callback (peer_io.rs:964-989, upstream issue 7307) writes only if `outbuf_.size() >= MinPayloadSize (128)`. The reject is 33 bytes, so it is NOT written. EV_WRITE is not enabled either: `try_write` disabled it when the buffer emptied (peer_io.rs:1334-1370).
4. The only thing that writes it is the peer manager's `bandwidth_timer_`. It repeats every `BandwidthTimerPeriod = 500 ms` (peer_mgr.rs:3540, 3642). `bandwidth_pulse` calls `top_bandwidth_.allocate`, which calls `flush_outgoing_protocol_msgs` and `set_enabled(TR_UP, ...)` for every peer io (bandwidth.rs:969-1010).
5. The failing output matches this exactly. `sent.last()` is our LTEP handshake, 141 bytes (`[0,0,0,141,20,0,...]`). That is above 128, so it was flushed at once. The 33-byte reject never left the outbuf.
6. The race: P is when the post step runs, and φ = (next pulse time) − P, which lies in (0, 500] ms. The probe is queued at about P + r + 500 + s, where r is the wake-up latency of `prx` and s is the sleep overshoot. The test fails when the pulse runs after the probe. That needs φ near 500 (a pulse fired just before P) and pulse lateness L > r + s. The rate per exposure is about (L − r − s)/500, so a few tenths of a percent under load. The host load average was 18-20 when the loop started (hang-C77r3-rw10-rw13a.log.load).
7. Exposures per run of the filter: three post steps leave a message under 128 bytes. They are this test (reject), `rw13a_send_ut_metadata_request_and_reject_bytes` first half (33-byte request) and `rw13a_send_ut_pex_bytes` (8-byte ut_pex). That makes 180 exposures in r3 and about 270 in r1. One failure in 450 is consistent with this rate, and so is 0/90 in r1 (Poisson). A rerun of the test alone 30/30 is the expected result and carries no information.
8. The 900 ms pre-wait is safe: it spans at least one full pulse, and the messages it waits for are large (handshake 141 bytes, data message over 844 bytes) or are flushed by the first EV_WRITE (bitfield).

## Where the bridge sits

- On the path: both `flush_outbuf_trigger_` and `bandwidth_timer_` are EvTimers. On C61 they run through the Bridge's single libevent timer event (timer_ev.rs `arm`/`fire`/`rearm_timer_event`). On port each is its own libevent timer.
- Not on the path: peer socket read/write events are still direct libevent events (peer_io.rs is unchanged between 85de65ce and 8eb6f6d2). The work queue behind `run_in_session_thread` is still `event_active` on its own event (session_thread.rs is unchanged).
- Possible effect of the bridge: the pulse lateness L. For example, `rearm_timer_event` computes the timeval from `Instant::now()`, while libevent adds it to its cached time. A wake-up more than 1 ms early runs nothing, re-arms, and costs one more loop turn, and a probe that arrives in that gap runs first. C69/D-7500 measured the lateness histogram on head as matching base. So the bridge can shift the rate by about a millisecond's share of the phase window. It is not the cause.

## The old no-result hang (ci-C61r-hung1.log)

This mechanism cannot explain it. The race ends in an `EXPECT_EQ` failure about 3.6 s in. Every wait in `bug04_feed_with` is bounded (`recv_timeout(test_deadline(10 s))`, fixed sleeps), and nothing on the path blocks. In run 50 the teardown after the failure finished normally (the result line was printed, 59.70 s). The hang is still most likely the teardown class noted in RW-31-gonogo.md §5 (a SessionTest whose shutdown outlives 5 s; BUG-82 lock held across the join). The only link is that both events happened in the same test.

## Proposed experiment (discriminating)

The natural rate is a few tenths of a percent per exposure. An unmodified A/B (port vs C61, alternating) would need thousands of runs to separate rates, so it is impractical. Instead:

1. **Forced window, both builds.** Build a test-only variant that sets l.319 to `sleep(450 ms)`. Expected failure rate is about 50/500 = 10% per exposure on BOTH builds. Run N = 40 serial runs of `rw10 rw13a` on each build, alternating port 85de65ce and C61 8eb6f6d2 in one container under the same load: 120 exposures per build, about 12 failures expected per build. If both show failures at a similar rate, with the same three tests and the same "small message missing" signature, (A) is confirmed. If failures appear only on C61, or the C61 rate is far higher (for example at least 3 times port's, with at least 10 failures on C61), treat it as (B).
2. **Logging that shows the wait.** In the same variant, add a test-only `eprintln!` with `Instant` timestamps: (a) at the post step (P), (b) at entry of `tr_peerMgr::bandwidth_pulse`, (c) in the probe closure (drop time D), and optionally `RUST_LOG`/trace for `try_write` (peer_io "ready for writing"). For each exposure, compute margin = D − (first pulse ≥ P) and lateness L = pulse − scheduled time. Prediction: failures exactly when the margin is below 0. The L distributions on port and C61 should agree within about 1 ms (a cross-check of C69's histogram).
3. Optional: 60 unmodified runs on port 85de65ce alongside. A failure there settles it directly. Zero failures proves nothing at this rate, and must not be read as "port is clean".

## Fix (A): test only, assertions unchanged

In `bug04_feed_with`, replace the fixed `sleep(500 ms)` after the post step with an event-based wait for the post step's bytes on our end of the socket, bounded by the HK-22 helper:

- After `write_all(wire)`, set `ours` non-blocking. Keep an accumulating `out: Vec<u8>` and a `drain()` that reads `ours` until WouldBlock.
- After the 900 ms sleep, call `drain()` and record `before = out.len()`.
- After `prx`: `ASSERT_TRUE!(waitFor(&mut || { drain(); out.len() > before }, milliseconds(2000)))`. `waitFor` already scales by `TR_TEST_DEADLINE_SCALE` (test_fixtures.rs:174). All three callers' post steps emit at least one message, so the predicate is exact. It also covers the 500 ms pulse that the small-message path depends on, and is not a time guess.
- Keep the probe and drop. Append the final drain after the drop to `out` and return it as before. The returned stream and all EXPECTs are unchanged.

If a minimal edit is preferred: `sleep(test_deadline(1100 ms))` (two pulse periods plus margin). That narrows the race but is still time-based. Not recommended under D-690.

No product change is indicated. The 128-byte flush threshold and the 500 ms pulse are upstream's design (issue 7307), the same in C++.
