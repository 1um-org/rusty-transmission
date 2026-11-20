# B79 ut_udp investigation (B79-I1): GATE (B79 head) vs BASE (82f22f91), noise envelope

Question: does the B79 cell (RW-20 rest: CompletionGate / deferred delivery in announcer.rs; UNS-17a: UDP mediator owned by
the announcer_udp impl) change the observable UDP announce behaviour measured by `tools/swarm/ut_udp.sh`?

**Answer: no. Every difference seen in `ut-udp-compare.md` is run-to-run noise. Two sources explain all of it: the wall-clock
phase of the run (the 10-second rounding of the scrape time) and log-line interleaving in the fake tracker. When GATE and BASE
start at the same wall-clock phase they produce the same normalised sequence. The code diff has no path that changes UDP timing
or ordering.**

## Method

- Runs: `KINDS=rs tools/swarm/ut_udp.sh <mode>` from each worktree root (BASE = target/wt/B79-base, debug daemon at 82f22f91;
  GATE = target/wt/B79-gate, debug daemon at the B79 head). The 4 modes of one tree ran in parallel; trees ran one after the other.
- Per tree and mode: 1 earlier run (the logs from ut-udp-compare.md, "0"), 3 free runs (1-3), and 3 runs started at a chosen
  wall-clock phase (p0 ≈ 0.9 s, p2 ≈ 1.9 s, p5 ≈ 5.8 s into the 10-s cycle; BASE got p0 and p2, GATE got p0 and p5). That makes
  6 runs per tree and mode. The run logs were scratch, removed at wave end.
- Load: 1-min load 1.8 to 6.2 for every run (uptime before/after each batch: 6.15, 2.91, 3.44, 2.95, 2.77, 5.77, 3.20, 2.47,
  1.78, 1.86, 2.20, 2.09, 2.59, 5.83). All runs rc=0.
- Normalisation: event lines only (the part before `---- daemon log`), timestamp dropped, `tid`, `nextAnn`, `pid`, the peer
  port tuple and `from port N` (other-port uses a random tracker port) masked. A row count is the number of `+`/`-` lines in
  `difflib.ndiff`, which is the same measure as ut-udp-compare.md. Scripts are in the session scratchpad,
  B79-I1/{final.py,phase.py,d.py}.
- Phase = the daemon's first log timestamp modulo 10 s.

## Per-mode table (6 BASE runs, 6 GATE runs)

| mode | base-vs-base rows | gate-vs-gate rows | gate-vs-base rows | gate-vs-base at the same phase (±0.5 s) | ref-vs-base / ref-vs-gate | verdict |
|---|---|---|---|---|---|---|
| slow-connect:35 | 0..14 | 0..24 | 0..24 | 0, 0, 0, 0, 20, 20 (the 20s are p0, the sub-second race below) | 17..25 / 17..33 | noise |
| late-connid:5 | 0..30 | 0..28 | 0..30 | 0, 0, 0, 0, 4 | 8..28 / 8..28 | noise |
| slow-announce:20 | 0..16 | 2..20 | 0..20 | 0, 2, 2, 2, 6, 16 | 4..14 / 4..14 | noise |
| other-port | 0..8 | 0..20 | 0..18 | 0, 0, 0, 0, 2, 2, 18 | 4..10 / 4..16 | noise |

Sequence clusters by phase (equal letter = identical normalised sequence):

- slow-connect:35: gate0@0.5=A, basep0@0.9=B, gatep0@0.9=C, then gate3@1.7, basep2@1.9, gate2@2.3, base3@5.6, base2@5.8,
  gatep5@5.8, base0@7.3 = **D** (both trees), base1@8.6 = gate1@9.6 = **E**.
- late-connid:5: gate3@1.7, **basep2@1.9**, gate2@2.3, gate0@3.8 = **C (32 rows)**; base0@4.9, base3@5.6, **gatep5@5.8**,
  base2@5.8 = **D (30 rows)**.
- slow-announce:20: basep0@0.9 = gate0@1.0 = A; base0/base2/base3/gate3 = C; base1 = gate1 = G.
- other-port: gate0, gate3, basep2, base0, gate2, base3, base2 = C; base1 = gate1 = E.

## Causes of the differences (none is from the B79 diff)

