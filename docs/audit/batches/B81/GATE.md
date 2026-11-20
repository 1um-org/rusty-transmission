# B81 gate (COORD 81, D-8790)

Head 566a5762 = B81 units + `port` f670ddf4 (C61) merged (HK-27 fix round merged after as 8c5566f3, harness only). Base for comparison: ci-logs/ci-C77r4.log.

## Gate items

| Gate item | Result | Log / evidence |
|---|---|---|
| G0 merged head | rc 0, 1639/0/12 summed (base 1555/0/12, +84 = p02d 9, p02g 8, p02f 67); test-names.py base to head missing 0, NOT-OK only the 2 known b11 names | ci-logs/ci-B81m.log |
| G0 pre-C61 (f01e3f9c) | 1614/0/12 vs ci-A78f 1530 | ci-logs/ci-B81.log |
| Full ASan | rc 0, 174 groups (base 164 + 10 new clean groups, no verdict change) | ci-logs/asan-B81m-full.log |
| Full ASan repeat (D-8711) | rc 0, 174 groups; suspected stale binaries checked, not a finding | ci-logs/asan-B81m2-full.log |
| Full ASan pre-C61 (f01e3f9c) | rc 0, 174 groups | ci-logs/asan-B81-full.log |
| Unsafe | 1741 = base (production 1245, tests 496); base 1741 per D-8790 | recorded in D-8790 (no log path) |
| GS (all scenarios) | 52/52 on 566a5762, no failure, no re-run; u7-dht-rs-to-rs passes with the HK-26 fix | ci-logs/swarm-B81-summary.txt |
| UDP (a) head vs head | all modes 0/0/0 except slow-connect:25 2/0/2 | ci-logs/B81-gate-udp-compare.txt |
| UDP (b) head vs HK-27 v2 base | all 0 except slow-connect:25 0/2/0 | ci-logs/B81-gate-udp-compare.txt |
| UDP (c) head vs ref r1/r2/r3 | normal 4/4/4; slow-announce:20 4/4/6; slow-announce:35 20/20/20; slow-announce:50 18/18/14; slow-connect:25 4/6/4; slow-connect:35 19/19/19; drop-connect:1 16/16/16; late-connid:5 4/4/4; error 4/8/4; conn-trailing 16/16/16; other-port 4/4/4 (equal to the HK-27 base-vs-ref figures except slow-connect:25 r2) | ci-logs/B81-gate-udp-compare.txt |
| Loads | G0 started after the 30-min cap at 21.5 (pre-wait 60-106, other jobs); ASan 20.4 and 15.2; GS 18-100 (most rows 50-80, recorded per row); UDP 2.2 to 21.2 | D-8790 |

## Units

| Unit | Decision | Note path |
|---|---|---|
| PORT-02e crc32c | D-8701 | no note file; decision in DECISIONS.md |
| PORT-02g utfcpp | D-8702 | no note file; decision in DECISIONS.md |
| HK-25 test-names tool | D-8703 | docs/audit/batches/B81/HK-25-note.md |
| PORT-02d libpsl | D-8704 | no note file; decision in DECISIONS.md |
| PORT-02f tests part | D-8705 | no note file; decision in DECISIONS.md |
| PORT-02f C lines part | D-8706 | no note file; decision in DECISIONS.md |
| HK-27 verify wait | D-8708 | docs/audit/batches/B81/HK-27-note.md |
| HK-26 and HK-27 accepted | D-8710 | docs/audit/batches/B81/HK-26-note.md, docs/audit/batches/B81/HK-27-note.md |

## Findings

- The tracker-request multiset proxy differs head vs ref in 5 modes (slow-announce:35, slow-announce:50, slow-connect:35, drop-connect:1, conn-trailing). It differs equally for the base, so it is the known rs/ref distance, not from this cell.
- D-8711: ASan stale-binary suspicion on the merged head was checked and is not a finding (the test pre-phase rebuilt the binaries after the merge).
- HK-27 worker's scratch-name collision briefly ran an A82 script (D-8710); stopped at once; workers now use unique script names.
- A worker ran one release build without a heavy slot (B4 held by another job).

## Denials

- One `&` parallel batch launch was denied for the HK-27 worker (not retried).
