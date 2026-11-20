# BUG-83 diagnosis: u8-queue start order, Rust vs reference (B74-Q, read-only)

## Verdict
Neither (a) nor the literal (b). No product divergence was found: the Rust code paths match upstream line for line, and the
**reference daemon flips the same compared observations**. But the orders do NOT converge "once settled": whichever torrent
finishes verification first while the slot is free takes it and keeps it. The scenario compares a race that upstream has
by design. Closest to (b): a harness problem, fixed by ordering the inputs (HK-21: add behind a verification wait), not by
waiting longer before the read. Confidence: high that there is no ordering bug (code read + reference flips); medium on
whether Rust loses the race slightly more often (small samples, rs1 always runs first on a cold container).

## Mechanism (identical in both)
1. Verify queue is NOT FIFO. Upstream `std::set<Node>` ordered by priority, then smaller total_size, then info-hash:
   upstream/libtransmission/verify.cc:213-235 (compare), :152 (pop `begin(todo_)`), :164 (emplace), :166-171 (spawn thread on first add).
   Rust: crates/libtransmission/src/verify.rs:734-770 (compare, same three keys), :584 (`todo_.pop_first()`), :613 (insert), :623-628 (spawn).
   Q1/Q2/Q3 are all 6 MiB (tools/swarm/scen_u8.py:34-36), same priority, so the key is the info hash.
2. A torrent being checked cannot be queued or started: upstream torrent.cc:633-637 (`CHECK`/`CHECK_WAIT` -> return);
   Rust torrent.rs:4205. After verify it restarts with `start(false, ...)`: upstream torrent.cc:1720-1723, Rust torrent.rs:6295-6297;
   with a free slot it starts at once (torrentShouldQueue false), otherwise it is queued.
3. Queue pump picks only `is_queued(dir)` torrents by queue position: upstream session.cc:642-661, :710-728; Rust session.rs:4993-5020, :5117.
4. So: if the verify thread pops Q1 before Q2/Q3 are inserted, Q1 verifies first and starts first (the scenario's expectation).
   If two or three are in `todo_` when the thread pops, the smallest info hash verifies first and, with the slot free, starts
   first and keeps the slot (queue size 1, a downloading torrent is never preempted). That is a pure thread-timing race.

## Log evidence
- target/wt/B74-C/ci-logs/swarm-p4-u8-queue-verify-race-B74-C2-1.log (rs binary ba0a2cd4 = base b6458e0c + scenario only):
  rs1 A first snapshot `[check_wait, check_wait, check_wait]` (nothing popped after 3 adds) -> first download `[dl_wait, dl_wait, download]`
  -> trace 14.9 s `[download, dl_wait, seed]`, 30 s `[seed, download, seed]`: Q3 kept the slot to completion, then Q1, Q2 in position order.
  rs1 B (paused adds, 6 moves, start all) first snapshot all check_wait, then `[check, dl_wait, download]`: Q3 verified before Q1.
  ref1 A first snapshot `[download, dl_wait, check_wait]`: Q1 had been popped alone, verified and started during the adds.
- Same log run 3 (C2-3.log): rs1 B `[check_wait, check_wait, check]`, ref1 B `[download, check_wait, check]`: BOTH verify Q3
  before Q2 when both wait in todo_ (hash order identical); ref only won because Q1 was already done.
- Flips: rs1 3/20 (run 1 A and B, run 3 B), ref1 0/20 in the C2 set. Every rs flip has all three in check_wait at first snapshot.
- Reference flips too (A73, main checkout, original u8-queue): ci-logs/u8q-A73-P-2.log ref1 `A.statuses_initial =
  [dl_wait, dl_wait, download]` (Q3 first, load 8), `A.completion_order = [Q3,Q1,Q2]`; ref1 `D.statuses_before` is
  `[download_wait, download]` in P-1, P-3 and `[download, download_wait]` in the others; ref1 `C.completion_order` is
  Q2,Q3,Q1 (B-1, B-3, P-4) / Q3,Q1,Q2 (B-2) / Q1,Q3,Q2 (rest). rs1 shows the same value sets. Every A73 FAIL line is a
  rs1-vs-ref1 compare of one of these racy values; no run shows an order the reference never shows.
- The HK-21 settle-only finding (stable `[dl_wait, download, dl_wait]`) is this same race: stable because the winner keeps the slot.

## A73 involvement
None. `git diff b6458e0c af7eb711 -- crates/libtransmission/src` touches peer_mgr.rs, peer_msgs.rs, rpc_server.rs (BUG-80
Mutex/Arc<Weak>) and tests only; no verify, queue, torrent start or session_thread code. The C2 flips are on a binary
without A73 code (ba0a2cd4, built 19:42). The race predates b6458e0c (it is upstream design). HK-21's 5/5 before-runs vs
A73's 0/4 is sampling (A73's 8 runs failed on C and D observations too, where the reference itself varies). No bisect needed.

## Why Rust may lose the race a bit more often (not a divergence)
rs1 always runs first in a pair, right after compose up (cold container, first verify thread spawn, page cache); flips
were in run 1 (both A and B) and run 3. Under load the verify thread's first pop can come after the next add RPCs.
Not shown to be code: `tr_torrentVerify` (torrent.rs:5952), `verify_add` (session.rs:7919), `run_in_session_thread`
(session.rs:1955 -> session_thread.rs:584 run inline on the session thread) are 1:1 with upstream.

## Proposal
- No product fix. Close BUG-83 as "harness race, upstream-identical behaviour" (or do not open it).
- Scenario: keep HK-21's input ordering (add one at a time behind `wait_checked`; B verifies before start-all) as the
  compared flow; it removes the race at its source in both daemons, it is not "a longer wait before the read".
  Keep `u8-queue-verify-race` with first-start order as info only (as HK-21b does). Also consider swapping the run order
  (ref1 first on alternate runs) to stop rs1 always taking the cold-start slot.
- C (`queue-move-top while the first downloads`) and D (`start-now`) compares also vary on the reference (above): check
  that HK-21's settle + one-at-a-time adds cover them; if C still flips, it is the same class (which torrent holds the slot).

## Optional lib-level golden test (pins upstream semantics; passes on current code, guards against drift)
In verify.rs p6_worker_tests style, with a mock mediator whose `on_verify_started` records the hash and whose first
`verify_torrent` blocks on a barrier: add A (largest hash) -> thread pops A; while A is blocked add C (smallest) and B;
release; assert started order `[A, C, B]` (hash order among waiting, not FIFO). Session level (tests/ fixture): queue size 1,
three torrents, mark Q3 verified first while Q1 is CHECK: assert queue pump starts Q3 and Q1 waits (upstream session.cc:646).