1. **Scrape time depends on the wall-clock phase** (upstream behaviour, ported 1:1). The tier constructor calls `scrapeSoon()`
   (upstream announcer.cc:375), and `getNextScrapeTime` rounds `tr_time() + interval` up to the next multiple of 10 s
   (announcer.cc:547-555; Rust `scheduleNextScrape__2`, announcer.rs:1466-1470). So the first SCRAPE goes out at 1.5 s, 4.5 s,
   or 8.5 s, depending on when the run starts.
   - late-connid:5: the fake tracker rejects a connection id that is older than about 5 s. When the first scrape falls after
     about 6.5 s (phase about 1.5 to 4), it gets `bad connection id` (action=3), and the tracker log shows a second
     SCRAPE/reply pair at +20 s. That gives 32 event rows instead of 30. The earlier comparison's 32-vs-30 came only from GATE
     happening to run at phase 3.8. BASE run at phase 1.9 (basep2) gives the identical 32-row sequence, and GATE run at
     phase 5.8 (gatep5) gives the identical 30-row BASE sequence.
   - slow-connect:35, slow-announce:20, other-port: when the start is close to a 10-s boundary (phase < about 1.1 s), a
     sub-second race decides whether the scrape is due before the first announce. If the scrape goes first,
     `needsToAnnounce` waits on `!isScraping` (announcer.cc / announcer.rs:1300-1302), and the announce stays `annState=2`
     (QUEUED) until the scrape ends. With a 35-s connect delay, that is about 30 s. This produces the `annState=2` vs `3`
     polls, the flipped `Could not connect to tracker` / `IPv4 connection failed` texts, and the different after-stop states
     reported in ut-udp-compare.md. Both outcomes occur on both trees: BASE slow-announce:20 p0 shows the scrape-first
     pattern, GATE slow-announce:20 p0 does not, and slow-connect:35 p0 shows the reverse.
2. **Fake-tracker log interleaving**: `live ANNOUNCE ... event=3` is sometimes printed before `live reply 16 bytes action=0`
   in the same millisecond (gate-other-port-p5, gate-slow-announce_20-p5). The causal order cannot change, because the
   announce carries the connection id from that reply. This is a 2-row difference.
3. **Random tracker port** in other-port (`from port N`). Before masking, it produced the 10 rows reported for other-port.

## Code diff check (`git diff 82f22f91 B79 -- announcer.rs announcer_udp.rs`)

- RW-20 rest: `onAnnounceDone_gated` / `onScrapeDone_gated` queue a completion only while `gate.is_busy()`. Every UDP
  completion arrives with the gate idle, so it runs inline as before:
  - the UDP upkeep runs after the guard is dropped (announcer.rs `upkeep`, B79 lines ~3690-3714);
  - `handle_message` comes from the event loop;
  - UDP `announce`/`scrape` do not complete synchronously (RW20-design.md §2).

  Delivery order (body, then events to the torrent callback, then the next scrape row) matches base `dispatch`
  (DEV announcer.660). No timer, retry interval or request order changed.
- UNS-17a: `tr_session__AnnouncerUdpMediator` holds only `session_` (session.rs:326-328 on B79). Rebuilding it inside
  `create` (announcer_udp.rs `tr_announcer_udp__IntoMediator`, DEV announcer_udp.502) forwards the same `sendto` /
  `announce_ip` / `dns_resolver` calls. `RefCell` borrows add no ordering.

## Verdict

All four modes are within noise. No systematic difference, and nothing that moves rs closer to or further from ref: the
ref-vs-base and ref-vs-gate ranges overlap in every mode. No bug, and no new deviation. The rs-vs-ref differences that
remain, such as ref's late CONNECT #2 / SCRAPE at 55 s / 90 s in slow-connect:35, are the same on BASE and so predate B79.
A future ut_udp differential should either align the start phase (start at a fixed second modulo 10) or compare against
a base run at the same phase. Otherwise late-connid:5 and the slow-* modes will keep showing phase noise.

Side effect: the runs overwrote the tracked `ci-logs/ut-udp-{slow-connect_35,late-connid_5,slow-announce_20,other-port}-rs.log`
in target/wt/B79-base. They were already modified there by the earlier runner. Nothing was committed. No containers are left
(the p6-ut-* containers ran with --rm).
