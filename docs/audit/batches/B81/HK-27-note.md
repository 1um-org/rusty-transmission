# HK-27 note: ut_udp.sh runs the daemon at a fixed launch phase (B81, worker 81-2)

Changes
- `tools/swarm/ut_udp.py`: new `--phase S` (default 5.0). Before the daemon is started the script sleeps until `time mod 10 == S`, so the tier's first scrape (announcer.cc:547-555, rounded to the next whole 10 s) falls on the same offset every run, for both kinds (ref and rs; the script runs inside each container). `--phase -1` starts at once. Second change, found by a first 33-run series (below): after torrent-add the script waits (max 10 s) until the torrent has left status 1/2 (verify), so the first poll no longer races the initial verify (status 1/2 vs 4, annState 0 vs 2).
- `tools/swarm/ut_udp.sh`: container name prefix env `UT_PREFIX` (default `p6-ut`, names unchanged by default); my runs used `UT_PREFIX=swb-ut`.
- `tools/swarm/ut_udp_compare.py` (new): normalisation and row count of the B79 method (event lines only, timestamp dropped, tid/nextAnn/pid/peer tuple/`from port N` masked, rows = `+`/`-` lines of difflib.ndiff). Usage `ut_udp_compare.py A.log B.log`.

Acceptance: rs (this tree, debug daemon) against itself, `KINDS=rs`, 11 modes (normal, slow-announce:20/35/50, slow-connect:25/35, drop-connect:1, late-connid:5, error, conn-trailing, other-port), 3 serial runs each, default options.
- Series 1 (phase alignment only): logs `ci-logs/B81-HK27-r{1,2,3}-<mode>-rs.log`, result `ci-logs/B81-HK27-v1-compare.txt`. All three pairs 0 rows in 4 of 11 modes (slow-announce:20/35, conn-trailing, other-port). The remaining rows were all one kind, R5 first-poll snapshot (`status=4 annState=2` vs `status=1/2 annState=0`, one run per mode, 4 rows), plus slow-connect:25 R2 (reply log order, 2 rows) and R5 poll shifts in slow-connect:35, drop-connect:1, late-connid:5.
- Series 2 (alignment + wait for verify): logs `ci-logs/B81-HK27-v2-r{1,2,3}-<mode>-rs.log`, result `ci-logs/B81-HK27-v2-compare.txt`: **0 differing event rows in all 11 of 11 modes (all three pairs each)**. No remaining rows to list.
- Load 16 at start of series 1 (other tracks active); every run rc=0.

Tests: no Rust tests touched; changed lines of existing tests: none; unsafe count unchanged. Containers `swb-ut-*` are `--rm` and gone. Tracked `ci-logs/ut-udp-*` restored with `git checkout`.
