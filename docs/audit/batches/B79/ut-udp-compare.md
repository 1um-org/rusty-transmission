# B79 ut_udp differential (gate G2)

Sources: GATE = B79 worktree at cad5d57e (debug + release daemon built in the Linux dev container). BASE = B79-base at 82f22f91 (debug daemon). Compared rows: the ut_udp event lines (`ss.mmm  <event>` lines, timestamp and pid removed, tid and nextAnn values normalised). Daemon log lines (`[ts] dbg ... (file.rs:line)`) are not compared: they carry source line numbers that changed with the code.

Logs (in GATE/ci-logs): `ut-udp-B79-<mode>-rs.log` (GATE rs), `ut-udp-B79-<mode>-ref.log` (GATE ref, C++ 4.1.4), `ut-udp-B79base-<mode>-rs.log` (BASE rs). Full normalised diff rows: `GATE/ci-logs/ut-udp-B79-compare-diffs.txt`.

All 22 runs (11 modes x {ref, rs} on GATE, 11 modes rs on BASE) returned rc=0 with no ERROR/Traceback/FAIL lines.

| mode | event rows (GATE rs / ref / BASE rs) | GATE rs vs BASE rs (differing rows) | GATE rs vs GATE ref (differing rows) | verdict |
|---|---|---|---|---|
| normal | 30 / 30 / 30 | 6 | 8 | differences (timing snapshots) |
| slow-announce:20 | 31 / 31 / 31 | 16 | 14 | differences |
| slow-announce:35 | 30 / 30 / 30 | 6 | 20 | differences |
| slow-announce:50 | 29 / 29 / 29 | 0 | 16 | equal to BASE; differs from ref |
| slow-connect:25 | 29 / 29 / 29 | 6 | 4 | differences |
| slow-connect:35 | 25 / 26 / 25 | 24 | 33 | differences, beyond run-to-run noise (see below) |
| drop-connect:1 | 29 / 27 / 29 | 2 | 18 | differences |
| late-connid:5 | 32 / 30 / 30 | 20 | 28 | differences |
| error | 30 / 30 / 30 | 8 | 10 | differences |
| conn-trailing | 26 / 24 / 26 | 8 | 18 | differences |
| other-port | 30 / 30 / 30 | 10 | 14 | differences |

Notes:
- The residual GATE-vs-BASE rows are mostly poll snapshots (`annState`, `annResult`, `scrapeResult`) whose values depend on when the poll lands relative to the tracker reply; they are not deterministic in either tree.
- Noise check, slow-connect:35: two BASE rs runs differ in 4 normalised rows; GATE rs vs BASE differs in 24 to 28 rows. The GATE difference is therefore larger than run-to-run noise and is NOT declared equal. Concretely: GATE polls show `annState=2` for the first polls where BASE shows `annState=3`; the dual/dead scrape texts flip between `Could not connect to tracker` and `IPv4 connection failed` at different points; the after-stop states differ. The final outcome is the same kind (both trackers fail, no torrent progress). Needs a COORD/OWNER judgement against the announce state machine (UNS-17a/RW-20 changes), not a pass.
- No mode is declared equal except slow-announce:50 (0 differing rows vs BASE). The other modes show row differences; each is a finding to be reviewed, not counted as a pass.
- Not compared row by row: the daemon debug lines (source line numbers changed).
- `trailing:0` / `trailing:4` exist in the logs of earlier runs but are not in the mode list of this gate.
