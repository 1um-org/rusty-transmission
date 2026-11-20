# HK-26 note: addroute.py waits for name resolution (B81, worker 81-2)

Change: tools/swarm/addroute.py replaced `socket.gethostbyname(host)` by a poll of `getaddrinfo` (IPv4, 0.2 s step) that proceeds at the first success and, after ADDROUTE_DNS_DEADLINE seconds (default 60), prints `addroute: cannot resolve ... before the deadline` to stderr and exits 1. No fixed sleep, no scenario retry. Other files unchanged (the failing call was only in addroute.py; daemon-entry.sh `set -e` already fails the container on exit 1). Deadline path checked on the host: `ADDROUTE_DNS_DEADLINE=1 addroute.py nosuch.invalid` -> rc 1 with that message.

Acceptance (release daemon built from this worktree, `PROJ=swb LOG_SUFFIX=-B81-hk26-<i> scripts/swarm.sh u7-dht-rs-to-rs`, serial): 10 of 10 PASS, no gaierror in any log.

| i | log | result |
|---|---|---|
| 1 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-1.log | status=PASS rounds=1 passed=1 duration=37.4s |
| 2 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-2.log | status=PASS rounds=1 passed=1 duration=38.7s |
| 3 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-3.log | status=PASS rounds=1 passed=1 duration=38.5s |
| 4 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-4.log | status=PASS rounds=1 passed=1 duration=37.5s |
| 5 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-5.log | status=PASS rounds=1 passed=1 duration=37.2s |
| 6 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-6.log | status=PASS rounds=1 passed=1 duration=38.4s |
| 7 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-7.log | status=PASS rounds=1 passed=1 duration=37.3s |
| 8 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-8.log | status=PASS rounds=1 passed=1 duration=38.0s |
| 9 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-9.log | status=PASS rounds=1 passed=1 duration=38.8s |
| 10 | ci-logs/swarm-p4-u7-dht-rs-to-rs-B81-hk26-10.log | status=PASS rounds=1 passed=1 duration=37.8s |

Non-route scenario: rs-to-ref, ci-logs/swarm-p4-rs-to-ref-B81-hk26-rs-to-ref.log: status=PASS rounds=5 passed=5 duration=67.9s.

Tests: no unit test changed; unsafe count unchanged (Python only).
