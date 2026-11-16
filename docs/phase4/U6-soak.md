# Phase 4 U6: soak (8 hours, Rust daemons against the reference)

Tool input for the coordinator. Decision D-171: the soak lasts 8 hours (`timeout 28800`), because the PLAN's multi-day soak cannot run inside this session. This unit only **starts** the soak and verifies that it runs and samples; collection and the analysis of the results belong to the coordinator's final unit (`scripts/soak.sh collect`).

## 1. The running soak

| item | value |
|---|---|
| start (UTC) | **2026-11-16T02:35:12Z** (local 2026-11-15 23:35 -03) |
| expected end (UTC) | **2026-11-16T10:35:12Z** at the latest (hard limit `timeout 28800`); the workload itself runs 28 680 s from about 02:35:30Z (after payload generation and initial seeding, about 15 s), then the driver stops the daemons: normal end about 10:33Z to 10:35Z |
| git HEAD at start | `79f26414f318d2ca62332f3e627a4a804e35b747` (the binary was built from the working tree before this commit; the tree had uncommitted edits by other units under `crates/libtransmission/src` (clients, shim, utils, tests); `start-info.txt` lists them) |
| Rust binary | copy of `target/linux/release/transmission-daemon` (mtime 2026-11-15 22:51:03 -03, built after the U5b fixes F-U5-1 and F-U5-2 were in the sources), SHA-256 `c0b03cfe6b921a25cf7f2ed72a3b9233c8661c16a4b67e4d831bd2b12d921553`; `transmission-remote` SHA-256 `88fbaab2dc69dcebe0212feb3dfe9b891de738b8ba3cd133fbe82a77dc473d19` |
| reference | image `rusty-transmission/reference:4.1.4` (`sha256:1c38d3cb4e96...`) |
| where | project `soak`, containers `soak-*`, network `soak_soak` (`internal: true`, checked at start), all in `target/soak/` (data, not committed) and `target/soak-bin/` (frozen binaries and tools) |

The binaries and every script the soak uses (driver, sampler, tracker, swarm library, settings) are **copied into `target/soak-bin/` at start**, so rebuilds or edits by other workers do not affect the running soak. Facts are also in `target/soak/start-info.txt` (start epoch, hashes, images, dirty files).

## 2. Design

```
docker/soak/compose.yml        project soak: tracker, ref1 ref2 (reference), rs1 rs2 (Rust, dev image + frozen binary),
                               samp-<d> sidecars (pid namespace of the daemon), driver
docker/soak/settings.json      daemon settings (U5 settings, PEX on, queues off)
docker/soak/daemon-entry.sh    install settings once, dead-end route (uTP), run the daemon, log to /logs/<name>.log
tools/soak/driver.py           workload driver, counters, crash detection, orderly stop
tools/soak/sampler.py          per-daemon sampler (/proc and RPC) -> target/soak/samples.csv
tools/soak/analyse.py          summary of a collected run -> docs/phase4/U6-soak-results.md
scripts/soak.sh                start | status | stop | collect | clean
```

