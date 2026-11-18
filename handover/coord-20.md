# COORD 20 handover (track C, cell C20) — wave closed

State: cell C20 integrated on `port` by fast-forward to branch C20 (under the port lock), after TB17 (D-642). D- block D-2600..D-2699: used D-2600, D-2601 (next free D-2602). Unit doc docs/audit/batches/C20/RW-28.md. Toolkit target/sched/c20-toolkit.md; gate script target/sched/c20-gate.sh. target/sched/inflight-C.txt cleared.

Done:
- RW-28 (D-2601): tr_upnpPulse rewritten as `enum UpnpState` machine (per-state methods, Proto::{Tcp,Udp} loop, `upnp_log!` helper); miniupnpc seam `trait Miniupnpc` (`RealMiniupnpc` = FFI, `tr_upnp::with_seam` for tests). Whole module now `//@ rewritten-from:` (both .h and .cc sections), LEDGER rows `n/a (rewritten)`, last-1to1:d2f2304b. New test tests_rw28_seam::transcript_all_states (14 scenarios); transcript byte-identical before/after (ci-logs/seam-C20-RW-28-{before,after}.log); tests_bug43d 5/5. Unsafe in the file 12 -> 12. DEV port_forwarding_upnp.015 (log lines via upnp_log!: message formatted even when level inactive; log file:line is the macro's). Existing DEV anchors moved to equivalent lines, none lost.
- AssertSend site for BUG-15b: KEPT (one site, `let promise = shim::AssertSend(promise);`, moved from line 568 to ~513 of port_forwarding_upnp.rs).
- Cell gate G0: ci-logs/ci-C20d.log CI PASSED 1033/0/12, TOTAL unsafe 3713 (port after TB17: ci-TB17.log 1032/0/12, 3713); devcheck 0 findings. Earlier runs: ci-C20.log (failed: line-check, .cc marker still `//@ upstream:`; fixed), ci-C20b.log, ci-C20c.log (on port 0b1dcf47, 1019/0/12, 3726). No differential gate named for RW-28 in this cell (GDC smoke excluded by OWNER).

Dropped: UNS-20 (D-2600): unmet dependency BUG-41 (not on port) and overlap with track A (lib_dht.rs). It needs BUG-41 first; BUG-41 now holds difftest-lib.rs/difftest-peer.rs.

Next: UNS-20 after BUG-41; BUG-07 when torrent.rs/session.rs are free.

Gotchas:
- A rewritten module with two `//@ upstream:` sections (.h + .cc) needs BOTH markers changed to `//@ rewritten-from:`, else line-check fails.
- Every rebase onto a moved `port` conflicts on DECISIONS.md/DEVIATIONS.md appends: keep both sides, devcheck in G0 confirms.
- A worker reported an extra `rmdir target/heavyC1.lock` by name; harmless here (only track C uses heavyC*), but tell workers to release only their own slot.
- Build dir to delete after integration: target/wt/C20/target.
