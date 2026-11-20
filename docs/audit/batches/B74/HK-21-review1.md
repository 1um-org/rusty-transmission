# HK-21 review 1 (R-21, COORD 74 track B)

Subject: ba0a2cd4 on B74-C, tools/swarm/scen_u8.py (worktree target/wt/B74-C), note docs/audit/batches/B74/HK-21-fixer-note.md,
logs ci-logs/swarm-B74-C-*.txt and swarm-p4-u8-queue-B74-C-*.log. Read-only review; nothing built or run.

## Verdict: ACCEPT (with follow-ups F3, F4 and F6 homed in a new HK unit; F1, F2 and F5 are small and can be done in the same unit)

## Answers to the questions

1. Same queue behaviour, same expectations. Yes. All `c.obs` and `c.check` lines are byte-identical: A (`max_dl <= 1`), B (completion
   order == order by `queue_position`, `expect_order` still derived from `ordered_pos` after the start), C (queue_move_top then
   completion order), D (start-now -> both downloading), E (seed queue, untouched). Every observation is still compared rs1 == ref1.
   Nothing was removed and no tolerance was widened. The waits do change what is exercised. Before the fix, A, C and D added torrents
   while earlier ones were still being verified, and B called start-all on torrents that had never been verified, so queue entry raced
   verification. After the fix, each torrent's verification finishes before the next is added (A, C, D), and B verifies first and then
   starts. As a result, "queue order while verification is pending" is no longer exercised anywhere: no other swarm scenario covers it
   (CHECK_WAIT appears only in scen_u8.py:184 and the new helpers), and I found no Rust unit test that does. That behaviour was never a
   stable expectation (rs1 and ref1 flip both ways in V66: D.statuses_before appears 4x in one direction and 2x in the other), so
   dropping it from the comparison is correct. It is now untested, however (F4).
2. Can the settle wait mask a wrong order? No. `settle_queue` (scen_u8.py:593) tests only the shape of the status list (one `download`,
   the rest `download_wait`, unchanged for 5 polls), never which torrent is downloading. A stable wrong order passes the settle and is
   then read and compared; settleonly-3 proves this, because it failed with a stable wrong order. A queue that never settles is read
   after 30 s. One minor gap (F1): any samples taken between the adds and the end of the settle are no longer counted by `monitor`.
3. D-697 table. Content is complete against the diff: the only modified existing lines are the C and D `ihs = [...]` comprehensions,
   and everything else is an insertion (the A wait at :639, the B verify block at :665-670, four settle calls at :640/:673/:691/:708).
   The table gives block names instead of file:line (F5).
4. Evidence. After the fix: 10/10 PASS with the load container running. Runs 2, 5, 9 and 10 stayed at 1-minute load 30-104, the
   regime where V66 and settleonly-3 failed (40-76). Dips to 11-14 in runs 1, 4, 7 and 8 are acceptable: the gate threshold is 20 and
   applies to timeouts, and most of each run was at 15 or above. Before the fix: the 5 runs on the base were made WITHOUT the load
   container (start load 21.7 -> 5.8), so they are not a control (F3). The failure itself is still well established: V66/bisect logs
   show 7+ failures on 3 commits at 40+, settleonly-3 failed (A/D) and v2-7 failed (B). Counting the before-like intermediate runs,
   the failure rate was 2/10, against 0/10 after the fix. This is adequate but not strong.