- **Daemons.** `soak-ref1`, `soak-ref2` (C++ 4.1.4) and `soak-rs1`, `soak-rs2` (Rust), persistent config and download directories as bind mounts (`target/soak/cfg/<d>`, `target/soak/dl/<d>`), `mem_limit` 2 GiB each (a leak ends as an OOM kill, visible in the container state, instead of eating the VM), no restart policy. Settings: uTP on, TCP on, encryption preferred (1), PEX on, DHT/LPD/port forwarding off, no queues, no RPC auth, peer port 51413. uTP needs a source address: `tools/swarm/addroute.py` installs a dead-end default route via the tracker container (U5 section 2.4), the network stays internal and nothing can leave it. Evidence that it carries traffic: counters `peers_utp_seen` / `peers_tcp_seen` / `peers_encrypted_seen` (peers sampled by the poller; both transports and encryption are in use on all four daemons in the shake-down). The daemon's stderr (log lines, panic and abort text) goes to `target/soak/logs/<d>.log`; the entry script runs the daemon under `timeout` (hard limit plus 600 s) as a safety net only.
- **Tracker.** `tools/swarm/tracker.py` (frozen copy), announce interval 30 s, log in `target/soak/logs/tracker.log`.
- **Workload** (`driver.py`, 3 worker threads, 1 to 6 s pause between cycles): 40 torrents, 774 MiB in all: 20 small (1 KB to 2 MiB, every fourth a 3-file directory with a space and non-ASCII names and a possibly empty file), 12 medium (4 to 24 MiB, every third 3 files, varied piece sizes), 8 large (32, 32, 48, 64, 64, 96, 128, 128 MiB; two single-file, the rest 3 files in nested directories). Content is deterministic pseudo-random (the swarm `Payload` class, SHA-256 per file). Each torrent has two anchor seeders (one reference, one Rust, rotating) that never remove it; every other copy is created and destroyed by the cycles. Cycles, weighted: `leech` (52: a random daemon adds a torrent it does not hold, from the metainfo; 10 percent stop and start mid-download, 7 percent are removed mid-download; completion within 180 s + 3 s/MiB; files checked: sizes, SHA-256 of all files up to 24 MiB else of one random file, no `.part`, no unexpected files, `corrupt_ever` 0), `verify` (12, `torrent_verify` must end complete and valid), `stopstart` (12, must seed again), `remove` (9, `torrent_remove` with delete-local-data of a non-anchor copy, leftover files counted), `readd` (8, remove keeping the data, add again, the daemon must verify and seed), `reannounce` (4). A speed-limit thread changes down/up limits and alt-speed on a random daemon every 150 to 420 s and reads the settings back. A poller thread calls `torrent_get` (UI fields, all torrents) and `session_stats` on every daemon every 3 s, every 4th round also `torrent_get` with peers/files/trackers/pieces of 3 torrents, every 20th `session_get`; RPC latency, errors, timeouts and daemon restarts (`seconds_active` going back) are counted. A log scanner counts ERR and WRN lines per daemon (normalised message table) and panic/abort/RefCell lines.
- **Crash handling.** A daemon whose RPC fails 3 polls in a row and then 3 probes (2 s apart) is declared DEAD: event `DAEMON-DEAD`, the last 40 lines of its log (`DEAD-LOG` lines in the driver log, `target/soak/crash-<d>.txt`), counter `crashes`, and the driver never restarts it (the workload continues on the others). 4 RPC timeouts in a row are recorded as `DAEMON-HUNG` (and `HANG-RECOVERED`). A crashed Rust daemon is a finding. Verified in the shake-down by `docker kill soak-rs2`: declared dead 12 s later with its log tail, the rest continued, the final summary shows `crashes 1`.
- **Sampler** (`sampler.py`, one sidecar per daemon with `pid: service:<d>` and `SYS_PTRACE`): every 60 s, one line per daemon to `target/soak/samples.csv`: `utc,epoch,daemon,kind,pid,rss_kb,hwm_kb,fds,threads,cpu_s,rpc_ok,rpc_ms,torrents,active,peers,dl_bps,ul_bps,up_bytes,down_bytes` (RSS/peak RSS/threads from `/proc/<pid>/status`, fds from `/proc/<pid>/fd`, CPU seconds = utime+stime from `/proc/<pid>/stat`, the rest from RPC with its latency). A sidecar dies with its daemon container (shared pid namespace): when a daemon crashes its samples simply end, and `analyse.py` flags it. The driver triggers one last sample (`/soak/SAMPLE-NOW`) before it stops the daemons.
- **End.** After 28 680 s the workers finish their cycle, the driver writes the final counters, stops the daemons with the RPC `session_close` (exit 0 expected for all four), writes `target/soak/DONE` (the samplers end) and exits. `timeout -k 120 28800` around the driver is only the backstop; SIGTERM does the same orderly stop. The tracker keeps running until its own timeout or `scripts/soak.sh stop`/`clean`.

## 3. Checking, stopping, collecting

