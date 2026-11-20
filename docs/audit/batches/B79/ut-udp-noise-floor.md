# B79 ut_udp noise floor and oracle (B79-I2, OWNER D-19016 items 1-3)

**Result: in all 11 modes, every GATE-vs-BASE row difference falls into one of five run-to-run mechanisms. Each mechanism also shows up BASE-vs-BASE, or GATE-vs-BASE under a matched start condition. At phase-aligned start (launch at x5.0 s), GATE and BASE produce identical normalised sequences in 7 of 11 modes. The other 4 modes differ by 2-8 rows, and every one of those rows is explained below. Against the C++ reference, GATE and BASE give the same distance per ref run (equal in 49 of the 55 nearest-run figures, 2-4 rows apart in the rest), and in every mode they share the same tracker request multiset. Slow-connect:35: no B79 change delays or reorders a UDP send (evidence in section 3).**

## Method

- Trees: GATE = target/wt/B79-gate (debug daemon at the B79 head), BASE = target/wt/B79-base (debug daemon at 82f22f91). Runner: `KINDS=rs|ref tools/swarm/ut_udp.sh <mode>`, all 11 modes in parallel per batch (container names p6-ut-*, --rm). Batch scripts: `ut/batch.sh` (all modes, optional launch phase in tenths of a second) and `ut/one.sh` (one mode).
- Runs per mode: I1's runs (0, 1-3, p0/p2/p5 for 4 modes; 0 for the other 7), plus the runs of this investigation:
  - free runs 4 and 5;
  - aligned runs a5: launch at second 5.0 mod 10, both trees, ref with BASE;
  - matched runs: m0/m1/m4/m8 relaunch at the partner tree's launch phase (0.0, 1.8, 4.8, 8.3);
  - boundary runs e0/e9: launch at 0.2 and 8.7;
  - x1: base slow-connect:35, normal and other-port at 0.0.

  Per mode that gives 8-14 rs runs per tree (≥ 3 required) and 5 ref runs (r0 from ut-udp-compare.md, r4 free, ra5 aligned, rm0base, rm8base). Every log: run logs were scratch, removed at wave end. The ref run of the GATE a5 batch was overwritten by the BASE a5 batch, so there is one aligned ref run (ra5, launch 5.02 s).
- Phase of each run = the daemon's first log timestamp mod 10 s. All runs are listed in `ut/I2-runs.tsv`: tree, mode, label, phase, first DNS lookup after init, scrape-first flag, rows.
- Normalisation: same as ut-udp-compare.md and I1. Event lines only (before `---- daemon log`); the timestamp is dropped; tid, nextAnn, pid, the peer port tuple and the `from port N` value are masked. Row count = `+`/`-` lines of `difflib.ndiff` (scripts `ut/an.py`, `nn.py`, `pairs.py`, `refc.py`, `sig.py`, `dns.py`).
- Load: 1-minute load 1.78 to 3.39 at every batch start, middle and end (machine otherwise idle). Every run rc=0.

## Per-mode table (rs rows; bb = base-vs-base range, gg = gate-vs-gate, gb = gate-vs-base)

