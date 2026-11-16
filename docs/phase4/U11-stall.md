# U11a: soak stall (rs2, L05) - reproduction and review

Worker U11a, Phase 4. Inputs: `docs/phase4/U6-soak-results.md` section 8.5, `handover/phase-4-wip.md` row U11.

## 0. Result

- Reproduced: yes, as a symptom. A Rust leecher with a download limit on (alt-speed 6000 KB/s) and uTP on shows the soak's signature: many seconds with no progress, `rate_download` of 1.5 to 3 MB/s that does not decay, `downloaded_ever` and `left_until_done` frozen (often a few blocks of one piece), both seeders connected and unchoked, and the seeders' upload counters running ahead of what the leecher accepts. Clean side-by-side with the limit fixed on and uTP on (section 3.1): 18 of 35 Rust runs and 16 of 31 C++ runs contain a gap of 25 s or more without progress, the median 96 MiB download takes 182 s (Rust) and 188 s (C++) instead of 27.7 s with TCP, the worst run 527 s and 517 s. With the limit toggled on a random leecher every 4 to 20 s on an overloaded host, 6 of 536 Rust runs and 6 of 214 C++ runs are flagged (no progress for 25 s).
- Not a Rust defect. The C++ 4.1.4 reference daemon, built into the same images and run side by side against the same two seeders, shows the same stalls and the same tail (section 4). No divergence from upstream was found in the request, endgame, timeout, cancel, choke, disconnect, wishlist, bandwidth, peer-io and uTP glue code (section 5). So the Rust port is a faithful translation of a defect that 4.1.4 itself has.
- Cause: with uTP and a download limit, libtransmission reads incoming data in the 500 ms bandwidth pulse, not in the uTP callback, and calls `utp_read_drained()` only from the callback (peer-io.cc:743-756). When the receive window has closed no more data arrives, the callback never runs again, libutp is never told that the buffer drained, and its sender waits for its own zero-window timer, 15 s (`zerowindow_time = now + 15000`, `third-party/libutp/utp_internal.cpp:2156-2158`; the 15 s gaps and their multiples are what the traces show). Adding the missing call to the pulse path in Rust (experiment only, reverted) cut the median of a limited 96 MiB download from 182 s to 45 s and the worst case from 527 s to 182 s; a few slow runs remain, so it is the main cause, not the only one.
- Under PLAN section 3 rule 4 and RULEBOOK section 3.2 upstream bugs are translated faithfully and never fixed here. No Rust code was changed; there is no fix commit and no regression test to write. The bug is logged as UB-peer_io-001 in `UPSTREAM_BUGS.md`; a fix is a Phase 6 candidate (section 6).
- Effort: about 3 h wall, 28 compose projects (4 leechers each, 2 seeders), 1568 leech runs of 96 MiB (Rust 1267 with the soak binary, HEAD and experimental builds; C++ reference 301), 7 builds in the dev image.


## 1. What the soak data says (re-read, with the tracker log and the driver log)

The failure in section 8.5 was described as "128 KiB left, no bytes for 2 min 18 s". Re-reading `target/soak/logs/tracker.log` for ih `8e9e3d2369c3` (L05, 96 MiB, 2048 KiB pieces, so 49 pieces, 128 blocks per full piece) shows more:

