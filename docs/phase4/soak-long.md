# Multi-day soak (X6 follow-up, 72 h)

The 8 h soak (D-171, `U6-soak.md`, `U6-soak-results.md`) left X6 "partly met"; PLAN §4 Phase 4 asks for a multi-day soak with many torrents, watching memory, file descriptors and CPU against the reference. This is that run: the same stack (`docker/soak/compose.yml`, `tools/soak/`), 2 Rust + 2 reference (C++ 4.1.4) daemons, a private tracker, 40 torrents (774 MiB), continuous churn, local internal network only (`internal: true`, checked at start), no public tracker or torrent. Capped at 72 h.

| item | value |
|---|---|
| start (UTC) | **2026-11-16T11:53:15Z** (local 08:53 -03) |
| planned end (UTC) | **2026-11-19T11:53:15Z** (hard limit `SOAK_TIMEOUT=259200`; the workload runs 259 080 s and ends about 11:51Z, then the driver stops the daemons with `session_close`) |
| Rust binary | snapshot of `target/linux/release/transmission-daemon` (built 2026-11-16 03:33 -03, after the U10d CPU fix 7009c8e and the P5 c_char fixes), SHA-256 `14a9e5eb7b4eab1ea9e930eef5d257fd4764fc567817ea2839721378ebbfecdd`, git HEAD at start `d495939` |
| images | re-tagged `rusty-transmission/reference:soak-4.1.4` and `rusty-transmission/dev:soak-latest` (same IDs as `reference:4.1.4` `1c38d3cb4e96` and `dev:latest` `10f03e692552`); the Rust daemon runs in the dev image with the frozen binary, as in the 8 h soak (this is not the Phase 5 runtime image) |
| isolation | Compose project `soaklong` (containers `soaklong-*`, network `soaklong_soak`), all state under `target/soak-long/` (`bin/` frozen binaries and tools, `data/` configs, downloads, logs, samples, `compose.yml` rewritten copy). Rebuilds of images, `target/linux` or the sources do not touch it. The old `soak` project and `target/soak` are separate. |
| launcher | `scripts/soak-long.sh` (same logic as `scripts/soak.sh`, different paths, names and tags) |
| restart policy | none (`restart: "no"`): a crashed daemon stays dead and visible (`DAEMON-DEAD`, `crash-<d>.txt`, container exit code); the driver never restarts it |
| host side | `caffeinate -ims` for the whole duration (a sleeping Mac pauses the Docker VM) and a detached watcher (new session) that copies the evidence to `ci-logs/soak-long/` every 10 min (pids in `target/soak-long/{caffeinate,watch}.pid`) |

Sampling: every 60 s per daemon (RSS, peak RSS, fds, threads, CPU seconds, RPC latency, torrents, peers, rates, byte totals) in `samples.csv`; the driver counts completed and failed downloads, verifies, removes, re-adds, stop/starts, speed-limit changes, RPC errors, restarts, crashes, hangs and panic lines in `counters.json`.

## Check status

```
scripts/soak-long.sh status          # start/end, containers, driver counters, latest sample per daemon, host watcher
tail -f target/soak-long/data/driver.log
awk -F, '$3=="rs1"' target/soak-long/data/samples.csv | tail
ls -l ci-logs/soak-long/last-sync.txt   # evidence copy, at most 10 min old (scripts/soak-long.sh sync forces it)
```

## Collect results (after the planned end, or after `stop`)

```
scripts/soak-long.sh collect         # final sync into ci-logs/soak-long/, then docs/phase4/soak-long-results.md (tools/soak/analyse.py)
```
Evidence in `ci-logs/soak-long/`: `samples.csv`, `driver.log`, `counters.json`, `<daemon>.log`, `tracker.log`, `crash-*.txt`, `container-states.txt`, `start-info.txt`, `disk-usage.txt`.

## Pass criteria (as in the 8 h run, `U6-soak-results.md`)

- **Leak:** per daemon, RSS and fds at the end against the start and the maximum, the linear trend per hour over the last 6 h and the mean of the first and last tenth of the run. A plateau is normal; a continuing positive RSS or fd trend on a Rust daemon (not on the reference) is a leak. Also expected: Rust RSS at or below the reference's; CPU seconds per hour compared with the reference (8 h run: 3.5x with the pre-fix binary; this binary has the U10d fix, expected 0.6-1.0x per U10c).
- **Crash:** all four daemons end with container exit 0 (`session_close`); `exit=133/134/137`, `oom=true`, a `DAEMON-DEAD` event, `crashes` or `restarts_detected` above 0, or a panic/abort/RefCell line in `rs1.log`/`rs2.log` is a crash and a finding (a Rust-only one is a defect; on both it points at the workload). Samples of a daemon that stop early (sampler sidecar dies with it) are flagged by `analyse.py`.
- **Stall/hang:** `hangs` and `rpc_err` 0, no gaps in `samples.csv` (gaps mean the host or VM slept), `downloads_failed` 0, `file_check_failed`, `verifies_failed` 0. A leech missing its deadline (180 s + 3 s/MiB) is judged against the reference first: with uTP and a download limit it is the upstream defect UB-peer_io-001 (U11, D-180) and not a Rust failure; compare the Rust and reference failure rates.
- Log message tables of the Rust and reference daemons compare line for line (`analyse.py` "daemon log scan").

## Tear down

```
scripts/soak-long.sh stop       # early stop: driver does session_close on the daemons, then all containers stop
scripts/soak-long.sh collect    # (if results are wanted)
scripts/soak-long.sh clean      # remove containers, kill watcher and caffeinate, remove the soak-* image tags (data stays in target/soak-long)
rm -rf target/soak-long         # only when the data is no longer needed
```

Results file and verdict (X6) are to be written after collection; commit `ci-logs/soak-long/` and `docs/phase4/soak-long-results.md` then.
