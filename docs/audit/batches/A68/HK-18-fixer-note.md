# HK-18: u8-speed-down compare is one bandwidth tick wide

File changed: tools/swarm/scen_u8.py only (`measure`, new `tick_aligned_rate`, constant `BW_TICK`). No Rust, no unsafe change.

## Cause
The Rust daemon and the C++ reference both release the bytes of a 500 ms bandwidth period in one burst (BandwidthPeriod = 500 ms;
libtransmission bandwidth.rs / upstream bandwidth.cc). The old `measure` took `downloaded_ever` at an arbitrary phase (poll 0.25 s,
window 6.0 s, end = first poll at or after the end). A 6 s window holds 12 or 13 bursts depending on the phase: the result is
~0.98 (12) or ~1.06 (13, +8%) of the limit, independent of which daemon. The check `|rs1 - ref1| <= 0.10` therefore fails
whenever one side lands on 13 and the other on 12 and the 12/13 gap plus noise exceeds 0.10 (A63r: 1.078 vs 0.975 = 0.103).

## Before (27 earlier logs in ci-logs/swarm-*u8-speed-down*, 7 sub-checks each; session/torrent/alt/group/min-torrent/honor/nohonor)
Every pair of ratios is (~0.97-0.99, ~1.05-1.08) or (~1.05-1.08, ~0.97-0.99) in the sub-checks with a difference above 0.05.
Max |diff| per log: 0.067-0.097 in 24 logs (0.009 in 2 logs, B64 and run2, both sides on the same side), 0.103 in A63r (FAIL).
Worst: A63r group 700 1.078/0.975 = 0.103; p4-final honor 1.066/0.969 = 0.097; A47b torrent 0.974/1.067 = 0.093; A47c group 0.092; B31 group 0.092.

## Fix
`measure` polls every ~20 ms for window + 1 s. Burst edges: a sample that grows after >= 0.15 s without growth; the anchor is the
last sample before the burst. Start = first anchor; end = the anchor closest to start + window, accepted only if its distance from
start is a whole number of 500 ms ticks (+-0.15 s) and >= 4 ticks. rate = bytes between the two anchors / time between them: whole
bursts only. Fallback (no burst structure): plain window rate, as before. The tolerance of the compare (0.10) is NOT changed.
Each measurement logs aligned and plain rate (`measure downloaded_ever: aligned=... over N ticks`).

## After (10 runs, PROJ=swa, release binaries built from the branch head; ci-logs/swarm-A68-HK18-<n>.log, summary swarm-A68-HK18-runs.log)
All 10 runs PASS; every ratio is 0.996-1.012 on both sides, always over 12 ticks. Over the 70 sub-checks:
|rs1 - ref1| max 0.013, margin (0.10 - |diff|) min 0.087, median 0.098. Per-run min margin: 0.097 0.087 0.094 0.097 0.097 0.094 0.095 0.096 0.096 0.091.
The residual (<= 0.013) is true noise (one RPC poll against a burst edge); the 0.10 tolerance leaves 7x headroom, so it was kept.

Tests run: the 10 swarm runs above (the script is the test). Unsafe: unchanged.

# Round 2 (HK-18b, opus review: accept with fixes)

Changes in tools/swarm/scen_u8.py (no Rust):
- F1: sample 0 counts as growth, so the first edge needs >= 0.15 s of quiet after samples[0] (same rule as the others): the start burst can no longer be counted in part.
- F2: the end anchor needs ticks >= window/BW_TICK - 1 (= 11 for a 6 s window), else None (a stall cannot shorten the span silently).
- F3: `measure` returns an `aligned` flag; `rates[phase]["aligned"]` is recorded; every sub-check has a check "measurement tick-aligned (no fallback)" that FAILS on a fallback; the compare requires both sides aligned and shows `aligned a/b` (and FALLBACK) in its detail; the measure log line says `none (FALLBACK)`.
- F4: `measure` also drives u8-speed-up (uploaded_ever); run 5 times on the new code, all PASS.
- Tolerances: compare |rs1 - ref1| 0.10 -> 0.05; absolute measured/limit window 0.80..1.12 -> 0.95..1.05.

## Evidence (release binaries from head 43ad104b; PROJ=swa; ci-logs/swarm-A68-HK18b-down-{1..10}.log, -up-{1..5}.log, table swarm-A68-HK18b-runs.log)
All 15 runs PASS, all 105 sub-checks aligned (no FALLBACK in any log).
| | first round (0.10 / 0.80..1.12) | round 2 down (70) | round 2 up (35) |
|---|---|---|---|
| max abs(rs1 - ref1) | 0.013 | 0.009 | 0.009 |
| margin to 0.05: min / median | (0.087 / 0.098 vs 0.10) | 0.041 / 0.048 | 0.041 / 0.048 |
| abs window 0.95..1.05 margin: min / median | n/a | 0.042 / 0.048 | 0.043 / 0.048 |
Largest deviation of any single ratio from 1.0: 0.009. Observed max |diff| 0.013 over both rounds; 0.05 keeps 3.8x of that (5.5x of round 2), above the 2x rule, and is the tightest round value that stays well clear of one-poll noise; 0.95..1.05 keeps 5x of the largest single deviation (0.009). Tighter (0.03) would leave only 2.3x of the old max, so 0.05 was kept.
