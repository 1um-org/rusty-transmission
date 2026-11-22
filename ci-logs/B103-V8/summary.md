# B103-V8: HK-35 held probe vs dual-stack "::" bind, IPv6 container

Setup: network swb-v6 (fd42:b103::/64, --ipv6), dev image, no caps, no sysctl; if_inet6 shows lo, fe80 and fd42:b103::2 on eth0 (build.log). Debug build of B103-int 9fe2fd69, `--exact --nocapture`, 20 runs per set; scripts: stress-debug.py (debug-exe variant of scripts/port-steal-stress.py; skip = any "skipped" line), run.sh. Stress = 4 threads binding 127.0.0.1:0 listeners (2.5 M / 1.3 M opened; none was connected to, so accepted_closed=0).

| set | runs | fail | skip-line runs |
|---|---|---|---|
| a48 no stress | 20 | 0 | 0 |
| w18 no stress | 20 | 0 | 0 |
| a48 stress | 20 | 0 | 0 |
| w18 stress | 20 | 0 | 0 |

Mean run 20.5 s (a48), 10.5 s (w18) under heavy host load. Result: the held SO_REUSEADDR 0.0.0.0:port probe does not block the "::" / "::1" bind; the a48 body ran every time (no skip line).

"::" / "::1" bind addresses in rw31d_*.rs: only a48 (rw31d_access.rs, "::" twice) and w18 (rw31d_web_listener.rs, "::1"). Every other rw31d test uses the default bind or unix:; so no other test needed a separate run (the first runs of a48/w18 are covered above). Other "::" hits are Host-header/URL parser strings, not binds.
Logs: nostress.log, stress-a48.log, stress-w18.log, build.log, summary.txt per label dirs.
