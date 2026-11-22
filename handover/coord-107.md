# COORD 107 handover (track A, cell A106), 2026-11-22

Handed over at the wave end, on context, as the OWNER asked. The cell is NOT GATED and NOT LANDED. The successor works on cell branch `A106` (worktree target/wt/A106; use `refs/heads/A106`, because the bare name is ambiguous).
Running notes, every report in one line each: target/sched/a107-notes.txt (untracked; read it first). Worker rules: target/sched/a106-worker-rules.md. In-flight: target/sched/inflight-A.txt, COORD 107 block. My decision range was D-11300..D-11399, and NO D-113xx line is written yet (see "Owed D-lines").
No worker is running. No heavy slot is held. Free disk is 30 GiB (39 after the first clean-up, 33 at the start).

## Base and chain (unchanged)
- Base: C100-R 15212a09. C100 changes only test files before it lands (HK-38/41/42/43: rw31f test files, the test modules of tr_lpd.rs (~1579) and tr_udp.rs, dht_test.rs under cfg(miri), possibly a Miri skip or allow-list entry). No hunk in session_thread.rs.
- Then the test cell (COORD 103) lands. We rebase onto its gated commit when the OWNER names it.
- Until that rebase: no edit to existing tests/ files or *_test.rs files written before this cell, shim/gtest.rs, scripts/miri.sh or scripts/docker-ci.sh. This cell's own new test files were never locked (OWNER).

## On A106 now (9c3be6bc)
- RS-01 production, BUG-97 (+ records), BUG-99 (+ review fixes, records), BUG-95 (+ ip_cache SAFETY reword, DEV timer.002, PLAN), RW-19c W0 goldens, RW-19c wave 2 S5/S4/R/U (+ S45b fixes, tr_lpd:559 and the bug99_web_fetch_regress 41/45 lines under OWNER D-647 grants), review and design docs, RS-18/RS-19/BUG-105/BUG-106 PLAN entries, RPC size-limit check (by design; UB-rpc_server-002).
- Integration checks: I1 (d0e7acab) and I2 (d55e5221) logs docs/audit/batches/A106/I1-*.log and I2-*.log. fmt 0, line-check 0, devcheck 0. Unsafe count 2322 total (2368 SAFETY lines). All listed tests pass with the locked-line patches applied.

## Side branches waiting to come onto A106 (all reviewed unless noted; integrate in this order)
1. BUG-98 `A106-C98` ac286aa4 (base a8fd45cd = BUG-95 head; rebase over A106).
   - Code: fix 76e315b3; S3 `dying_` 6adb691a; S4 7f2bf90e; bug95_regress.rs:92 pin a1c38472 (own file, committed directly).
   - Records: DEV timer_ev.010-.014 + CORRECTION .006, UB-timer_ev-001, PLAN entry.
   - Evidence: C98e-*.log and C98f-*.log (S3/S4 base-fail, head pass, Miri SB+TB clean on 6 tests, prod 2304 / tests +2).
   - Reviews: RC98 2260b302 and re-review 0a9f40d7 (A106-RC98), all items applied.
   - Known conflict: a one-line session.rs SAFETY edit (~8151) against A106-C102. DEVIATIONS/UPSTREAM/tests/mod.rs need keep-both.
