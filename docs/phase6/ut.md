# P6 unit UT: explodie.org UDP announce difference (D-603 log)

Verdict: **no Rust-only defect found.** The Rust UDP announcer matches upstream line for line, and on a local UDP tracker with 13 behaviours the reference and the Rust daemon behave the same. The explodie difference in `ci-logs/real-torrent-20261116-091545.log` is explained by a flaky tracker plus an upstream design quirk (below), not by a port error. No Rust code was changed. One upstream quirk is reproduced on both daemons and proposed as an UPSTREAM_BUGS entry (LEAVE).

## 1. Log timeline (only the relevant lines)

| | reference (C++) | Rust |
|---|---|---|
| daemon start (first daemon line) | 12:15:47.16 | 12:17:53.29 |
| UDP DNS results logged | 12:15:47.69 | 12:17:53.80 (coppersurfer 53.99) |
| first announce errors (all dead trackers) | 12:16:18.18 (30.5 s after DNS) | 12:18:24.30 (30.5 s after DNS) |
| second announce errors | 12:17:35.67 (0.17 s before `Pausing torrent`, the stop) | 12:20:09.30 (1 ms before `Pausing torrent`) |
| torrent stopped / daemon end | 12:17:36 / SIGTERM 12:17:52 | 12:20:09 / SIGTERM 12:20:25 |
| run length until stop | 109 s | 136 s |
| explodie lines | none | 12:18:24.298 `IPv4 connection failed (Retrying in 332 s)`; 12:20:09.296 `IPv6 connection failed (Retrying in 20 s)` |

Dead trackers (leechers-paradise, coppersurfer, empire-js): same pattern in both. First error 30 s after start (the 30 s connect TTL), retry 307-359 s (consecutive_failures = 2), second error at the stop with retry 1809-1830 s (failures = 4, the 30-60 min step). Each logged error follows two failures: the scrape failure (silent, fails first in `fail_all`) and the announce failure.

Could the reference simply have stopped before its explodie timeout? **No.** The reference ran 109 s; the 30 s connect timeout that fired for the dead trackers at +30 s would have fired for explodie too. A silent reference means its explodie announce was answered (success is not logged) or never failed.

Rust explodie, in detail: the first error is exactly the dead-tracker pattern (IPv4 connect unanswered for 30 s, failures 2). The second error has "Retrying in 20 seconds", which is `getRetryInterval()` for `consecutive_failures == 1`. The counter can only be 1 after an error if it was 0 before, and it is reset to 0 only by a successful announce or scrape (`announcer.cc:1082`, `:1395`). So explodie did answer the Rust daemon at some time between 12:18:24 and 12:20:09 (the scrape retry 20 s after the first failure is the likely one), which makes it a flaky tracker (first connect lost or answered late, later ones answered), not an unreachable one. The log cannot show more (no trackerStats captured).

## 2. Static comparison, announcer_udp.rs vs announcer-udp.cc 4.1.4

Read in full (announce data, announce/scrape request, `tau_tracker`, session, DNS), plus `tr_udp.rs` `event_callback` and `sendto` vs `tr-udp.cc`, and the session mediator. Findings:

- Constants identical: connection TTL 45 s, connect request TTL 30 s (strict `conn_at + 30 < now`), announce TTL 45 s (`TrAnnounceTimeoutSec`), scrape TTL 30 s (`<= now`), DNS retry 3600 s. No retransmission in either (one lost connect packet fails the whole attempt).
- Transaction ids: random u32, matched by transaction id only, in tracker list order: connect (only when `connecting_at[family] != 0` and id equal), then announces, then scrapes. Source address and port of the reply are not compared (only its address family selects the connect slot). Identical.
- `is_response_message` identical (connect == 16, announce >= 20, scrape >= 20, error >= 8); short packets (< 8) rejected before; anything else dropped. Action 3 text is used as the error message. Announce body needs >= 12 bytes after the header; peers parsed with `from_compact_ipv4` for an IPv4 reply, `from_compact_ipv6` for an IPv6 reply, chosen by the family of the reply's source address. Identical.
- Receive path (`tr_udp.rs` `event_callback`): same dispatch (`buf[0]=='d'` DHT, `n_read>=8 && bytes 0..2 == 0 && buf[3] <= 3` tracker, else uTP), same 8192 buffer, same `fromlen` reuse across the loop. Send path (`sendto`): same family->socket choice, same silent drop of non-loopback sends when no source address exists for the family (this is why IPv6 datagrams to a dual-stack tracker are dropped in a container without IPv6).
- DNS: one `getaddrinfo` per family on a worker (`async_launch` / `std::async`), result polled in `upkeep`; first result only; IPv4-mapped result rejected; a family with no address stays unset. Identical, including the IPv6 lookup failure warning text.
- Announce: one request per family sharing a `tau_announce_data`; first success fires the callback, failures are merged with `compare_failed` and reported when all answered. Identical.
- Differences: only the documented port deviations (`announcer_udp.050/.100/.600` list/raw-pointer walking, `.500` future readiness poll, fmt replacements). Each was read; none changes behaviour. **No behavioural difference found.**

### Upstream quirk found (both daemons)