- rs2 started the leech at 03:11:23Z and needed more than 468 s. A healthy rs2 leech of the same torrent took 16.7 s (03:57:40Z). Its announced `down` counter moved in whole multiples of 2 MiB per 30 s: 12.6 MB, 69.2 MB, 83.9 MB (03:12:53Z), 83.9 MB (03:13:23Z), 83.9 MB (03:13:53Z), 83.9 MB (03:14:23Z, left 14.7 MB), 88.1 MB, 92.3 MB, 92.3 MB, 96.5 MB, 98.6 MB (03:16:53Z, left 131072) and then no change until the driver gave up at 03:19:11Z. So there were at least two stalls of 60 s or more before the one that was reported, and the download was crawling the whole time (96 MiB in 468 s).
- The seeders sent far more than rs2 accepted. ref2 `up` for L05 went from 0 (03:11:20Z) to 127.3 MB (03:19:20Z). rs1 sent 55.0 MB before its torrent was stopped and restarted by the driver's VERIFY at 03:13:55Z and 3.1 MB afterwards. Together 185.4 MB sent for 100.5 MB accepted: 85 MB (46 %) was duplicate data. ref2's counter kept growing by 6.5 MB per 30 s while rs2's `down` counter stood still, in bursts of about 3.2 MB (200 blocks).
- rs1 sent nothing for L05 after 03:15:56Z (counter 3099033 flat); ref2 carried the rest.
- This explains the figure that looked contradictory: the RPC `rate_download` of 1548287 B/s is the torrent's piece-data speed. In `read_piece_data` (peer-msgs.cc, same in peer_msgs.rs) a block we already have returns `ReadState::Err` with `len`, and `tr_peerIo::can_read_wrapper` calls `notify_bandwidth_consumed(TR_DOWN, piece, true, now)` for it. So duplicate blocks feed the piece speed but not `downloaded_ever`, `left_until_done` or the announcer's `down`. A stall in which the seeders keep sending already-owned blocks shows exactly "no progress, rate about 1.5 MB/s". It is a duplicate flood, not a stale rate figure.
- rs2 had alt-speed on (6000 down / 4000 up KB/s) from 03:06:49Z to 03:27:18Z, which covers the whole run.
- The soak was slow under download limits for every daemon, not only for rs2. Join of `LEECH ok` lines of the L class (32 to 128 MiB) with the `LIMITS` timeline in `target/soak/driver.log` (a run counts as limited when a download limit or alt-speed was active at its start or its end):

| daemon kind | state | runs | median MiB/s | below 1 MiB/s | below 0.5 MiB/s |
|---|---|---|---|---|---|
| reference | no download limit | 43 | 4.85 | 0 | 0 |
| reference | download limit on | 45 | 1.98 | 10 | 4 |
| Rust | no download limit | 44 | 3.70 | 0 | 0 |
| Rust | download limit on | 45 | 1.66 | 16 | 10 |

  The reference's slowest L run took 348 s (ref1, L07, 128 MiB, deadline 564 s), so only the deadline separated it from a "failure". Every run below 1 MiB/s, in both kinds, happened under a download limit. Rust is somewhat worse in the tail (10 against 4 below 0.5 MiB/s, Fisher exact p = 0.14, not significant).

## 2. Reproducer

Files (all new): `docker/u11/compose.yml`, `docker/u11/daemon-entry.sh`, `tools/u11/stall.py`, `scripts/u11.sh`. Internal network only (`internal: true`, checked after start), every project name starts with `u11`.

