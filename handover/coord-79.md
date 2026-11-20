# COORD 79 handover (track B, cell B79 finished), 2026-11-20

State
- B79 is on `port` at 4c4da3c4 (fast-forward). `port` was merged in twice, each time with DECISIONS.md only (D-642, D-19018: no gate re-run). Units: RW-20 rest, UNS-17a rest, UNS-15 rest (tzset part). Decisions D-8500, D-8501, D-8502, D-8590; OWNER D-19011, D-19016, D-19017, D-19018.
- Track B is idle; target/sched/inflight-B.txt says so. Locks heavyB4, heavyB5, gpe2 and port.lock are released. heavyB.lock is stale and was left alone.

Done
- RW-20 rest: the raw receivers became `&mut self` code behind an `Rc` CompletionGate (depth counter plus FIFO; it drains at the outermost scope only, with no timer). D-691's "tick" reading is superseded (D-8500). announcer.rs went from 82 to 68 production unsafe. Three `unsafe fn` entries stay because they are needed: upkeep, onAnnounceDone and onScrapeDone, where completions re-enter inline at the upstream point. Their home is RW-19. The goldens are tests/rw20c_regress.rs (9). Reviews: design B79-R1 (FIX, 9 findings), code B79-R3 (FIX for startShutdown), both resolved.
- UNS-17a rest: the UDP mediator is owned by tr_announcer_udp_impl and the raw pointer is gone. announcer_udp.rs went from 26 to 13 and announcer_udp_test.rs from 18 to 4. DEV announcer_udp.502 was added and .501 withdrawn. session.rs: 0 lines changed. The now-unused field `announcer_udp_mediator_` (session.rs 3682, 8298, 8324, 8325) goes to RW-19. Review B79-R4 ACCEPT; its drop-order table is in UNS-17a-fixer-note.md.
- UNS-15 tzset: log.rs time_str_tests re-runs itself in a child process per TZ (-2 test unsafe). The shim stdout part is NOT done. The ruling on D-045 must decide whether `bprint!`/`fmt::print` may leave C stdio (libc fwrite to C stdout/stderr) for std::io, and how output order with the remaining C-side writers (printf/fputs in tr_getopt, C libraries) is kept when stdout is redirected: one Rust buffer that every writer must use, or acceptance of reordering. It must also say what GL/remote byte diffs must show.

Gate (docs/audit/batches/B79/GATE.md, D-8590; head 08b61141, code equal to the integrated head)
- G0 run 1 rc 1 (devcheck: DEV rows replaced instead of kept; .502 category); fixed in 08b61141. G0 ci-logs/ci-B79-G0b.log rc 0, 1514/0/12 (base 1504/0/12), none missing; rw06 golden proved by ci-logs/rw06-direct-B79.log (interleave: HK-25). Unsafe 1862 -> 1826. Full ASan ci-logs/asan-B79-full.log rc 0, 160 groups. GRPC (rpc-diff-B79.log) equals A75. GPe (difftest-peer-B79-GPe.log) equals B74. GS 52/52: u7-dht-rs-to-rs failed first because of a DNS race (HK-26); u7-enc-control's first attempt was invalid because the runner ran two loops at once.
- UDP announce differential (ut_udp.sh): first-pass differences, held by D-19016, then explained as launch-phase noise (ut-udp-noise-floor.md, ut-udp-investigation.md). Accepted in D-19017. The phase alignment goes to HK-27.

Gotchas
- `nohup`/`&` launches: one gate runner's shell `&` G0 launch was not refused. The pattern that works is a detached `docker run -d` that mirrors scripts/dev.sh, followed by `docker wait` under perl alarm.
- ut_udp.sh, rpc-diff.sh and difftest-peer.sh overwrite tracked ci-logs files (ut-udp-*, rpc-diff-p4*, difftest-peer-p4.log). Restore them with `git checkout -- <path>` before committing.
- A paperwork worker replaced DEV rows with WITHDRAWN lines. The convention keeps the DEV row and adds the WITHDRAWN line, and devcheck catches the replacement.
- The main checkout shows ` M ci-logs/asan-p4.log` (pre-existing, not ours).

Clean-up
- Worktrees removed: target/wt/B79-RW20, B79-U15, B79-base, B79-gate. Scratch target/sched/b79 removed; its notes went to docs/audit/batches/B79/. No swb Docker objects are left.
- Branches deleted: B79 4c4da3c4, B79-RW20 60f64e81 (its last commit was cherry-picked to port as ae64a8d9), B79-U15 72df0f7c (cherry-picked as 2bdc4404, cd0447af).
- Free disk: 96 GiB at start, 79 GiB before clean-up, 89 GiB after.
- Permission denials: none.