| mode | runs base/gate/ref | bb | gg | gb | aligned a5 gate-vs-base | phase-matched pairs (4/m0, m1/4, 5/m8, m4/5) | vs ref (ref-base / ref-gate range; aligned ref-gate / ref-base) | verdict |
|---|---|---|---|---|---|---|---|---|
| normal | 9/8/5 | 0..10 | 0..18 | 0..20 | **0** | 18, 0, 0, 0 | 4..12 / 4..18; a5 4 / 4 | noise (explained, R1). Strict range test not met: the gate-only rows are the scrape-first race (R1), which BASE showed in 3 other modes but not in a normal run |
| slow-announce:20 | 13/13/5 | 0..18 | 0..20 | 0..20 | **0** | 2, 0, 0, 4 | 4..18 / 4..18; a5 4 / 4 | noise. The over-range pairs (20 rows) are against base outlier bp0 (R1) |
| slow-announce:35 | 8/8/5 | 0..14 | 0..8 | 0..14 | **0** | 6, 0, 6, 6 | 20..28 / 20..28; a5 20 / 20 | noise (strict pass) |
| slow-announce:50 | 8/8/5 | 0..16 | 0..14 | 0..16 | 4 (R3) | 0, 4, 10, 6 | 14..20 / 14..22; a5 14 / 14 | noise (strict pass; a5 rows explained) |
| slow-connect:25 | 8/8/5 | 0..10 | 0..11 | 0..11 | 3 (R4) | 0, 2, 2, 0 | 4..14 / 4..14; a5 11 / 8 | noise. One pair is 1 row over the range (ga5 vs base outlier e9, R4) |
| slow-connect:35 | 14/13/5 | 0..24 | 0..24 | 0..24 | **0** | 0, 0, 0, 0 (I1 p0/p0: 20, R1) | 17..28 / 17..34; a5 17 / 17 | noise (strict pass). Gate-only cluster C reproduced exactly on BASE: base-x1 vs gate-p0 = 0 rows |
| drop-connect:1 | 8/8/5 | 0..34 | 0..34 | 0..36 | **0** | 20, 0, 22, 0 | 8..30 / 8..28; a5 16 / 16 | noise. One pair is 2 over the range (vs base outlier e0, R1) |
| late-connid:5 | 13/13/5 | 0..30 | 0..28 | 0..30 | 2 (R2) | 2, 0, 8, 0 | 6..36 / 6..34; a5 10 / 8 (the R2 swap) | noise (strict pass) |
| error | 8/8/5 | 0..14 | 0..12 | 0..14 | **0** | 2, 0, 0, 2 | 4..18 / 4..16; a5 10 / 10 | noise. The extra kind `live CONNECT` is an R2 swap (g4: `ANNOUNCE` logged before the `CONNECT #2` reply at 52.01) |
| conn-trailing | 8/8/5 | 0..14 | 0..14 | 0..18 | **0** | 0, 4, 8, 0 | 16..26 / 16..30; a5 16 / 16 | noise. Over-range pairs are against base outlier e0 (poll snapshots, R5) |
| other-port | 14/13/5 | 0..10 | 0..22 | 0..18 | 8 (R5 + R2) | 2, 0, 2, 0 (I1 p0/p0: 18, R1) | 4..12 / 4..18; a5 12 / 4 | noise (explained, R1/R5). Strict range test not met: the gate-only rows are R1, not sampled on BASE in this mode |