- One project: tracker, ref1 (C++ reference, seeder), rs1 (Rust, seeder), rsl1..rsl4 (leechers, Rust or, with `LEECH_IMAGE` and `LEECH_BIN`, the C++ reference), driver. The settings are the soak's (`docker/soak/settings.json`: uTP on, PEX on, 240 peers, queueing off) and the same dead-end route for uTP.
- Every leecher has its own 96 MiB single-file torrent with 2048 KiB pieces (L05 of the soak), seeded complete by ref1 and rs1. A leecher adds it, waits, checks size and `corrupt_ever`, removes it with data and starts again. The driver flags a stall when `downloaded_ever` and `left_until_done` do not change for 25 s while the torrent is downloading (the soak's L05 stall was 138 s), dumps the torrent, its peers, the seeders' view and the last 400 one-second samples to `<tag>-stall-<daemon>-<n>.json`, saves the leecher and seeder logs and keeps watching for 300 s.
- Chaos (`U11_CHAOS`): `alt` (alt-speed 6000/4000 toggled on and off on a random leecher every 4 to 20 s), `altfix` (alt-speed on from the start, no toggling), `seedlim` (random upload limits on the seeders), `flap` (a seeder stops and starts the torrent while a leecher is at 50 % or more), `ops` (verify, stop/start and remove/re-add with data kept on a seeder while a leecher downloads, as the soak driver does), `noise` (small side torrents added and removed on the leecher), `tstop`. `U11_UTP=0` disables uTP everywhere.
- Usage: `U11_CHAOS=alt LEECH_LOG_LEVEL=trace scripts/u11.sh up u11a target/<dir with transmission-daemon>`, `scripts/u11.sh status u11a`, `scripts/u11.sh down u11a`. Logs of finished projects are in `target/u11/<project>/{logs,out}`; the summaries are in `ci-logs/u11-p4-<project>-*`.

Binaries: `target/u11-bin-soak` is the frozen pre-U10d soak binary (`target/soak-bin/transmission-daemon`), `target/u11-bin-head` is a fresh release build of HEAD (`CARGO_TARGET_DIR=target/linux-u11`, built in the dev image).

## 3. Results

### 3.1 Clean side-by-side (moderate host load, 3 to 5 projects at a time, same time, same seeders, 96 MiB, 2048 KiB pieces)

`U11_CHAOS=altfix` (alt-speed 6000/4000 KB/s on from the start), `scripts/u11.sh up` with the HEAD binary (`target/u11-bin-head`) for the seeders. "No-progress gap" is the longest time in one run without a change of `downloaded_ever` or `left_until_done`; the first 10 s of every run (wait for the seeder's first unchoke) are a gap of about 10.5 s by design.

| project | what | runs | median s | p90 s | max s | runs >60 s | runs >100 s | max no-progress gap s | gaps >=25 s |
|---|---|---|---|---|---|---|---|---|---|
| u11x1 | Rust HEAD, uTP, alt-speed 6000 KB/s fixed on | 35 | 182.2 | 420.4 | 526.8 | 32 | 21 | 126.8 | 18 |
| u11x2 | C++ 4.1.4 reference, same | 31 | 188.2 | 414.6 | 516.6 | 28 | 22 | 122.8 | 16 |
| u11x5 | Rust HEAD + experimental utp_read_drained in the pulse path, same | 80 | 45.3 | 92.6 | 182.0 | 32 | 7 | 74.0 | 6 |
| u11x3 | Rust HEAD with RequestTimeoutSecs 100 (experiment), same | 6 | 188.4 | 362.9 | 362.9 | 6 | 6 | 68.5 | 6 |
| u11z | Rust HEAD, TCP only (uTP off), alt-speed fixed on | 8 | 27.9 | 29.2 | 29.2 | 0 | 0 | 12.1 | 0 |
| u11y | C++ reference, TCP only, alt-speed fixed on | 24 | 27.7 | 27.7 | 28.7 | 0 | 0 | 11.6 | 0 |
| u11t | Rust, TCP only, alt fixed on (ran during the overload) | 12 | 64.2 | 144.4 | 144.4 | 7 | 2 | 14.6 | 0 |
| u11b1 | Rust HEAD, no limit, uTP | 32 | 13.1 | 14.1 | 14.6 | 0 | 0 | 12.6 | 0 |
| u11b2 | C++ reference, no limit, uTP | 32 | 13.1 | 13.6 | 14.6 | 0 | 0 | 12.1 | 0 |
Mann-Whitney u11x1 vs u11x2: P(first slower)=0.46, two-sided p=0.6208 (n=35,31)
Mann-Whitney u11x1 vs u11x5: P(first slower)=0.89, two-sided p=0.0000 (n=35,80)
Mann-Whitney u11x2 vs u11x5: P(first slower)=0.89, two-sided p=0.0000 (n=31,80)

Reading:
- No limit: Rust and C++ identical, 13.1 s (10.5 s of that is the first unchoke).
- Limit on, TCP only: Rust and C++ identical, 27.7 s (the limit's 17 s plus the 10.5 s). The limiter itself is faithful.
- Limit on, uTP on: both are slow with a heavy tail and long gaps. Rust median 182.2 s, C++ median 188.2 s, worst 527 s and 517 s, longest gaps 127 s and 123 s (Mann-Whitney x1 against x2: p = 0.62). Both would have missed the soak's 468 s deadline. Rust is not worse.
- A longer request timeout (100 s instead of 25 s, experiment on Rust) does not help (x3), so the 25 s RequestTimeoutSecs is not the cause.
- The experimental `utp_read_drained()` call in the pulse path (x5) helps a lot but not completely.

### 3.2 Earlier runs under an overloaded host (alt-speed toggled every 4 to 20 s)

The first 19 projects were started with a `scripts/u11.sh down` that silently failed (compose needed `RS_BIN` and the error was sent to /dev/null; fixed in the script), so up to 19 projects with 4 leechers each and 2 seeders ran at once for about 30 minutes (host load average 10 to 14 on 10 cores). Everything in this table is therefore under heavy CPU starvation and is only used for the qualitative and the side-by-side comparison; the rates are not comparable with the soak's.

| group | projects | runs ok | stalls flagged (no progress for 25 s) | runs over 60 s |
|---|---|---|---|---|
| Rust, alt-speed toggling (soak binary and HEAD) | u11c u11d u11g u11l u11p u11q | 536 | 6 | 205 |
| Rust, alt-speed toggling plus seeder churn (seedlim, flap, noise, ops) | u11a u11b u11e u11f | 346 | 6 | 172 |
| C++ reference, alt-speed toggling | u11i u11k u11n u11o | 214 | 6 | 124 |
| Rust, no chaos | u11h | 147 | 0 | 21 |

All groups show the same pathology, in about the same proportion, and the C++ reference stalls as often as Rust (2.8 % of 214 runs against 1.1 % of 536 flagged, Fisher p = 0.11). The flagged C++ stalls (`target/u11/u11i`, `u11k`) have the same signature as the Rust ones: frozen `left_until_done` with 0 to 3 MB/s of `rate_download`, a few blocks to a few pieces left.

### 3.3 Mechanism, from a trace-level run (`target/u11/u11g/out/u11g-stall-rsl2-1.leech.log`, 17 MB, Rust HEAD, trace)

Per-second counts (`python3 tools/u11/trace_gaps.py <log> L02.bin`; the tables of 3.1 and 3.2 come from `python3 tools/u11/summarize.py`) of requests sent, cancels sent, blocks accepted and blocks discarded as duplicates (`got completed block`) for one 96 MiB leech:

```
sec  9-12: 5000 requests sent (2190 in one second), 1158 blocks accepted at about 370/s (the 6 MB/s limit)
sec 13-34: no block at all, no request, both peers silent (22 s)
sec 35-38: 3700 cancels (every request older than 25 s times out), 4500 re-requests; sec 35-42: blocks flow again at the limit
sec 43-59: silent again (16 s); sec 60-64: 2000+ cancels and re-requests
sec 65-92: 1730 duplicate blocks arrive (answers to requests we had cancelled or re-issued), few new blocks
```

- Requests per peer reach 1800 to 2000 (`reqq` 2000, `RequestBufSecs` 10 s times the piece speed) before the limit is felt.
- Over the whole leech: 12631 requests for 6145 blocks, 8019 cancels (989 of them for blocks that had just arrived from the other peer, the rest request timeouts), 0 requests for a block we already had, 9 `fext-reject` (all in the last second), no choke. So the wishlist never offered an owned block: the "stale unrequested" livelock suspected from the code is not what happens. In another limited run (`U11DIAG`, u11p) 1997 of 2035 cancels were timeouts.
- The silent stretches are not the leecher refusing to read: during them the bandwidth pulse keeps running (45 pulses in 22 s) and no uTP read callback fires, so nothing arrives. With TCP the same limit gives a smooth 6 MB/s (z, y). The seeders have 2000 requests queued each but are not sending: the receive window the leecher advertises is zero, and the sender's zero-window timer is 15 s.
- A duplicate block is `ReadState::Err` in `read_piece_data` (peer-msgs.cc, same in Rust). The caller's loop (`can_read_wrapper`) records `err = true`, stops this pass, and counts the payload as piece data. That is why `rate_download` stays at 1.5 to 3 MB/s while `downloaded_ever`, `left_until_done` and the announcer's `down` stand still, and why the seeders' `uploaded` counters run ahead of the leecher's `downloaded` (soak: 185 MB sent for 100 MB accepted).
- Each leech is a cycle of "burst, silence until the window reopens or the 25 s request timeout fires, mass cancel and re-request, duplicate flood". Seeder-side churn (verify, stop/start, re-add of the seeded torrent, as the soak driver does every few seconds) lengthens it: the leecher's peers disconnect, reconnect with the usual back-off, and the request queue is lost.

### 3.4 Experiments (all reverted; the diff is `ci-logs/u11-p4-diag.patch` and `ci-logs/u11-p4-drained.patch`)

| experiment | result |
|---|---|
| `U11DIAG` counters in `peer_msgs.rs`/`peer_mgr_wishlist.rs` (requests, cancels, timeouts, duplicates, rejects, resets of owned blocks) at debug level | timeouts 1997 of 2035 cancels, 886 duplicates, 0 rejects, 0 owned-block resets per leecher process (u11p, alt-speed toggling) |
| `RequestTimeoutSecs` 25 to 100 (x3, 6 runs) | median 188 s, no better |
| `utp_read_drained()` after the pulse-driven `can_read_wrapper` in `try_read` (x5, 80 runs) | median 45.3 s, p90 92.6 s, max 182 s, 7 runs over 100 s, against x1 (same time, same seeders, 35 runs) median 182 s, p90 420 s, max 527 s, 21 runs over 100 s (Mann-Whitney p < 0.0001) |
| uTP off, limit on | smooth, identical to C++ (27.7 s) |

## 4. Why this is not a Rust divergence, in one place

- Same symptoms, same frequency, worse tail on the C++ 4.1.4 reference in the same compose projects (3.1, 3.2) and in the soak itself (ref1 L07 348 s, ref2 L02 0.25 MiB/s: section 1).
- TCP with a limit and uTP without a limit are identical in Rust and C++ (3.1), so the limiter, the request logic and the wishlist behave the same.
- All soak runs below 1 MiB/s, Rust and reference, happened under a download limit (section 1).

## 5. Code review against upstream (item 2 of the task)

Read side by side, Rust against `upstream/libtransmission/` (4.1.4), nothing diverges:
- `peer-mgr-wishlist.cc`: `Candidate`, `requested_block_span` (both erase bounds of the descending set, checked case by case against the `Bound::Included/Excluded` ranges), `reset_block`, `reset_blocks_bitfield`, `client_got_block`, `peer_disconnect`, `got_bad_piece`, `candidate_list_upkeep` (existing/new/removed candidate branches, previous/next span shrink and restore), `resort_piece` (both rotate directions), `next`, `compare`, observer wiring (all 15 tags). Only known deviation: `unreq.last().unwrap()` on an empty set panics where C++ is undefined behaviour (UB-peer_mgr_wishlist-001); never hit in 1568 runs.
- `peer-msgs.cc`: `request_blocks`, `check_request_timeout` (sort, superseded entry, inactive entry, timeout), `cancel_block_request`, `maybe_cancel_block_request`, Choke (non-fext clears active requests and the timeouts), FextReject, Piece / `read_piece_data` / `client_got_block` (duplicate and unwanted block paths), `max_available_reqs` (rate, torrent limit, session limit, floor 32, ceil `reqq`), `maybe_send_block_requests`, `pulse`, `can_read` message framing.
- `peer-mgr.cc`: `peer_callback_common` (SentRequest, GotRej, GotBlock in the same order: `cancel_all_requests_for_block` before `got_block.emit` before `on_block_received`), `remove_peer` (`peer_disconnect` emitted with `has()` and `active_requests`), `cancel_all_requests_for_block` / `maybe_send_cancel_request` (`addr_eq` against the muted peer), `bandwidth_pulse`.
- `peer-common.h` event constructors (`SentRequest`, `SentCancel`, `GotRejected`) and `block-info.h` `byte_loc` / `piece_loc` round trip; `bandwidth.cc` (`get_speed` including the `cache_time_` cache, `allocate_bandwidth`, `phase_one`, `allocate`, `clamp`, `notify_bandwidth_consumed` with the raw/piece split); `peer-io.cc` (`can_read_wrapper` loop and the uTP clause, `try_read`, `event_read_cb`, the uTP callbacks), `peer-socket.cc` and `tr-buffer.h` `try_read` / `add_socket` / `reserve_space`, `tr-utp.cc` and `tr-udp.cc` (`event_callback`, deferred acks, 50 ms timer), `session.cc` `update_bandwidth` / `active_speed_limit`.
- Rate figures: `rate_download` is `torrent->bandwidth().get_piece_speed(now, TR_DOWN)` (torrent.cc:1316), which includes bytes of blocks that are then discarded as duplicates (see 1). No stale-cache path: `get_speed` recomputes whenever `now` changes.
- Endgame: 4.1.4 has no endgame mode; the last blocks are requested through the same wishlist (`unrequested`), so nothing to compare.

## 6. Verdict and what is left

- Verdict: unreproduced as a Rust-only defect; reproduced, on both implementations, as an upstream 4.1.4 defect (stall of limited uTP downloads). The soak's single Rust failure was the tail of this defect (alt-speed on from 03:06:49Z, uTP on, 8 min for 96 MiB; the reference had a 348 s run for 128 MiB and ref2 0.25 MiB/s).
- `UPSTREAM_BUGS.md`: UB-peer_io-001 appended (status confirmed-upstream).
- No change to Rust sources, no DEVIATIONS row, no regression test (nothing to fix under the faithful-translation rule).
- Phase 6 candidate fix (owner decision, not applied): call `utp_read_drained(socket)` after any read pass that drains `inbuf_` in `tr_peerIo::try_read` (the experiment is `ci-logs/u11-p4-drained.patch`), and review the 25 s request timeout and the 2000-deep request queue under a limit (residual slow runs: 7 of 80 over 100 s with the call).
- If that is done, a regression test would be a swarm scenario (`tools/swarm/scenarios.py`, or `scripts/u11.sh` with `U11_CHAOS=altfix`): uTP on, one 96 MiB torrent seeded by a reference and a Rust daemon, a Rust leecher with `alt_speed_down` 6000 KB/s, 8 rounds. It should assert that no round takes longer than 100 s and that after the first unchoke no round has a window of 30 s without growth of `downloaded_ever`. It fails on every commit up to and including HEAD `b8907af` (x1: 21 of 35 rounds over 100 s, 18 of 35 with a gap of 25 s or more) and passes with the experimental call only if the residual tail is also fixed (x5: 7 of 80 over 100 s), so the threshold has to be chosen with the fix in hand. The same scenario run against the C++ reference is the control: it fails in the same way (x2: 22 of 31 over 100 s).
- Also worth keeping: the soak driver's L-class deadline of `180 + 3 s/MiB` is too tight for a limited uTP leech; a limit state should either extend it or be excluded from the failure count.

## 7. Files

- `docker/u11/compose.yml`, `docker/u11/daemon-entry.sh`, `tools/u11/stall.py`, `scripts/u11.sh`: the reproducer; `tools/u11/summarize.py`, `tools/u11/trace_gaps.py`: result tables and trace analysis.
- `docs/phase4/U11-stall.md`: this file.
- `ci-logs/u11-p4-*`: build logs, per-project driver logs and counters, `u11-p4-summary.log` (the tables above and the trace analysis), `u11-p4-diag.patch`, `u11-p4-drained.patch`.
- Raw per-project logs, stall dumps (`*-stall-*.json`, `.leech.log`): `target/u11/<project>/{logs,out}` (not committed, 15 to 20 MB each for trace runs).
- `UPSTREAM_BUGS.md`: UB-peer_io-001.