5. Residual: v2-7 `C.max_downloading_at_once` rs1 1 vs ref1 2. This is most likely a sampling artefact, but it is not yet proven.
   `monitor` (scen_u8.py:573-583) makes one `tget` per torrent, i.e. 3 separate RPCs, so a poll is not an atomic snapshot. In C the
   completion order is Q1, Q3, Q2. At the Q1->Q3 hand-over a poll can read Q1 (still `download`) and then read Q3 after it has started,
   which counts 2 even though the two never overlapped. At the Q3->Q2 hand-over that cannot happen, because Q2 is read before Q3. The
   mirror case also exists on the Rust side: swarm-V66-bisect-14b9c10f-u8-queue-1.log:71-72 shows rs1 `A.max_downloading_at_once = 2`,
   which failed the real check `A: never more than one torrent downloading`, with completion order Q2, Q1, Q3. The Q1->Q3 hand-over is
   again the one where reading Q1 before Q3 can double-count. So the artefact hits both daemons and can fail a real check, not only a
   comparison. A real overlap (the next torrent promoted before the finished one leaves `download`) is still possible on either side.
   Two kinds of evidence would decide it:
   (a) Poll all ihs in one torrent-get (`ids: [...]`), which the daemon answers in one session-thread pass and so gives a consistent
       snapshot, or log each poll's per-torrent statuses with timestamps. If a single atomic snapshot still shows 2 `download`, the
       overlap is real; then compare its frequency on rs and ref.
   (b) A daemon-side status-transition log around `recheck_completeness` / the queue pulse, rs vs ref, at a hand-over.
   Proposed home: a new unit HK-25 (next free number) "u8-queue `monitor` atomic poll". It changes only how a poll is sampled (one RPC
   for all torrents), not what is counted or compared. Because `monitor` is a shared helper, the unit needs its own D-697 row and the
   OWNER's acknowledgement. If (a) shows a real overlap on rs but not on ref, the result is a BUG unit, not HK.

## Findings

1. LOW. scen_u8.py:593-608 together with the call sites at :640/:691. `monitor` now starts only after the settle wait, so a transient
   "2 downloading" during the add/verify phase is no longer sampled for the A check `max_dl <= 1`. Before the fix, monitor started
   right after the adds. Fix: have `settle_queue` return the largest DOWNLOAD count it saw and report it with `c.info` (not `c.obs`, so
   the compared set is unchanged). Optionally feed it into A's `max_dl`; that only makes the check stricter.
2. LOW. scen_u8.py:612-619. `wait_checked` returns at once if the first poll sees a status that is not yet check_wait/check (for
   example, if `add` returns before the verification is queued). The race would then come back silently. B guards against this with
   `time.sleep(1)` (:668); A, C and D do not. The 10/10 result suggests this does not happen today. Fix: wait until the status has
   been seen in check_wait/check at least once, or has reached download/download_wait, and log through `c.info` when the deadline
   runs out (it currently times out silently).
3. MEDIUM (evidence). HK-21-fixer-note.md "Before": the base runs were made without the load generator, so they show nothing about
   the fix. Fix: either run the base under the same load container (5 runs, at the same load as the after-runs) and record the result,
   or state in the note that the "before" evidence is V66 plus settleonly-3/v2-7, not the 5 base runs.
4. MEDIUM (coverage). scen_u8.py:637-640, :665-670, :686-689, :703-706. "Queue order while verification is pending" is no longer
   exercised; it is the case behind the only B failure, which was rs1-only (v2-7: rs1 started Q3, at position 1, first; ref1 never
   flipped B in any log). Whether ref races the same way at start-all is assumed from the C++ code, not observed. Fix (HK-25 or a
   sibling unit): add a scenario, `u8-queue-verify-race`, that runs the old unsynchronised B start-all and A adds under load. It should
   record the start order with `c.info` on both daemons and compare only the invariants (`max_dl <= 1`, every torrent completes).
   rs/ref flip rates are then measured instead of assumed.
5. LOW (record). HK-21-fixer-note.md D-697 table: use file:line, i.e. scen_u8.py:686-689 (C) and :703-706 (D), and list the
   insertions with their lines.
6. INFO. The residual in item 5 above (`C.max_downloading_at_once`, 1 in 17 runs) can still flake GS. The same mechanism once failed
   the rs1 check in A (V66 bisect 14b9c10f). Home: HK-25 as described above.
