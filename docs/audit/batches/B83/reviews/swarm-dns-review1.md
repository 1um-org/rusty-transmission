# B83 HK-29 swarm DNS race: review 1 (85-R5)

Commit under review: 40662266 (branch B83-W), "B83 swarm DNS race: cause recorded, no change needed". Read-only review: no build, no Docker.

## Verdict: ACCEPT
One optional nit, which does not block (N1 below).

## (1) Were the C77 failures on pre-HK-26 code?
- `git merge-base --is-ancestor 6c6e515e <c>` is false (rc 1) for 781c5593 (r2), 85de65ce (r3), 14f52d22 (r4 port base), fba1b779 (r4 code head), fb05e43e, ff9aa88b, 3df031c6 (C77-S2 head), and true for 25902279. I also checked every 8-hex commit id named in docs/audit/batches/C77/* and handover/coord-77.md: none has 6c6e515e as an ancestor.
- Content check: `tools/swarm/addroute.py` at 781c5593, 85de65ce, 14f52d22, fba1b779 and 3df031c6 still has the one-shot `gethostbyname`. At 25902279 it does not.
- Traceback match: ci-logs/swarm-C77-u7-enc-control-seeddial.attempt1.log:159-162 and swarm-C77s2-u7-pex-rs-receives-FIRST.log:155-176 show `File "/swarm/addroute.py", line 17` / `gw = socket.inet_aton(socket.gethostbyname(host))` / `gaierror: [Errno -3]`. That is exactly line 17 of `git show 6c6e515e^:tools/swarm/addroute.py`. In the FIRST log all four daemons exited with exit=1 at 16:53:55Z, before the HK-26 commit time (15:17 -0300 = 18:17Z), and the driver then failed `ref1 not ready after 60s: <urlopen error [Errno -3]>`. This matches the cause the note gives.
- HK-26 (tools/swarm/addroute.py:22-31 at 25902279): it polls `getaddrinfo` every 0.2 s on any `socket.gaierror` until a 60 s deadline, then exits 1 with a clear message. daemon-entry.sh:21 calls it under `set -e`. The deadline is the same as the driver's `Daemon.wait_ready` default of 60 s (swarm.py:177).

## (2) Remaining one-shot name lookups in the swarm harness (tree 40662266)
None of them runs at container start, and none is in a daemon or service entrypoint. daemon-entry.sh:21 is the only start-time lookup, and it is now the HK-26 loop. tracker.py and webseed.py resolve no names (they bind 0.0.0.0; they only `inet_aton` and `sendto` client addresses). scripts/swarm.sh does no lookups. The driver-side one-shots that remain:

| file:line | lookup | risk |
|---|---|---|
| tools/swarm/swarm.py:115 (`Daemon.resolve`, called at swarm.py:343 and scen_u8.py:1030) | `gethostbyname(daemon)` | Low. It runs only right after `wait_ready` has reached the same name over HTTP, so the name has just resolved. |
| tools/swarm/scen_u7.py:142 / 147 / 151 / 155 (`http_json`, `ws_*`; first call `ws_reset` at scen_u7.py:759) | urlopen `webseed:8080` (getaddrinfo), no retry | Low. compose run starts webseed before the driver, and the first call comes after tracker and daemon readiness (seconds later). This is the only place where a peer container's first DNS use is not polled. |
| tools/swarm/scen_u7.py:862 (`dhtlab:7000` stats) | urlopen, no retry | Low. Same argument as webseed. |
| tools/swarm/dhtlab.py:102, tools/swarm/scen_u8.py:1143 | `gethostbyname(gethostname())` | Very low. The container's own name comes from /etc/hosts, not from the embedded DNS. |
| tools/swarm/swarm.py:75 (Rpc.raw), swarm.py:202/207 (Tracker) | urlopen | None at start: wrapped by `wait_ready` retries (swarm.py:176-183, 213-221). |

The webseed and dhtlab first calls could be wrapped in the same retry, but that is optional hardening. No failure of this kind has been seen, so HK-29 does not need it.

## (3) Do the runs count?
- Every one of the 34 committed logs has the header `# git 25902279` and `udp-route=1` (so the addroute path ran). That matches the B83 base. The runs took place 18:46-20:01Z, before the 40662266 commit (20:02Z).
- Runs 5-24 of u7-pex-rs-receives: 20 in a row, all PASS, no gaps in the summary, 1-minute load at start 10.16-19.85 (all below 20). Warm-up runs 1-4 also passed; only run 2 started above 20 (21.16) and is excluded. Every run counted is recorded with its load.
- In all 34 logs: 0 contain `addroute.py`, `gaierror` or `Temporary failure`. In every container-state block, tracker, ref1, ref2, rs1 and rs2 are `running exit=0` with no finished-at time, so no first start failed. Against the old rate of 7-10 failed first starts in about 52 logs, that is strong evidence. The note itself says 20 passes alone would be weak (about 54 %).

## Nits (non-blocking)
- N1: in swarm-dns-race.md, "Evidence" says "0 of 32 B83 logs" and "Caveat" says "0 failed first starts in 34 runs". The commit holds 34 logs (24 + 5 + 5). Change 32 to 34.