The connect attempt of one family times out after 30 s and `on_connection_response(..., ERROR)` calls `fail_all`, which fails every pending request of the tracker, including requests of the *other* family that are in flight. For a dual-stack name in a container with no IPv6 source address, the IPv6 connect datagram is dropped by `sendto`, so its attempt always times out at +30 s and kills any IPv4 announce or scrape still waiting at that moment. The IPv4 announce then reports `IPv6 connection failed` although IPv4 works. The next retry is 20-300 s later. This also means that a slow IPv4 tracker (reply after more than about 30 s since the connect) shows as a failure. Reproduced below (slow-announce:35). It is upstream behaviour, not a Rust defect, and it can explain the Rust `IPv6 connection failed` for explodie at the stop (a v6 connect started by the scrape timed out while the stop announce was in flight).

## 3. Local reproduction

New harness (no network: `docker run --network none`, loopback only; `tools/swarm/ut_udp.sh`, `tools/swarm/ut_udp.py`, `scripts/` untouched). Each probe starts one daemon (reference image or Rust debug build in the dev image), a fake BEP 15 tracker on 127.0.0.1:6969, a silent one on 127.0.0.2:6969, and `/etc/hosts` names: `dual.test` = 127.0.0.1 plus 2001:db8::1 (unroutable AAAA, like explodie.org in a container without IPv6), `dead.test` = silent. It adds a generated torrent with one tier per tracker, samples RPC `trackerStats` for 60 s, stops the torrent, and records the tracker's view and the daemon log. Usage: `tools/swarm/ut_udp.sh MODE [--seconds N --after-stop N --hosts dual,dead]`; output `ci-logs/ut-udp-<mode>-{ref,rs}.log`.

Modes run (reference vs Rust, tracker-side events and trackerStats compared after normalising ports, ids, timers):

| mode | behaviour of the fake tracker | result |
|---|---|---|
| normal | immediate, correct | identical (only the order of two lines logged in the same millisecond differs) |
| slow-connect:25 / :35 | connect reply after 25 s / 35 s | identical |
| slow-announce:20 / :50 | announce reply after 20 s / 50 s | identical |
| slow-announce:35 | announce reply after 35 s | identical: **both** report `IPv6 connection failed` at 30 s, announce re-sent at +50 s (the quirk above) |
| drop-connect:1 | first connect swallowed | identical |
| other-port | replies from another source port | identical (source port not checked in either) |
| trailing:0 / :4 | announce/scrape replies with 4 extra bytes | identical |
| conn-trailing | connect reply 20 bytes | identical (ignored in both: needs exactly 16) |
| error | announce answered with action 3 | identical |
| late-connid:5 | connection id valid 5 s, then action 3 | identical |

Real-torrent run (D-19091): UDP tracker failure timing differs from the reference; open finding HK-60 in docs/audit/PLAN-units-hk.md.

Remaining diffs seen are timing races, not behaviour: the scrape result text of the silent tracker is `IPv4 connection failed` or `Could not connect to tracker` depending on whether the scrape's 30 s TTL (`<=`) and the connect's 30 s TTL (`<`) expire in the same second; it flipped between runs in both daemons.

Dual-stack tracker with a working IPv4 side: both daemons announce, scrape and stop without any announce error (normal mode), matching what the reference showed for explodie.

## 4. Fix

None needed. No Rust source, test count or `unsafe` count changed (CI PASSED on the worktree: unsafe 4149 / SAFETY 4137, 0 MISSING; this unit adds no Rust).

## 5. Integrator rows

DEVIATIONS.md: none. LEDGER note: none (no code change; `announcer_udp` unchanged).

UPSTREAM_BUGS.md (append, status confirmed on reference by `tools/swarm/ut_udp.sh slow-announce:35`; LEAVE, translated faithfully; a fix would change tracker behaviour in 4.1.x territory):

```
## UB-announcer_udp-001
- upstream: libtransmission/announcer-udp.cc:424 (on_connection_response ERROR path -> fail_all, called from timeout_requests :540)
- rust: crates/libtransmission/src/announcer_udp.rs (tau_tracker::on_connection_response / fail_all; no anchor, behaviour kept)
- kind: logic
- what: a timed-out connect attempt of one IP family calls fail_all, which fails every pending announce and scrape of the tracker, also those of the other family that are in flight or whose connection id is valid.
- why-bug: on a dual-stack tracker name where IPv6 datagrams are dropped (no IPv6 source address) the IPv6 connect always times out at +30 s and fails a working IPv4 announce with "IPv6 connection failed".
- translated-as: faithful behaviour
- status: confirmed-upstream
```

Proposed `scripts/docker-ci.sh` / swarm step (scripts are not edited by this unit): the probe needs the Rust daemon built for Linux (`target/linux/debug` or `release`) and the two images already used by the swarm. Add after the swarm steps:

```
KINDS="ref rs" RS_BIN="$root/target/linux/release" tools/swarm/ut_udp.sh normal --seconds 45 --after-stop 12 --hosts dual,dead   # expect: no "Announce error" for dual.test in either log
KINDS="ref rs" RS_BIN="$root/target/linux/release" tools/swarm/ut_udp.sh slow-announce:35 --seconds 60 --after-stop 12 --hosts dual   # expect both: annResult 'IPv6 connection failed' (documents UB-announcer_udp-001)
```

(`ut_udp.sh` writes `ci-logs/ut-udp-<mode>-{ref,rs}.log`; compare tracker-side lines of the two files.)

## 6. Evidence

- Logs: `ci-logs/ut-udp-*-{ref,rs}.log` (committed in the worktree).
- CI gate on the worktree (no Rust change): `ci-logs/ci-p6-ut.log` in the main tree.
