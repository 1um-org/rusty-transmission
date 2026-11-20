# B83 HK-29: swarm addroute DNS race (worker 85-3)

## Cause
In the C77 gate runs (rounds 1-3 and step 2) `docker/swarm/daemon-entry.sh` ran `python3 /swarm/addroute.py tracker`, and the pre-HK-26 `addroute.py` did one `socket.gethostbyname("tracker")` (line 17). `scripts/swarm.sh` starts all five containers at once with `compose up -d`. A daemon container can run before the stack DNS answers for the peer name (the peer container is not yet attached), so the lookup raised `gaierror -3 Temporary failure in name resolution`. `set -e` in the entry script then ended the container with exit 1 and no daemon ran. The same error then showed in the driver as `ref2 not ready after 60s`.

## Evidence
- Commit check: 6c6e515e (HK-26, polls getaddrinfo with a 60 s deadline) is NOT an ancestor of any commit C77 ran on: `git merge-base --is-ancestor 6c6e515e <c>` is false for 781c5593 (r2), 85de65ce (r3), 14f52d22 (r4), fba1b779, fb05e43e, ff9aa88b, 3df031c6 (step 2). It is an ancestor of 25902279. So the C77 failures ran the pre-HK-26 code.
- Log line: ci-logs/swarm-C77-u7-enc-control-seeddial.attempt1.log and swarm-C77s2-u7-pex-rs-receives-FIRST.log show `File "/swarm/addroute.py", line 17 ... socket.gethostbyname(host)` then `gaierror: [Errno -3]`. Line 17 is the one-shot call removed by HK-26.
- The failure was common, not rare: the traceback appears in 10 of 52 logs of C77r3, 7 of 51 of C77r2, 10 of 54 of C77s2 (223 swarm logs in ci-logs hold it). Most of these passed because `compose run driver` restarts the daemon containers that exited in the first start (`finished-at` set, exit 1 in the container-state block, DNS ready by then). The three C77 failures are the runs where that second start did not rescue it.
- After HK-26: 0 of 32 B83 logs below contain the traceback, and no daemon container has a finished-at time (no failed first start).

## Does a race remain with HK-26?
No race found. HK-26 retries on every `socket.gaierror` (EAI_AGAIN and EAI_NONAME alike) every 0.2 s for up to 60 s, which is as long as the driver waits for the daemons (`wait_ready` 60 s). A peer name that exists only after the tracker container starts is registered within about a second. The address returned is the peer's current network address; there is one network per run, torn down with `-v`, so no stale address exists. Other exception types are not expected from getaddrinfo (gaierror is the only one it raises for lookup failures); the netlink part after it does not depend on DNS. A deadline miss exits with a clear message instead of an opaque traceback. No harness change is needed.

## Change
None. Record only (commit "B83 swarm DNS race: cause recorded, no change needed"). Product code and harness unchanged.

## Runs (tree 25902279 plus this note; release daemon built from it; compose project swb; heavy slot heavyB5 taken for every run)
Warm-up runs 1-4 (not counted; run 2 started at load 21.16, above the limit of 20, so it is excluded) all passed: ci-logs/swarm-B83-dns-summary.txt. Runs 5-24 are 20 in a row, all PASS (logs ci-logs/swarm-B83-dns-u7-pex-rs-receives-<n>.log; summary ci-logs/swarm-B83-dns-summary.txt). Where the load was above 20 the script waited (30 minute limit) and started below 20.

| run | 1-min load at start | seconds | verdict |
|---|---|---|---|
| 5 | 16.60 | 45 | PASS |
| 6 | 16.55 | 44 | PASS |
| 7 | 18.60 | 45 | PASS |
| 8 | 19.85 | 45 | PASS |
| 9 | 19.76 | 51 | PASS |
| 10 | 19.14 | 45 | PASS |
| 11 | 18.94 | 47 | PASS |
| 12 | 15.68 | 46 | PASS |
| 13 | 15.15 | 44 | PASS |
| 14 | 10.16 | 45 | PASS |
| 15 | 12.89 | 45 | PASS |
| 16 | 12.69 | 44 | PASS |
| 17 | 13.41 | 45 | PASS |
| 18 | 16.90 | 44 | PASS |
| 19 | 19.44 | 45 | PASS |
| 20 | 19.53 | 44 | PASS |
| 21 | 19.54 | 45 | PASS |
| 22 | 18.34 | 44 | PASS |
| 23 | 15.94 | 45 | PASS |
| 24 | 19.75 | 45 | PASS |

Caveat: the C77 gate saw 3 failures in about 104 scenario runs, so 20 clean runs alone would have a 54 % chance even at the old rate. The code-path match, the commit check and the 0 failed first starts in 34 runs (against 7 to 10 per 52 before) are the stronger evidence.

## Other scenarios (5 runs each)
| scenario | run | load | seconds | verdict |
|---|---|---|---|---|
| u7-enc-control-seeddial | 1 | 17.42 | 284 | PASS |
| u7-enc-control-seeddial | 2 | 5.65 | 286 | PASS |
| u7-enc-control-seeddial | 3 | 2.99 | 283 | PASS |
| u7-magnet-rs-to-ref | 1 | 7.28 | 62 | PASS |
| u7-magnet-rs-to-ref | 2 | 4.82 | 62 | PASS |
| u7-magnet-rs-to-ref | 3 | 6.93 | 64 | PASS |
| u7-magnet-rs-to-ref | 4 | 4.05 | 64 | PASS |
| u7-magnet-rs-to-ref | 5 | 3.02 | 65 | PASS |
| u7-enc-control-seeddial | 4 | 2.88 | 285 | PASS |
| u7-enc-control-seeddial | 5 | 2.56 | 263 | PASS |
