# COORD 101 handover (track B, cell B101 = RS-05 + RW-19c S0-S3 + BUG-96), 2026-11-22

Written early on the OWNER's order (context limit). NOT LANDED. A finding blocks the landing (see "Finding"); a fresh COORD diagnoses it and lands.

## State
- Code head: branch B101 9cfddafc (worktree target/wt/B101), stacked on `port` fc1681f2 (A98 landed; code dadc8199). `port` is now 34b6d4e3 (A98 code + records). Track A's A91 is code-complete and stacks on 9cfddafc (OWNER told).
- Contents: RS-05 groups G1-G5 (done with rests, D-10700..D-10702, D-10706), RW-19c S0-S3 (D-10703..D-10706), BUG-96 (D-10704, D-10705), the tr_sessionClose `# Safety` text fix. Rules and records: target/sched/b101-worker-rules.md, b101-gate-brief.md; in-flight lines target/sched/inflight-B.txt (COORD 101 block).
- Unsafe on 9cfddafc: 1970 = production 1145 + tests 825 (port 1160 + 788). Booking (D-10706, OWNER accepted): RS-05 session.rs -10 measured = 10 merges, booked 0 (docs/audit/batches/B101/RS-05-unsafe-booking.md; one widened block split back in 48f4172e); RW-19c S1 -2, S2 -2, S3 -1 booked -5 (S3 as removal, Q4); BUG-96 0; tests +37 (rw19c_regress +32, dht_test +5). Cell: booked -5, measured -15.
- Heavy slots: heavyB4 released. heavyB5 is HELD by runner 101-GB (agent a9a911c46596ba322), still running. gdc.lock not held at writing time.
- Untracked in target/wt/B101: ci-logs/rw19c-S-M*.log (101-C1's S1-S3 mutation logs): commit them on B101 (explicit paths) before the landing.

## Gate runs
| run | head | result | log / rc | runner |
|---|---|---|---|---|
| G0 (gate 1) | ea48bceb | rc 1: fmt failed (rw19c_regress.rs, 22 hunks); devcheck 9 c-anchor (tag form) | B101g 0a81389c: ci-logs/ci-B101g.log/.rc, devcheck-B101g.log | 101-GA |
| pre-checks (gate 2) | 48f4172e | fmt 0, devcheck 0; count-unsafe rc 1 MISSING SAFETY rw19c_regress.rs:125, :212 | B101g3 8bafbc0e | 101-GA2 |
| pre-checks + G0 (gate 3) | 9cfddafc | fmt 0, devcheck 0, count-unsafe 0 (1970 = 1145 + 825); G0 rc 0, CI PASSED, 2266/0/12 (A98 2252/0/12; +12 rw19c, +2 BUG-96) | B101g3 13efbdd1: ci-logs/ci-B101g3.log/.rc, test-names | 101-GA3 (OWNER relayed; the COORD has NOT yet read the .rc files: the successor reads them and greps "CI PASSED") |
| full ASan (gate 3) | 9cfddafc | rc 123, 212 groups; one failure (Finding) | B101g3 13efbdd1: ci-logs/asan-B101g3-full.log/.rc, load ci-logs/B101g3-load.txt | 101-GA3 |
| GRPC, GS 52, hang loops 60+30, GDC smoke (arm64, image swb-gdc) | ea48bceb | IN PROGRESS at writing | worktree target/wt/B101-gate2, branch B101g2; logs ci-logs/grpc-B101g*, gs-B101g-summary.log, hang-B101g.log, gdc-B101g.log, GATE2.md | 101-GB (a9a911c46596ba322); its report comes to the COORD; it releases nothing: the COORD rmdirs heavyB5 after it ends |

OWNER conditions for keeping GB's ea48bceb results (D-10706): `git diff ea48bceb 9cfddafc -- crates scripts tools vendor Cargo.toml Cargo.lock` is only (a) rustfmt of rw19c_regress.rs (shown byte-identical by 101-GA2, B101g3 8bafbc0e GATE.md), (b) comment-only lines: the `[deviation: id]` tag forms (shown) and the two moved `// SAFETY:` lines of 9cfddafc (101-GA3 to show, check GATE.md), (c) the one `let p = path();` split at session.rs ~6614 (shown; p lives past the last use). Anything else: GB re-runs.

## Finding (blocks landing; OWNER: a pass on re-run is a finding, cause must be shown)
- Full ASan on 9cfddafc: tests::rw31d_access `a48_ip_whitelist_matches_ipv4_mapped_peer` failed 1 of 51 ("expected one response, got 0", rw31d_common.rs:172); the group passed when re-run alone. Log lines and load at the time: ci-logs/asan-B101g3-full.log and B101g3-load.txt on B101g3 13efbdd1 (gate 3 started at load about 19-21; the 1-minute load was 19.64 at 04:20). B101 touches no rpc_server/rw31d file; candidate causes to check: load/timing in the rw31d harness (port/peer timing, IPv4-mapped connect) vs a session.rs change on the RPC path (RS-05 G2 script/getter, G4 callback slots, RW-19c S1-S3). Use escalation: sonnet diagnosis, then think-only opus with 20 ranked options.

## Landing (after the finding is closed and GB is clean, no further OWNER signal needed)
1. Commit the untracked rw19c-S-M*.log on B101 and the gate records: cherry-pick the gate-record commits of B101g, B101g2, B101g3 (logs + docs only) onto B101; merge GATE.md/GATE2.md; record the finding and its cause.
2. Landing worker, in its own worktree: `git rebase --onto port fc1681f2 B101` (port = 34b6d4e3 or later; record-only conflicts keep both sides, check duplicate D-/DEV ids); check `git diff 9cfddafc HEAD -- crates scripts tools vendor Cargo.toml Cargo.lock` equals `git diff fc1681f2 port -- <same paths>` (port's own code moves only; if port moved by code, D-642: G0 re-run); `git log port..HEAD -i --grep=co-authored-by --format=%h` empty; fmt, devcheck, count-unsafe pass; then `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`, `git -C /Users/amartins/Desktop/1um/rusty-transmission merge --ff-only <head>` (on its own), `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`.
3. Tell the OWNER the landed commit with the gate figures. Then clean up (D-665) and write the final handover on `port` under the lock.

## Done
- RS-05: G1 Field__MemberPtr macros + stats Default; G2 TrScript enum + ScriptSlot shadows (transmission.rs 999-1013 OWNER grant); G3 tr_direction match, single-Ordering queue sort, filter+binary_search, read_limit/load helpers; G4 callback pairs as Copy slots `Option<(fn, *mut c_void)>` (take/restore and Rc forms rejected, D-10701); G5 make_subdir + session_test cleanups. Opus review ACCEPT WITH CHANGES applied. DEV session.556-559, .615, stats.003, transmission.001.
- RW-19c: design r2 (docs/audit/batches/B101/RW-19c-design.md; review 1 applied); S0 12 goldens, 23/23 mutations; S1 announcer torrents__2 reads + set_global_address(&self) (DEV session.559, session.101 withdrawn), S2 per-call queue mediator (DEV session.615), S3 tr_web::fetch(&self) (DEV web.612); opus code review applied. OWNER rulings Q1-Q8 in D-10704.
- BUG-96: tr_dht.rs 892/996 pass `self` (upstream `this`); dht_test.rs 2 tests, Miri SB fail before/pass after, TB clean both; Miri needs a temporary `if cfg!(miri) { return; }` at the top of get_nodes_from_name (tr_dht.rs ~1425, track C makes it permanent and adds the tests to scripts/miri.sh, OWNER). `tr_dht_impl::self_` write-only: DC candidate (dead-code-removal-log.md).

## Next / rests
- RS-05 rests (home: cell after RW-31f lands, with BUG-95; (1), (2), (5) may return if A91 freezes first): (1) non-Option subsystems (ctor 8431-8520 at 520bd0f3 incl. C's 8494; torrent.rs, announcer.rs); (2) user agent session.rs 4355-4357 (WebMediator); (3) RPC callback pair (daemon.rs:827); (4) BoundSocket pair (4525-4591); (5) tr_direction as real enum (transmission.rs:739). No-home rests (D-10702): select_nth (ties), `*_c_` shadows consolidated not removed, session_test round-trip helper (D-685), sentinel line, stats loop, ScriptSlot; closure storage of the callback slots (needs session-thread setters or a lock).
- RW-19c wave 2 (cell after RW-31f lands; S4 also after A91 R3): S4 web owns its mediator (web.rs 209-221, 701-703, 733; session.rs wrapper insert; 24 test lines web_test/bug40/bug54/uns06b + show.rs 639/641, Q3), S5 tr_lpd owns its mediator (tr_lpd.rs 546-552, 628-652, 1353), S6 records; the tr_udp_core `session()` reader trace (Q1 open item); the `session_mut` item track A adds (OWNER: ask track A for its text).
- Booking note: D-10706 (RS-05 0, cell -5 booked / -15 measured).

## Keep (do not remove before landing)
Worktrees target/wt/B101, B101-gate2 (GB running), B101-gate3; branches B101, B101g, B101g2, B101g3. Removable after landing (one command each, ids in the final handover): worktrees B101-b96, B101-D, B101-g1, B101-g3, B101-gate; branches B101-b96 5678b2e5, B101-D 25cb1c13, B101-g1 fad67791, B101-g3 1db6ce48, B101-r3 9984b288, B101g 0a81389c, B101g2, B101g3, B101. Docker: swb only (GB's compose project and image swb-gdc:arm64 if left). Disk 72 GiB free at writing (84 at cell start).

## Slips (no effect on results)
101-G2 typed a `for` loop for baselines; 101-G4c a `while kill -0` loop; 101-GA a read-only `for` loop. COORD: briefed 101-G4c with DEV ids that collided (corrected by message); the first gate started without the pre-checks on the integrated head (OWNER finding, D-10706).