2. BUG-101, BUG-102 (+F-102a, closed flag, LoadTorrents refusal) and BUG-100: branch `A106-C100` c637cc2f. It already contains d55e5221 plus every C102 commit (A106-C102 ee15cb2e) plus BUG-100, so integrate this branch, not C102 separately.
   - BUG-101/102/F-102a: evidence green (C102-*.log, C102e-*.log). Reviews: RC102 82bb0e80, RX102 d566503b, RA102 58d90a23 (addendum), all applied.
   - BUG-102 class is called CLOSED (rests on T6, T7, T8, M1, M2 and the waiter list).
   - BUG-100 is UNBUILT. Run plan: handover/worker-107-C100.md (on A106-C100): build, base-fail/head-pass (T0 fails, T3 aborts, T1/T2 pass by design, mutation C100-M1.patch must fail T2), fmt, line-check, modules, a 20-run repeat (c100-repeat.sh), ASan, and the Miri model BUG-100-miri-model.rs (SB + MIRI_TREE=1; "written, not run" until then).
   - BUG-100 still owes an opus code review and a cross-thread drop review once it is built.
   - Unsafe: production 0, tests +18.
   - T2 was redesigned (test timer on the session's event base), because the closed flag now refuses queued work. The OWNER accepted it; it needs a D-line.
3. RW-19d `A106-C19d` 18a879c2 (base d55e5221).
   - Production +6 (tr_utp +3, session +2, rpcimpl +1), tests +13. S4 contract closed.
   - Review RC19d a922ed89: ACCEPT WITH CHANGES. Not yet applied:
     - MUST 1: record the M5 rest in both directions with all lines (PLAN RW-19d "Rests" + DEV session.625). This is now BUG-106.
     - MUST 2: the S4 contract sentence session.rs:681-683 and CORRECTION session.620 still call BUG-100 open. Whichever of RW-19d and A106-C100 lands second rewrites them.
     - SHOULD: SAFETY overclaims at session.rs:5648 and 7305; the N1 test takes an unlocked `&mut` while clamp runs (rw19d_regress.rs:122); unbounded `&'a mut` at session.rs:7184; the contract wrongly lists tr_torrent::init (session.rs:677); the lock before allowsUTP at tr_utp.rs:296-297 (that one becomes BUG-106's first candidate).
   - Locked line session_test.rs:985 is in RW-19d-locked-lines.patch/.txt.
4. BUG-103 `A106-C103` f4d49008 (on top of 18a879c2).
   - Lock around the torrents_ reads in the queue and save timers (+ two by-id lookups around tr_torrentStartNow). Production 0, tests +4.
   - Evidence C103-*.log (ASan UAF on base, head pass, 20/20 repeat, modules). DEV session.627, UB-session-555 (port has up to 553, C102 holds 554).
   - NOT REVIEWED: it owes an opus code review.
   - Residual unlocked readers named in the note: onAdvertisedPeerPortChanged (~5814), close-path get_all/to_file (~6457/6464). Ask the OWNER whether they are in BUG-103 or a number.
   - It appended `pub mod bug103_regress;` to tests/mod.rs (one appended line, allowed).
- DEV id allocation (session.*): 617 BUG-99, 618 BUG-100, 619 BUG-101, 620 S4, 621 BUG-102, 622 F-102a, 623-625 RW-19d, 626 LoadTorrents refusal, 627 BUG-103. Re-check for duplicates after every integration (devcheck plus grep).

## Open work (in this cell, before the gate)
- BUG-106 (OWNER, D-ruling pending in DECISIONS): the session thread holds a protected `&tr_session` without the lock (tr_utp.rs:297, net.rs:1777/2047, session.rs:3723/7823) while the daemon's watch-dir add writes session fields under the lock (session.rs:8337, 8341, 7188/7204; torrent.rs:5173, 4990, 5001, 5030, 5051). Lines at 18a879c2. PLAN entry is on A106 9c3be6bc. Start with an opus design note covering:
  - every reader/writer pair with lines; for each pair, whether the same field is read and written ("a byte-level race", in those words) or only the whole-object borrow overlaps;
  - the form per pair (lock taken, or a narrower borrow) with the unsafe count and the lock-order argument;
  - upstream's form for each reader;
  - Miri model M5 failing on base and passing on the fix under SB and TB;
  - a container test where a byte-level race exists.
  Then a separate opus review. First candidate: the lock before allowsUTP (tr_utp.rs:296-297, 0 unsafe). It sits on top of RW-19d + BUG-103.
- Panicking-callback finding (OWNER: verify first). timer_ev.rs:360-373 leaves `running_alive_` dangling if a timer callback panics; EvTimer::drop (timer_ev.rs:415-426) writes through it. Verify with a test (panicking callback, then the drop, under ASan or Miri). Say how the loop handles a callback panic today (caught / re-raised / abort, with the line), since that decides reach. If shown and the fix is small with no new unsafe (e.g. a drop guard in handleTimer resetting the flag): own commit + test inside BUG-98. Otherwise send the lines to the OWNER for a number.
- BUG-104 (OWNER): the 3 functions session_load_torrents, bandwidthGroupRead, bandwidthGroupWrite (safe fns dereferencing raw pointer arguments, hidden from clippy). Write a note on who calls each (lines), then the smallest sound form: unsafe fn + # Safety with the callers' blocks booked as moved, OR narrower visibility, OR a safe signature. Add a test where it makes sense, a DEV row if the shape differs from upstream, and the PLAN entry. Scan: docs/audit/batches/A106/BUG-104-class-scan.md.
- RS-05 item 1 (timer_maker_ only; session.rs ~3369, ~8023, ~1545; unsafe 0). Map: RS-05-rests-map.md (A106-M5 b18114b9). Items 3/4 are recorded skips.
- After the rebase onto the test cell:
  - RS-01 test-file hits per D-19061 (a): rw31f_migrated gets one file-level allow citing D-697; dht_test and our own test files get lint blocks. Record per file in a D-line.
  - Locked lines: BUG-95-locked-lines.patch, S4-locked-lines.patch (~22 setup lines), RW-19d-locked-lines.patch (session_test.rs:985). Send the OWNER the file:line lists in a D-line BEFORE the edit. Re-derive them after the rebase; dht_test.rs will carry C100's cfg(miri) changes.
  - HK-39 (gen_mods regeneration + `gen_mods.py --check` in ci.sh pre-check + self-test).
  - Paperwork.
- Gate per the COORD 107 brief, after all of the above. Tell the OWNER the integrated commit first.

## Owed D-lines (COORD range D-11300..; none written)
- D-11300: the DEV id allocation above.
- D-11301: OWNER rulings received by COORD 107:
  - the BUG-102 closed flag + LoadTorrents refusal + R-3/R-5;
  - F-102a folded;
  - BUG-104 = 3 fns;
  - RS-18/RS-19/BUG-105/BUG-106;
  - the D-647 grants tr_lpd.rs:559 and bug99_web_fetch_regress.rs 41/45;
  - S3/S4 in BUG-98;
  - the panic-finding procedure.
- D-11302: the T2 redesign for BUG-100.
- Later: the RS-01 test-file D-line; the locked-line list D-line (to the OWNER before the edit).

## Clean-up state
- Worktrees target/wt/A106-*: 24. Remove the finished review/design ones after their docs are on A106: RC99, RX99, D102, D102b, RD102, RC102, RX102, RA102, RC45, RC98, RC19d, X104, P97, P99, S45. Remove C95 and C99 once their commits are on A106 (they are).
- Keep: A106, C98, C100, C102, C19d, C103.
- No build dirs, no swa containers known. No branch deleted; nothing has landed.

## Slips (for the OWNER's list)
- Host `for` loops (read-only or no-op): 107-I1, 107-C102 (2), 107-C102c, 107-S45, 107-X104b, 107-C98, 107-C100.
- 107-C98: one `sleep 20` before a `docker wait`.
- 107-C99b: the harness reported once that it stopped with its own background work still running (it finished later).
- COORD 107: none of my commands were refused.
- Denied commands: none.
- COORD 106's slips are listed in handover/coord-106.md on A106.
