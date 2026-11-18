# COORD 28 handover (track A, planning only, 2026-11-18)

## State
`handover/schedule-2.md` written (168 lines) and committed on `port` with this file. No source, script or record changes; no D- entry used (block D-3400..D-3499 untouched). No cargo, no docker. inflight-A.txt not changed (nothing in flight on track A).

## Done
- Status of all 182 units: done 79, partial 4 (BUG-10, 38, 43b, 50b), in flight 6 (BUG-31 on B; BUG-15a, 40, 54, 07, UNS-13c on C), open 93.
- Open/partial units with unmet deps, files, width, size; owed items (evidence, Miri-only, no-GR, deferred hunks, exceptions, permission-denied, leftovers); cells for steps 1-21 and batch completion points.
- Worker extractions (haiku): target/sched/s2-ho-{1,2,3}.tsv (handovers + unit docs), s2-dec-{1,2}.tsv (DECISIONS D-614..end), s2-units.tsv (182 units: files, depends). Worker helper scripts s2-parse.py, s2-build.py, s2-write.py left there.

## Resolved disagreements (sources vs. code)
- BUG-46: HK-10 doc says "not integrated"; git log port has 7 BUG-46 commits (B04a, D-627): done.
- BUG-42 deferred hunks (peer_mgr.rs:2734, session.rs update_addr_raw): both present on port: done.
- BUG-16a GM: run in HK-14 (D-2202, gm-C16-HK-14-*): closed. BUG-39 B18/move_test-201: D-1651. BUG-65 racy test patch: applied in C16. BUG-28 A07-B4: fixed (DEV resume.502).
- BUG-43b: announcer_udp.rs `sendto` still takes `*const u8` on port (line 742): open, unassigned; scheduled with BUG-24.
- BUG-10: closed by D-644 but its doc leaves verify_state_ on the worker thread: counted partial, folded into BUG-12.

## Next
- Track A step 1 (schedule-2 §4a): owed-evidence cell (scripts/docker only) plus the checkpoint docker-ci once C26 lands; step 2 UNS-20 (filler, OWNER ruling under D-619).
- OWNER rulings needed: fillers marked F; the hand-over hunks named in §4; whether to delete closed-cell build dirs (C18Rb, TB13-BUG-19, TB13-BUG-62, TB15, TB15-BUG-14, TB15-BUG-63).

## Gotchas
- UNS/RW steps (§4b) are coarse: rpcimpl.rs, peer_mgr.rs, torrent.rs, session.rs and ip_cache.rs are shared by most UNS units; every cell must publish its list and run cargo check first.
- s2-units.tsv copies file lists from COORD 2's old tsv rows (not re-verified against the plan); UNS-04's real list is in schedule.md §1 (`.get()` sites), not the tsv.
- PLAN.md §7 does not list BUG-62 in a batch (treated as a B03 follow-up).
