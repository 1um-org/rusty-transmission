# COORD 2 handover (2026-11-17)

State: done. Planning only; no source, script or record file changed.

Done:
- `handover/schedule.md`: per-batch files, hot files, cross-batch dependencies (B02..B24); 27-step 3-track schedule; 11 parallel-track gotchas.
- Extraction by 5 haiku workers into `target/sched/{hk,bugs1,bugs2,uns,rw,rsdc}.tsv` (unit, files, depends, parallel, conflicts; row counts match the `###` headings: 14+31+34+30+39+22). Dependencies were cross-checked against an awk dump of every unit's Risk line. Spot-check of files against the unit text: BUG-35, BUG-46, RW-09, UNS-21 match; UNS-04 was understated (only `shim/ptr.rs`), corrected in schedule.md (call sites in peer_mgr, peer_io, ip_cache, announcer_udp, mediators).

Next (OWNER):
- Decide the PD-1 reading (schedule uses category order; "optional fillers" paragraph needs a ruling).
- Start step 0 (HK-12) now; step 1 after B01 closes.
- Assign each track its own D- block and lock dirs (`target/gdc.lock`, `target/gk.lock`, `target/gpe.lock`) in the COORD prompts.

Gotchas:
- RS units list areas, not paths (`rsdc.tsv` uses `area:` tokens); a COORD must resolve them before running in parallel.
- `disk-compat.sh` (net `diskcompat-net`) and `difftest-peer.sh` (container `u9b-cpp`) use fixed docker names; `swarm.sh` needs a distinct `PROJ=`.
- Batches with more than 6 units are split into waves/cells in the schedule (RULEBOOK: at most 6 units per COORD wave).