```
scripts/soak.sh status     # start/expected end, container states, driver counters per daemon, latest sample per daemon, last events
tail -f target/soak/driver.log          # every cycle, timestamped (UTC); EVENT lines are the notable ones
tail -n +2 target/soak/samples.csv | awk -F, '$3=="rs1"'      # one daemon's samples
scripts/soak.sh stop       # stop early (orderly: session_close), data stays
scripts/soak.sh collect    # after the end: ci-logs/soak-p4/{samples.csv,driver.log,counters.json,<d>.log,tracker.log,crash-*.txt,
                           #   container-states.txt,start-info.txt,disk-usage.txt} and docs/phase4/U6-soak-results.md (tools/soak/analyse.py)
scripts/soak.sh clean      # remove the containers (the data in target/soak stays)
```
What to look at after the end (all in the generated results file): per daemon RSS/fds/threads at start, end and maximum with a linear trend per hour and the mean of the first and last tenth of the run (a plateau is normal, a continuing trend is a leak), CPU seconds per hour, RPC latency median/p95/max, completed and failed downloads, file-check and verify failures, leftovers, crashes and hangs, log message tables per daemon (compare the Rust and reference tables line for line), container exit states (a clean end shows all four daemons `exit=0`; `exit=133`/`134` or `oom=true` is a crash), panics in `rs1.log`/`rs2.log`. Failures that appear on Rust daemons only are findings; failures on both (for example a timeout under a speed limit) point at the workload.
Caveat: the host must not sleep for 8 hours (a sleeping Mac pauses the Docker VM: gaps in `samples.csv`, and `timeout` may then end the run later than the expected time). Wall-clock UTC timestamps are used everywhere.

## 4. Shake-down (before the real start)

Three runs of 300 s (`SOAK_TIMEOUT=300`, workload 150 to 200 s, same 40 torrents) on the same stack:
1. Found: `soak-rs2` exited at start (the entry script resolved `tracker` before the tracker container existed; fixed with a retry loop); the 4 samplers die with their daemon container at the end (documented above, last sample now triggered by the driver); `running` check of `soak.sh` ignored the idle tracker.
2. `docker kill soak-rs2` at 100 s (fault injection): `DAEMON-DEAD rs2` after 12 s with the log tail, `crash-rs2.txt`, workload continued on three daemons, orderly end of the others, summary `crashes 1`. Speed-limit changes had not fired in 200 s (interval 150 to 420 s): added `SOAK_LIMITS_FAST=1`.
3. Clean run with fast limit changes: 29 downloads completed, 0 failed, no file-check, verify or settings problems, all four daemons stopped by `session_close` (exit 0), 5 to 6 samples per daemon, `collect` and `analyse.py` produce the results file (its test output was removed). Also tested: `scripts/soak.sh stop` after 45 s: the driver ended orderly (`SOAK-END`, `DONE`).
Shake-down figures (4 minutes, not meaningful for trends): RSS 16 to 106 MiB on all four daemons (the 106 MiB was a reference daemon), 3 threads, 13 to 59 fds, no ERR or WRN line other than the two start-up messages (`queue.json` not found, RPC without password) on any daemon. Download speed is low by design (about 1 to 3 MiB/s for small and medium torrents: 10 s rechoke latency per transfer plus the 30 s announce interval); the workload is about cycles and churn, not throughput.

## 5. Status at about 5 minutes (real soak)

`scripts/soak.sh status` at 02:42:14Z (7 minutes in): all 10 containers up, driver phase `running`, 8 samples for each of the four daemons (`ref1 ref2 rs1 rs2`, RSS 34 to 124 MiB, 40 to 57 fds, 3 threads, `rpc_ok` 1, RPC 3 to 11 ms, 27 to 28 torrents and 51 to 53 peers each), downloads completed so far: ref1 11, ref2 13, rs1 12, rs2 10, all with 0 failures, 0 file-check failures, 0 verify failures, 0 crashes, no panic line. Counters at that time also show removes, readds, stop/start and verify cycles on all four daemons.
