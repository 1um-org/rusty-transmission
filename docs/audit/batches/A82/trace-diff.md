# A82 RW-15e trace-log diff (82-T2, D-8892)

Result: EQUAL within noise. No finding. Base a068a96f vs head a37ec209, trace level on, rw15a..rw15d (common) and the peer_mgr filter.
rw15e (head only) was run and is shown separately. The branch A82-RW15e and its worktree were not touched; the edit below lived only in two
scratch detached worktrees (target/wt/A82-tbase, target/wt/A82-thead), was never committed, and the worktrees were removed.

## Method
- Throwaway test-only edit, identical on both sides (fixture default verbose, which turns the log queue off so lines go to stderr, and
  message-level TRACE instead of DEBUG):

```diff
diff --git a/crates/libtransmission/src/tests/test_fixtures.rs b/crates/libtransmission/src/tests/test_fixtures.rs
index 1788cacf..727bea28 100644
--- a/crates/libtransmission/src/tests/test_fixtures.rs
+++ b/crates/libtransmission/src/tests/test_fixtures.rs
@@ -633,7 +633,7 @@ pub struct SandboxedTest {
 }
 impl Fixture for SandboxedTest {
     fn __new() -> Self {
-        SandboxedTest { base: TransmissionTest::__new(), verbose_: false, sandbox_: Sandbox::new() }
+        SandboxedTest { base: TransmissionTest::__new(), verbose_: true, sandbox_: Sandbox::new() }
     }
     fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
     fn SetUp(&mut self) { self.base.SetUp() }
@@ -1043,7 +1043,7 @@ impl SessionTest {
 //|         settings_map.try_emplace(TR_KEY_dht_enabled, false);
         settings_map.try_emplace(TR_KEY_dht_enabled as tr_quark, false);
 //|         settings_map.try_emplace(TR_KEY_message_level, verbose_ ? TR_LOG_DEBUG : TR_LOG_ERROR);
-        settings_map.try_emplace(TR_KEY_message_level as tr_quark, (if self.base.verbose_ { TR_LOG_DEBUG } else { TR_LOG_ERROR }).0 as i64);
+        settings_map.try_emplace(TR_KEY_message_level as tr_quark, (if self.base.verbose_ { TR_LOG_TRACE } else { TR_LOG_ERROR }).0 as i64);
 //|     }
     }
 }
```
- `scripts/dev.sh cargo test -p libtransmission --lib <filter> -- --test-threads=1 --nocapture`, filters `rw15` and `peer_mgr`, twice per side
  (all 8 runs rc 0; rw15: base 15 tests, head 20 = 15 + 5 rw15e; peer_mgr: 43 tests both sides). One run per cargo invocation, built once per side.
- Normalized: timestamps, file line numbers (differ between sides), addresses/ports, pointers, peer ids, tmp dirs, hex ids. Lines are split per test
  by the harness "test X ..." headers. Lines kept: bandwidth (round-robin, "peer #i used N bytes"), peer_mgr/swarm decision lines (peer msgs
  choke/unchoke, sending 'unchoke', ut_pex and "pex: old/new peer count", purging peer, removing bad peer, peerIo destructor, unreachable,
  marking/banned/peerIo not created). Anything not matching a complete known line (rare write-interleaved fragments) is dropped and counted as a fragment.
- Files in ci-logs/: trace-A82-raw-{base,head}-{rw15,peer_mgr}-run{1,2}.log (+ .rc), trace-A82-extract-*.log (normalized decision lines per test),
  trace-A82-compare.log (full comparison output), trace-A82-throwaway.diff, trace-A82-norm.py and trace-A82-cmp.py (the scripts).

## Counts (rw15a..rw15d common tests, run 1)
- Decision-related lines: base 68, head 68 (run 2: base 69, head 68). Bandwidth lines (timer driven): base 2692, head 2680 (wall-clock dependent).
- Categories seen (equal on both sides): got Choke/Unchoke and the peer messages, sending 'unchoke', ut_pex and "pex: old/new peer count",
  purging peer ... is_disconnecting_, removing bad peer, peerIo destructor, ip_cache "Network is unreachable" (environment), round-robin and "used N bytes".
- peer_mgr filter: 43 tests, 0 trace lines in 42 (PeerMgrWishlist tests, pure), 1 decision line in a11_bug02 test; identical base vs head.
- rw15e (head only, run 1 / run 2): decision lines bandwidth_done_signal 6/4, upkeep_list_order 5/7, rechoke_seed_limit 9/3, rechoke_interleave 7/11,
  reconnect_close 7/9; same-side run-to-run variation as below. No base counterpart exists (the tests are new), so there is nothing to diff them against.

## Noise (run 1 vs run 2 on one side)
- Per test the lines shift between neighbouring tests (a peer's teardown lines print after the next test header: purge/pex/destructor lines
  moved between rw15d_got_port_duplicate and rw15d_pulse_timeout in head run 2; same kind of shift on base). So a per-test diff is not meaningful;
  the comparison is on the stream of the common tests concatenated in run order.
- Stream, run 1 vs run 2: head ordered-equal; base differs only by one extra "in tr_peerIo destructor" line (21 vs 20; drop timing of a peer io).
- Bandwidth line counts vary by a few lines (timer driven, 788..792 per direction).

## Result (stream, decision lines)
- base1 vs head1 and base1 vs head2: category counts equal; ordered sequences equal after removing the destructor lines. base2 vs head2:
  only the base-side extra destructor line (noise, base's own run 1 vs run 2 shows the same).
- Without destructor lines, all four runs give the same ordered decision sequence. No difference beyond noise: no FINDING.
- The set of bandwidth line classes is the same on both sides in every test.

## What this does NOT cover (stated plainly)
- rechoke_pulse and PEX handling have no trace statement of their own (82-T). The "got Choke/Unchoke" and "sending 'unchoke'" lines above
  are peer-message traces, not rechoke decisions; the "pex:" lines are the peer-side ut_pex receive, not the manager's PEX send decision.
- The reconnect decisions "marking peer unreachable", "banned peer tried to reconnect", "peerIo not created" never fired in these tests, so no
  equality evidence exists for them from this comparison. "purging peer" and "removing bad peer" fired and match.
- For rechoke order, reconnect close order, bandwidth upkeep order and the pex/seed-limit pulse order the evidence is the golden tests
  rw15e (pinning pulse side-effect order), which pass on base and head, not this trace diff. Do not read this note as proof for those.
