# HK-21 review 2 (R-21b, COORD 74 track B)

Subject: 5b35fab3 on B74-C (follow-up to ba0a2cd4), tools/swarm/scen_u8.py, note docs/audit/batches/B74/HK-21-fixer-note.md "HK-21b",
logs ci-logs/swarm-B74-C2-*.txt and swarm-p4-u8-queue{,-verify-race}-B74-C2-*.log. Diagnosis read: target/sched/b74/BUG-83-diagnosis.md.
Read-only; nothing built or run.

## Verdict: ACCEPT

## Answers

1. F4 is closed. The new scenario `u8-queue-verify-race` (scen_u8.py:793-853) restores the original unsynchronised flows: A uses three
   adds with no wait, and B uses paused adds, the six moves, and an immediate start-all. It runs under load, on both daemons, and logs
   the first-start order with c.info. Measured result: rs1 flipped 3/20 and ref1 0/20 in this set. Reference flips are documented
   separately (A73 logs, diagnosis). The residual is also closed. `snapshot` (:573) puts every torrent in a single torrent_get, which
   is one session-thread pass, and `monitor` (:585-609) counts DOWNLOAD inside that one snapshot. A hand-over can therefore no longer
   be counted as an overlap. The counting itself, the order logic and the return value are unchanged. 20/20 verify-race rounds and
   3/3 u8-queue runs show max 1.
2. No expectation or compared value of u8-queue changed. In the diff, every `c.obs`/`c.check` line of body_queue is untouched. The
   only u8-queue lines that changed are the `c=c` arguments at :672, :703, :722 and :739, matching the D-697 table. `settle_queue`
   (:612-631) has the same exit conditions as before; the extra return value is ignored by every caller, and the extra info key is not
   compared (run_pair compares `obs` only, :231). The D-697 table now uses file:line and matches the diff (F5 closed). F1 and F2
   (lows) are closed by :621/:627-628 and :644-653. F3 is answered in the note.
3. verify-race invariants, checked against the diagnosis:
   - (a) At most one DOWNLOAD in any atomic snapshot (:817). This is the meaning of download-queue-size 1 in both daemons. A torrent
     leaving verification starts only if a slot is free (torrent.cc:1720 / torrent.rs:6295), and the pump fills only free slots.
     True invariant.
   - (b) Every torrent completes (:818; `monitor` also raises after 150 s). True invariant.
   - (c) Tail order (:820-822). The assertion is `order[1:] == [the two labels other than order[0], sorted by queue_position read
     at :807]`. order[] is the completion order, which with one slot equals the start order. In words: whichever torrent wins the
     verify race, the queue pump then serves the remaining two in queue-position order (session.cc:642-661 / session.rs:4993-5020).
     It is a true invariant on the condition that the two losers have finished verifying before the winner finishes downloading
     (6 MiB at 1500 KB/s is about 4 s or more, while verifying an empty file takes milliseconds). It held in all 20 rounds, including
     the 3 rs1 flip rounds.
   - Can it pass with download-queue-size broken? Not plausibly. Ignoring the limit gives several seconds of two or three torrents
     downloading at once, which 0.2 s atomic polls catch (a). Starting nothing hits the 150 s deadline (b). A pump that ignores
     position is caught by (c) in at least one of A or B (see finding 2).
4. wait_checked (:633-653) cannot hang. Every iteration either returns (state is not check and (`seen`, or download/dl_wait, or
   5 s have passed)) or falls through to the 30 s deadline, and each tget RPC is capped at 60 s (swarm.py:84). The worst case is
   about 30 s plus one RPC timeout.

## Findings

1. LOW. scen_u8.py:827, :838 together with :809. The first snapshot `t0` (the window from add/start to the start of monitor) is
   logged but not added to `max_dl`. The gap is a single RPC, so it is negligible. Optional fix: add `t0.count("download")` into
   the check at :817.
2. INFO. scen_u8.py:820. In B the positions are [0,2,1]. When Q1 wins, the expected tail is Q3,Q2, which matches the verify (hash)
   order Q3<Q2 given in the diagnosis. B alone therefore cannot tell a position-ordered pump from a verify-finish-ordered one. A
   (positions [0,1,2], tail Q2,Q3) can tell them apart, so the scenario as a whole discriminates. No change needed.
3. INFO. scen_u8.py:814. `first_started` is order[0], the first torrent to complete. That is equivalent to the first to start only
   under queue size 1. The label is accurate here; this is noted for anyone reusing it.
4. INFO. Possible flake, not a false pass: (c) assumes the losers' verification ends before the winner completes. Under extreme
   load a loser still in check_wait would make the pump pick the other one, and the check would FAIL. The note's run-order
   suggestion (ref1 first on alternate runs, from the diagnosis) remains open for the OWNER. Whether GS includes
   `u8-queue-verify-race` is up to the gate list, which this commit does not change.
