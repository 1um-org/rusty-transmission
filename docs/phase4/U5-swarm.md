# Phase 4 U5: swarm base (Docker Compose test swarm, Rust daemon against the C++ reference daemon)

Run 2026-11-16 (host macOS, Docker 29.4.0, Compose v5.1.2, both images aarch64; Rust daemon = `target/linux/release` built from `f4627ae`, reference = `rusty-transmission/reference:4.1.4`). Tool input for the coordinator. Evidence: `ci-logs/swarm-p4-<scenario>.log` (driver output, tracker log, every daemon's log, container exit states), `target/swarm/out/<scenario>.json` (machine readable, per round: timings, per-peer evidence, checks; not committed).

## 1. Summary

- The base works: a fresh stack per scenario (tracker, `ref1`, `ref2`, `rs1`, `rs2`, `driver`) on a network with `internal: true` (checked with `docker network inspect` on every run, recorded in each log), real torrents through a private tracker, SHA-256 of every downloaded file against the source.
- **Five U5 scenarios (TCP, uTP off on both sides, HTTP tracker, five payloads each):** `rs-to-ref` PASS, `ref-to-rs` PASS, `ref-to-ref` PASS, `rs-to-rs` PASS, **`mixed` FAIL (5 of 5 runs)**. The failure is a **Rust daemon crash** (F-U5-1), not a data problem; with the crash avoided by luck (`mixed-nolimit`, 3 of 4 runs) the same topology passes, both seeders deliver to both leechers and all data verifies.
- **Findings:** F-U5-1 (Rust daemon aborts with `RefCell already mutably borrowed`, `bandwidth.rs:1011`, intermittent, any multi-peer transfer; suspected cause: the daemon main thread reads session speeds while the session thread allocates bandwidth), F-U5-2 (the Rust daemon sends a garbage `v` in its extended handshake; every peer shows a garbage `client_name`). No data corruption, no hash mismatch, no Rust-versus-reference slowdown (nothing near 5x).
- Extras beyond the brief: `tracker-smoke` (UDP tracker, BEP 15, and non-compact HTTP) and `tracker-smoke-utp` (the same with uTP on) pass on both daemons; narrowing scenarios `limit-*` and `mixed-nolimit`.

## 2. Architecture

```
docker/swarm/compose.yml        project "swarm"; one network "swarm" (internal: true); named volumes per daemon (/cfg, /dl)
docker/swarm/settings.json      static daemon settings (copied to /cfg/settings.json at container start)
docker/swarm/daemon-entry.sh    entry point of every daemon: install settings, [optional dead-end route], exec <daemon> -f -g /cfg
tools/swarm/tracker.py          private tracker (python3 stdlib), HTTP + UDP on 6969, logs every announce and scrape
tools/swarm/swarm.py            library + CLI of the driver (RPC, payloads, transfer round, verification, scenario runner)
tools/swarm/scenarios.py        the scenarios and the payload catalogue
tools/swarm/addroute.py         rtnetlink default-route helper (see 2.4)
scripts/swarm.sh                host script: up, run scenario(s) in the driver, collect logs, down (always)
```

- **Services.** `tracker` (reference image, runs `tracker.py`), `ref1`/`ref2` (reference image, `/usr/local/bin/transmission-daemon -f -g /cfg`), `rs1`/`rs2` (dev image, release binaries from `target/linux/<profile>` mounted read-only at `/rt`, same command, `RUST_BACKTRACE=1`), `driver` (reference image: python3 and `transmission-create`; runs `swarm.py`). The driver mounts all four download volumes at `/dl/<daemon>`: it writes the seeders' payloads there and hashes the leechers' files there. Nothing is published to the host.
- **Settings** (`docker/swarm/settings.json`, from the U3 settings): no RPC auth, RPC/host whitelists off, RPC 9091, peer port 51413 fixed, DHT/LPD/PEX/port forwarding off, encryption preferred (1), uTP on, TCP on, no queues, no speed limits, `download-dir` `/dl`. Scenarios change settings at run time through RPC (`Swarm.baseline(utp=..., **settings)` applies and reads back; a setting that did not stick fails the scenario).
- **Tracker.** `/announce` (compact if the client asks, BEP 23; non-compact when `compact=0`), `/announce-noncompact` (always BEP 3 dictionaries), `/scrape`, UDP connect/announce/scrape/error (BEP 15), `/stats` (JSON of swarms, peers, event counters, `?log=1` full announce log), `/admin/set?interval=&min_interval=&fail=&delay=&noncompact=&expire=` (change behaviour at run time, e.g. `fail=` makes every announce fail, `delay=` slows it). Source address of the connection is the peer address. Announce interval 20 s (`TRACKER_INTERVAL`). Log line per announce: protocol, info-hash prefix, peer, event, left/up/down, peers returned, seeders/leechers.
- **Driver library** (`swarm.py`): `Rpc` (JSON-RPC 2.0 and session-id handshake), `Daemon` (`add(metainfo=|filename=|magnet=)`, `get`, `remove`, `action` for start/stop/verify/reannounce, `session_get/set`, `stats`, `wait_until(pred, deadline, what)`, `clear`), `Tracker` (`stats`, `swarm(ih)`, `wait_seeders`, `admin`), `Payload` (deterministic pseudo-random content from a seeded `random.Random`, single or multi file, optional piece size, tracker URL; `transmission-create --anonymize` from the reference image; SHA-256 per file; `verify_on(daemon)` checks size, hash and that there are no missing or extra files, so a leftover `.part` file fails), `Swarm` (the daemons by name, baseline, payload cache), `transfer(...)` (one round, see below).
- **A round** (`transfer`): copy the payload into each seeder's `/dl`; add the torrent to the seeders; wait for status seeding, `percent_done` 1, `have_valid` = total (the daemons verify the data they find); wait until the tracker lists the seeders; add the torrent to the leechers; poll every 0.2 s (leechers and seeders: progress, `peers` with `bytes_to_client`/`bytes_to_peer`/`is_utp`/`is_encrypted`) until `percent_done` 1 and `left_until_done` 0 on every leecher or the deadline (60 s + 2 s per MiB); then verify the leechers' files (SHA-256 vs source), `percent_done` 1, `have_valid` = total, `error` 0, `corrupt_ever` 0, and the tracker saw a `completed` event per leecher; finally remove the torrents with their data. Any exception is a failed check with its text.
- **Per-peer evidence.** `bytes_to_client` is per peer connection; the driver keeps the maximum seen per peer address, so `from_seeders[leecher][seeder]` (bytes the leecher received from that seeder, as the leecher counts them) and `to_leechers[seeder][leecher]` are in every result. `mixed` requires, for payloads of at least 16 MiB, that every leecher got bytes from every seeder.
- **Timing.** `secs` is from adding the torrent to the leecher to completion. Every transfer has a fixed **10.4 s start-up latency** (`first_byte_s`): a new peer waits for the seeder's rechoke, `RechokePeriod = 10s` (`peer-mgr.cc:1153`). The reference does the same (`ref-to-ref`), so `xfer_s` / `xfer_mib_per_s` (after the first byte) are the speed figures; sub-second transfers are too short to give a meaningful rate.

### 2.4 Why UDP needs a route (and `SWARM_ROUTE`)

On a Docker network with `internal: true` the containers have no default route. libtransmission learns its source address by `connect()`ing a UDP socket to `91.121.74.28:6969` (`ip-cache.cc` `get_global_source_address`; nothing is sent); without a route it logs `Couldn't obtain source address in any IP protocol, no network connections possible` (it appears in every log, both implementations) and `tr_udp_core::sendto` then **silently drops every UDP datagram to a non-loopback address** (`tr-udp.cc:300`). So UDP trackers, uTP and DHT do not work on a plain internal network, for the reference as much as for the Rust daemon (verified: with `utp-enabled` the first byte took 30 s, the TCP fallback, and the UDP tracker saw nothing). With `SWARM_ROUTE=1` (`scripts/swarm.sh` sets it automatically for scenarios named `tracker-smoke*`, `utp*`, `udp*`, `dht*`, `lpd*`; force with `SWARM_ROUTE=0|1`) the entry script runs `tools/swarm/addroute.py`, which installs a default route via the **tracker container's address** (rtnetlink by hand, the images have no `ip`; `cap_add: NET_ADMIN` on the daemons). The tracker does not forward, so no packet can leave the swarm network; the network stays `internal: true`. With the route: UDP tracker works for both daemons (`tracker-smoke`) and uTP carries data (`tracker-smoke-utp`: `is_utp` true on every peer). The five U5 scenarios run without the route (TCP only).

## 3. How to run

```
scripts/swarm.sh rs-to-ref ref-to-rs ref-to-ref rs-to-rs mixed   # or: all  (about 70 s per scenario, run at most ~7 per tool call)
scripts/swarm.sh list                                            # scenarios
PROFILE=debug LOG_SUFFIX=-debug SWARM_LOG_LEVEL=debug scripts/swarm.sh rs-to-ref    # debug build, debug-level daemon logs
SWARM_ROUTE=1 scripts/swarm.sh <scenario>                        # force the dead-end route (UDP, uTP)
KEEP=1 scripts/swarm.sh <scenario>; scripts/swarm.sh down        # leave the stack up for manual poking
```
Needs `target/linux/<profile>/transmission-daemon` (`scripts/dev.sh cargo build --release -p daemon -p utils`). For every scenario the script does `compose down -v`, `up -d tracker ref1 ref2 rs1 rs2`, checks the network is internal, runs the driver under `timeout $SWARM_TIMEOUT` (540 s), appends the tracker log, every daemon's log and the container exit states (status, exit code, OOM flag: a daemon that died shows `exited exit=133`) to `ci-logs/swarm-p4-<scenario><LOG_SUFFIX>.log`, prints the `RESULT` line, and brings the stack down (also on error, trap on exit). Exit status non-zero if any scenario failed. A fresh stack per scenario means clean logs and no state carry-over; the cost is about 5 s.

Log markers in the driver part: `TIMING scenario= payload= bytes= seeders= leecher= secs= first_byte_s= xfer_s= mib_per_s= xfer_mib_per_s=`, `CHECK FAILED name: detail`, `FAIL scenario= payload= check= detail=`, `RESULT scenario= status=PASS|FAIL rounds= passed= duration=`.

## 4. Adding a scenario (for later units)

A scenario is a function in `tools/swarm/scenarios.py` (or a module imported at its end) returning a list of round results:

```python
@scenario("name", "one line")
def my_scenario(sw):
    return matrix(sw, seeders=["rs1"], leechers=["ref1", "ref2"], payloads=["multi64"], utp=True, seeder_limit_kbps=2000)
```
- Roles are daemon names (`ref1 ref2 rs1 rs2`). `matrix()` applies `Swarm.baseline(utp=..)`, then one `transfer()` per payload; `transfer()` takes `deadline`, `seeder_limit_kbps`, `require_all_seeders`, `light` (poll only progress fields).
- Payloads: add a lambda to `PAYLOADS` (`Payload(name, [(relpath, size), ...], piece_kib=None, tracker=ANNOUNCE, private=False)`); `tracker=` takes `udp://tracker:6969/announce`, `http://tracker:6969/announce-noncompact`, several announce URLs need a small `Payload` extension (not needed yet).
- Anything else a scenario needs is plain Python over `sw[<daemon>]` (RPC for move/rename/verify/remove/queue/limits/blocklist/watch-dir: `d.call("torrent_set_location", {...})`; torrent files via `d.add(filename=...)` after writing into `d.dl`, which is the daemon's `/dl`; magnets via `d.add(magnet=...)`) and `sw.tracker` (`stats`, `admin`). Write your own checks with `res["checks"].append([name, ok, detail])` and set `res["ok"]`.
- Not provided yet (add when a unit needs it): restarting a daemon container mid-scenario (the driver has no Docker socket; do it from `swarm.sh`), web seeds (needs an HTTP file server service next to the tracker), a second tracker, IPv6.
- For UDP/uTP/DHT/LPD scenarios name the scenario with one of the prefixes in 2.4 (or set `SWARM_ROUTE=1`). DHT and LPD need peers to find each other without a tracker: LPD uses multicast on the bridge (untested here), DHT needs a bootstrap node (a container running the Rust or reference daemon with the route is the obvious choice).

## 5. Results

Payloads (`tools/swarm/scenarios.py`): `tiny` 1000 B single file (less than one 16 KiB piece), `one_mib` 1 048 576 B single file, `multi64` 7 files / 64 801 346 B (about 61.8 MiB): `a/big.bin` 33 554 431, `a/b/c/mid file.bin` 20 000 003, `empty.dat` 0 B, `d/one.bin` 1 B, `d/e/odd.bin` 9 999 999, `naïve/ünï.txt` 1 234 567, `z.bin` 12 345 (nested directories, space and non-ASCII names, a 0-byte and a 1-byte file), `piece16k` 2 files / 2 500 020 B with the minimum piece size 16 KiB (about 153 pieces, file boundary inside a piece), `piece8m` 2 files / 9 437 189 B with an 8 MiB piece (2 pieces, the second short). (transmission-create only accepts powers of two from 16 KiB, `makemeta.h:184`, so those are the uncommon ones.)

### 5.1 The five U5 scenarios (release build, latest run of each)

| scenario | result | rounds passed | duration |
|---|---|---|---|
| `rs-to-ref` (rs1 seeds, ref1 leeches) | PASS | 5 of 5 | 66 s |
| `ref-to-rs` (ref1 seeds, rs1 leeches) | PASS | 5 of 5 | 66 s |
| `ref-to-ref` (control) | PASS | 5 of 5 | 66 s |
| `rs-to-rs` (control) | PASS | 5 of 5 | 67 s |
| `mixed` (seeders rs1+ref1, leechers rs2+ref2, seeders limited to 4000 kB/s) | **FAIL** | 3 of 5 (rs1 aborted during `multi64`, the later rounds failed on the dead daemon) | 59 s |

Every PASS round: SHA-256 of all files equal, no missing or extra files, `percent_done` 1, `have_valid` = total, `error` 0, `corrupt_ever` 0, `completed` event at the tracker, connection encrypted, not uTP. Time from adding the torrent to the leecher to completion, seconds (first byte after about 10.4 s in every case, see 2); `multi64` transfer speed after the first byte in MiB/s in brackets:

| payload (bytes) | rs-to-ref | ref-to-rs | ref-to-ref | rs-to-rs |
|---|---|---|---|---|
| `tiny` (1 000) | 10.39 | 10.41 | 10.79 | 10.45 |
| `one_mib` (1 048 576) | 11.06 | 10.98 | 10.88 | 10.89 |
| `multi64` (64 801 346) | 12.49 (29.6) | 12.55 (29.0) | 12.63 (27.6) | 12.54 (29.2) |
| `piece16k` (2 500 020) | 11.04 | 10.99 | 10.99 | 11.01 |
| `piece8m` (9 437 189) | 11.47 | 11.96 | 11.58 | 11.52 |

Rust against reference: no pair is slower than the reference control (29.6 and 29.0 against 27.6 MiB/s for `multi64`); **nothing is 5x slower**. Peers seen per pair: exactly one (the other daemon), by IP, in both directions. Debug build (`ci-logs/swarm-p4-rs-to-ref-debug.log`, `-ref-to-rs-debug.log`, debug-level daemon logs): both PASS 5 of 5.

### 5.2 `mixed` and its variants

- **`mixed` (limited): FAIL in 5 of 5 runs**, every time because a Rust daemon aborted (rs1 in four runs where the log was inspected; `ci-logs/swarm-p4-mixed.log` is the latest, exit 133 for `rs1`). The first round(s) (`tiny`, `one_mib`) pass; the abort comes in `multi64`, the first round with enough traffic. Not a data problem.
- **`mixed-nolimit` (same topology, no upload limit): PASS in 3 of 4 runs** (`ci-logs/swarm-p4-mixed-nolimit-try1.log` is a passing run; `ci-logs/swarm-p4-mixed-nolimit.log` the failing one, `rs2` aborted in `try_read`). Passing run, `multi64`: rs2 12.35 s, ref2 11.94 s (both about 36.7 MiB/s after the first byte); bytes each leecher received from each seeder (leecher's count): ref2 got 18 874 368 from ref1 and 45 926 978 from rs1; rs2 got 18 874 368 from ref1 and 45 926 978 from rs1. `piece8m`: ref2 6 307 840 from ref1 and 3 129 349 from rs1; rs2 524 288 from ref1 and 8 912 901 from rs1. So the Rust seeder serves the reference leecher and the reference seeder serves the Rust leecher, and each leecher gets pieces from both seeders in every round of 1 MiB or more (the 1000-byte torrent is one piece, one seeder serves it). The leechers also trade with each other.
- **Narrowing** (`limit-*`: one seeder with `speed_limit_up` 4000 kB/s, `multi64` only): `limit-ref-seed` (reference seeds to rs1 and rs2) PASS in 2 of 2 runs (the Rust leechers never crashed in these); `limit-rs-seed` (rs1 seeds to ref1 and ref2) FAIL then PASS; `limit-rs-rs` (rs1 to rs2) FAIL, FAIL (debug build), then PASS, PASS x4, FAIL (rep5), PASS; `limit-rs-rs-light` (the driver polls only progress fields, no rates, no peers) FAIL then PASS. Logs kept: `swarm-p4-limit-*.log` (the final, mostly passing runs), `swarm-p4-limit-rs-rs-debug.log` (debug-build abort with line numbers), `swarm-p4-limit-rs-rs-rep5.log` (release abort).
- **`tracker-smoke`** (1 MiB over `udp://tracker:6969/announce`, then over `/announce-noncompact`; seeders rs1+ref1, leechers rs2+ref2): PASS, uTP off. **`tracker-smoke-utp`**: PASS, `is_utp` true on every connection, both daemons. The tracker log shows `UDP-CONNECT` and `proto=udp` announces from both implementations.

## 6. Findings

### F-U5-1: Rust daemon aborts with `RefCell already mutably borrowed` in `tr_bandwidth::clamp` (intermittent, Rust side, severity high)

- **Symptom.** During a transfer with two or more connected peers the Rust daemon process dies (exit code 133, SIGTRAP from the abort), the container exits, the RPC port vanishes (the driver sees `RemoteDisconnected` or `Temporary failure in name resolution`). Reproduced in `mixed` 5 of 5, `mixed-nolimit` 1 of 4, `limit-rs-rs` 3 of 9, `limit-rs-seed` 1 of 2, `limit-rs-rs-light` 1 of 2; never in the 1-seeder-1-leecher runs without limit (`rs-to-ref`, `ref-to-rs`, `rs-to-rs`, at least 3 runs each, 5 rounds each, no crash) nor with a reference seeder and Rust leechers (`limit-ref-seed` 2 of 2 passes, but only 2 runs). It hits seeders (`try_write`) and leechers (`try_read`). The reference never crashed in any run. Also seen once: `mixed` run 2 failed with `RemoteDisconnected` without a panic text in any log (daemon state was not captured that time; probably the same abort).
- **Evidence** (`ci-logs/swarm-p4-limit-rs-rs-debug.log`, debug build; release shows the same first two frames):
  ```
  thread '<unnamed>' (8) panicked at crates/libtransmission/src/bandwidth.rs:1011:23:
  RefCell already mutably borrowed
    5: <core::cell::RefCell<[libtransmission::bandwidth::tr_bandwidth__Band; 2]>>::borrow
    6: <libtransmission::bandwidth::tr_bandwidth>::clamp   at bandwidth.rs:1011:23
    7: <libtransmission::bandwidth::tr_bandwidth>::clamp   at bandwidth.rs:1023:51
    8: <libtransmission::bandwidth::tr_bandwidth>::clamp   at bandwidth.rs:1023:51
    9: <libtransmission::peer_io::tr_peerIo>::try_write    at peer_io.rs:1349:38
   10: <libtransmission::peer_io::tr_peerIo>::flush        at peer_io.rs:1800:82
   11: <libtransmission::bandwidth::tr_bandwidth>::phase_one at bandwidth.rs:872:55
   12: <libtransmission::bandwidth::tr_bandwidth>::allocate  at bandwidth.rs:974:13
   13: <libtransmission::peer_mgr::tr_peerMgr>::bandwidth_pulse at peer_mgr.rs:6281:52
   ... EvTimer::onTimer, event_base_loop, session_thread_func
  thread '<unnamed>' (8) panicked at .../core/src/panicking.rs:225:5:
  panic in a function that cannot unwind      (the timer callback is extern "C": abort)
  ```
  `ci-logs/swarm-p4-mixed-nolimit.log`: the same panic with `tr_peerIo::try_read` as frame 3 (download side, no limit configured). Container state line: `rs2 exited exit=133 oom=false`.
- **Side.** Rust. **Suspected cause (not proven).** The panic is on the third `clamp` level (peer, torrent, session `top_bandwidth_`): the session's `band_` RefCell is mutably borrowed by someone else at that instant, and the failure is intermittent, which fits a cross-thread access to a `RefCell`. The daemon main thread runs `periodic_update` -> `tr_daemon::report_status` (`crates/daemon/src/daemon.rs:899-905`, upstream `daemon.cc:444`), which calls `tr_sessionGetRawSpeed_KBps` (`session.rs:6368`) -> `tr_bandwidth::get_raw_speed` (`bandwidth.rs:231-237`), and that does `self.band_.borrow_mut()` on the session's `top_bandwidth_` while the session thread (`thread '<unnamed>' (8)`) is in `bandwidth_pulse`. Upstream does the same read with plain (racy but harmless) loads; the Rust deviation `bandwidth.002` (`band_` as `RefCell`) turns the race into a panic, and the abort comes from the `extern "C"` timer callback. The RPC `session_stats`/`torrent_get` rate fields use the same `borrow_mut` (`bandwidth.rs:237`, `:252`) but are believed to run on the session thread (not checked). Files: `crates/libtransmission/src/bandwidth.rs` (`get_raw_speed`, `get_piece_speed`, `clamp`), `crates/daemon/src/daemon.rs` (`report_status`). A one-line experiment to confirm: no `periodic_update` / `report_status` call, rerun `limit-rs-rs` ten times. Not done (no edits to translated code).
- **Why U3 did not see it:** the RPC harness never moved data between peers.

### F-U5-2: Rust daemon sends a garbage `v` in its extended (BEP 10) handshake; every `client_name` of a Rust peer is garbage (Rust side, severity low)

- **Symptom.** `torrent_get` `peers[].client_name` of a connection to a Rust daemon is random bytes (e.g. `"\x02/�S��"`), observed by the reference daemon and by the Rust daemon alike; for a reference peer it is `Transmission 4.1.4` on both. The peer id itself is fine (`peer_id` field `-TR4140-...`, tracker log `id=-TR4140-` for Rust and reference), so the name comes from the LTEP `v` key (a peer that sends `v` overrides the name from the peer id).
- **Evidence.** The values are in `target/swarm/out/rs-to-ref.json` -> `peers_seen.ref1["<rs1 ip>"].client_names` (different garbage per round) against `peers_seen.rs1["<ref1 ip>"].client_names` = `["Transmission 4.1.4"]`; `ref-to-ref`: `Transmission 4.1.4` on both sides; `rs-to-rs`: garbage on both sides. Suspected line: `crates/libtransmission/src/peer_msgs.rs:2796`, `tr_variantDictAddStrView(Some(&mut val), TR_KEY_v, &[TR_NAME, &b" "[..], USERAGENT_PREFIX].concat())`: the C++ passes a string-literal concatenation (static storage); the Rust builds a temporary `Vec` with `concat()` and hands a view of it to a call that stores the view, so the view dangles after the statement. Fix idea for the coordinator: a `'static` byte string (or an owning string variant).

### Observations that are not Rust bugs

- **UDP needs a route on an internal network** (2.4), identical in both implementations; the Rust log lines (`ip_cache.rs:799 Couldn't obtain source address...`) match the reference's (`ip-cache.cc:306`).
- **10.4 s start-up latency** of every transfer is the seeder's 10 s rechoke period, same in the reference control.
- Daemon logs at `info` level differ only in file/line suffix and the abort; the Rust log has no unexpected warnings or errors in the passing runs (compare `ref-to-ref` and `rs-to-rs`).

## 7. Limits of this base

- Per-peer attribution is by sampling every 0.2 s: a very short transfer may show no `bytes_to_client` for a seeder that did serve (hence `require_all_seeders` only for payloads of 16 MiB and more, with the upload limit in `mixed`).
- Payload files are generated with Python's `random.Random.randbytes` (deterministic for a given Python 3.13; the files are hashed at generation, so the check does not depend on that).
- `mixed` keeps its strict form (it is the spec); use `mixed-nolimit` to exercise the data paths while F-U5-1 is open, expecting about one crash in four runs.