Gate-vs-base nearest neighbour (`ut/nn.py`): every GATE run has a BASE run within 0-4 rows, except the R1 scrape-first runs of normal, other-port and slow-connect:35 (I1's g0/gp0), plus other-port ga5 (8 rows, R5). Every gate-only sequence cluster in any mode is either an R1 run or differs from a BASE run only by R2-R5 rows.

### The five mechanisms (none touches B79 code)

- **R1 scrape-first race at start.** The dead.test announce stays `annState=2` (QUEUED) behind the dead.test scrape, so the poll texts `Could not connect to tracker` / `IPv4 connection failed` and the after-stop states shift. Rule, measured on all 175 rs runs (`ut/dns.py`):
  - it happens only when the daemon init phase is < 1 s (so tr_time ≡ 0 mod 10 at torrent-add, and the tier's scrapeAt = now);
  - and only when torrent-add lands before the first announcer upkeep at init+0.5 s (the first DNS lookup is logged at init+0.51-0.56 s, not at init+1.00 s).

  Counts: BASE early-and-phase<1: 3 of 4 runs flagged; GATE: 8 of 10. Late upkeep: 0 flagged in either tree (16 BASE and 5 GATE runs at phase < 1). The rule is the same in both trees. GATE simply drew more "early" starts (10 vs 4): that is the RPC torrent-add racing the 500-ms upkeep timer at startup (add-init median 0.536 s BASE vs 0.535 s GATE), which B79 does not touch. BASE R1 runs: slow-announce_20-p0, drop-connect_1-e0, slow-connect_35-x1 (the last is identical to gate-slow-connect_35-p0).
- **R2 same-millisecond log interleaving** in the fake tracker (e.g. `ANNOUNCE` printed before `reply 16 action=0`). The causal order is fixed, because the announce carries that connection id.
- **R3 slow-announce:50 CONNECT #2 at about 45-46 s vs at 61 s.** This is a sub-second race between the IPv4 connection-id expiry (TauConnectionTtlSecs 45, announcer_udp.rs:129) and the removal of the pending announce when the IPv6 family fails (ConnectionRequestTtl 30). Seen in base-4 (46.01 s) and in gate-a5 and gate-m4. The request multiset is otherwise unchanged.
- **R4 run-end truncation (slow-connect:25).** When the 1-s tick sub-phase puts CONNECT #2 at 70.53 s, its 25-s delayed reply (95.53 s) is logged before the harness stops at about 95.7 s; at 71.01 s it is not. Seen in gate-a5 and in ref-m0base.
- **R5 poll snapshot timing.** The 10-s polls land just before or just after a state change, and the 0.5-s upkeep offset (first UDP send at +1.0x s vs +1.5x s) moves the dead.test failure across a poll (other-port a5: 30.89 vs 40.88 s). The first-poll `status=0/1/2` vs `4` is the verify state at the first poll.

## 2. Oracle (ref = C++ 4.1.4)

- Request multiset (which requests and replies the tracker saw, `ut/sig.py`): GATE and BASE fall into the same multiset classes in every mode. The only exception is gate-slow-connect_25-a5 (R4), and its multiset also occurs in ref-m0base.
- rs vs ref, identical on both trees (pre-B79):
  - slow-announce:35/50: ref sends a second `ANNOUNCE event=2`; rs sends the stop `event=3` twice (35) or once.
  - slow-connect:35: rs sends CONNECT #2 at about 31 s and #3 at about 62 s. ref sends CONNECT #2 at about 54 s, then a SCRAPE after the 89-s reply.
  - drop-connect:1: rs sends an extra `ANNOUNCE event=2` and connect reply.
  - conn-trailing: rs sends a CONNECT #3.
  - late-connid:5 and the 32-row variant: phase-dependent in both rs and ref.
- Per ref run, the nearest BASE run and the nearest GATE run are the same distance in 49 of the 55 ref runs; the other 6 differ by 2 rows (4 in one other-port run). Example, slow-connect:35: 17,17,17,17,20 for both trees. At the aligned phase, ref-gate equals ref-base in 8 modes; it differs by 2-3 rows in late-connid (R2) and slow-connect:25 (R4), and by 8 in other-port (R5).
- So every row where rs differs from ref is either an extra/missing request of the kinds listed above, identical on GATE and BASE, or a timestamp/poll-snapshot/ordering row (R1-R5). No row moves GATE closer to or further from ref than BASE.

## 3. slow-connect:35 diagnosis

**Answer: no.** No B79 change delays or reorders a send relative to upstream's inline point.

Rows:
- Aligned gate-a5 vs base-a5: 0 rows.
- All four phase-matched pairs: 0 rows.
- 11 of 13 GATE runs sit in the two shared clusters D/E (now also F).
- The two gate-only runs are R1 (g0 at phase 0.545 s, gp0 at 0.945 s, both early upkeep).
- base-x1 (phase 0.394 s, early upkeep) reproduces gp0 row for row (0 rows) and g0 within 4 poll rows (the 40-s poll lands before/after the dual failure).
- The ref differences (CONNECT retry at 31 s vs 54 s; ref's late SCRAPE) are the same on BASE: nearest-run distance 17 for both trees. They come from the 30-s ConnectionRequestTtl retry with BUG-25's family-scoped fail (announcer_udp.rs:1068-1087), which keeps the other family's requests pending, so the tracker is not idle and reconnects at once.

Code (GATE worktree, crates/libtransmission/src):
- announcer.rs:3680-3713 `upkeep`. Order as upstream and base: flushCloseMessages → scrapeAndAnnounceMore under one gate scope (3692) → `drain` (3709) → `(*announcer_udp).upkeep()` (3713). The UDP upkeep runs after the scope ends; no timer or event-loop turn was added. The upkeep timer is unchanged (announcer.rs:638, UpkeepInterval 500 ms, :990).
- announcer.rs:692-761 `CompletionGate`. It only queues while `depth > 0` (onAnnounceDone_gated :729, onScrapeDone_gated :741); `drain` (:753) runs synchronously at the end of the outermost scope. **The RW20-design claim is confirmed: there is no timer tick.**
- UDP completions never arrive while the gate is busy. announcer_udp.rs `announce` (:1401-1424) and `scrape` (:1431-1446) only queue and call `tracker.upkeep(false)`, and `upkeep(false)` (:857-985) fires no callback: there are no timeouts, `maybe_send_requests` (:1154-1240) only sends, and `sendto` (:757-768) only writes. Failures and responses come from `upkeep(true)` (:1461, timeouts), called from announcer.rs:3713 outside the scope, and from `handle_message` (:1528/:1552), called from the event loop. Both run with the gate idle, so `onAnnounceDone`/`onScrapeDone` run inline at the upstream point (announcer.rs:3565, :3421 → :2506/:3092).
- UNS-17a changes only the mediator ownership (announcer_udp.rs `tau_tracker__Mediator` = Rc<RefCell<Box<dyn Mediator>>>; `sendto` :768 forwards the same bytes to the same session socket). There is no change in session.rs, tr_udp.rs or timer code (`git diff --stat 82f22f91 HEAD` = announcer.rs, announcer_udp.rs, log.rs, tests).
- B79 changes the place where the torrent callback events are delivered (`deliver`, after the tier borrow, same order as base `dispatch`). These events do not send anything.

## Housekeeping

- The tracked ci-logs/ut-udp-*-{rs,ref}.log files (22 in GATE, 11 in BASE) were restored with `git checkout`, one file per command; `git status -- ci-logs` shows no ut-udp `M` rows in either tree. GATE's B79-named copies are kept. No containers are left, heavyB5.lock is released, and there are no code edits or commits.
- Refusals: none.
