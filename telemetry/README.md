# Telemetry & Tower Ops (`rusty-transmission` Stack)

Use these scripts for all telemetry collection, regression checks, and daily UTC reporting across `rusty-transmission`, `rusty-vpn-sidecar`, and `rusty-transmission-web`.

## Automatic Workflow for Future Sessions
Run the Mac commands from the repository root.

1. **Sync snapshots from Tower (SSH, no plaintext HTTP Basic / `.telemetry.netrc`):**
   ```sh
   telemetry/sync-telemetry.sh --backfill
   ```
2. **Check 7-day rolling-median regressions (exits non-zero on alert):**
   ```sh
   python3 telemetry/check-telemetry-regressions.py \
     --rt-dir telemetry/synced/rt \
     --vpn-dir telemetry/synced/vpn \
     --format text --exit-on-alert
   ```
3. **Generate unified daily UTC report (RT + VPN + Web):**
   ```sh
   python3 telemetry/daily-utc-report.py \
     --rt-dir telemetry/synced/rt \
     --vpn-dir telemetry/synced/vpn \
     --web-dir telemetry/synced/web \
     --log-files telemetry/telemetry-sync.log \
     --days 7 --format markdown
   ```
4. **Before stopping/updating `rusty-transmission` on Tower:** stop all running torrents via Transmission RPC and wait for `active_torrent_count == 0` ([TOWER-OPS-RUNBOOK.md](TOWER-OPS-RUNBOOK.md) §1.2 Step 0), capture a pre-stop snapshot (`tower-collect-rt.sh --mode prestop`), then always recreate in order: **`rusty-vpn-sidecar` (wait healthy) → `rusty-transmission` → `rusty-transmission-web`**.
5. **Or run the combined nightly wrapper** (sync + regression `--exit-on-alert` + 7-day markdown report; always emits report even on alert):
   ```sh
   telemetry/nightly-telemetry.sh
   ```

## Files
- [TOWER-OPS-RUNBOOK.md](TOWER-OPS-RUNBOOK.md): Full Tower install, pinned-digest deploy, shared-netns NET I/O, memory limits, and LaunchAgent cutover runbook.
- [tower-collect-rt.sh](tower-collect-rt.sh): Tower-side hourly + pre-stop collector (includes cgroup `memory.stat`, `/proc/<pid>/io`, `cgroup io.stat`).
- [tower-collect-web.sh](tower-collect-web.sh) collects Web liveness and UTC counts from available RPC proxy logs on Tower.
- [tower-deploy-check.sh](tower-deploy-check.sh) verifies the applied daemon stop timeout.
- [tower-safe-recreate.sh](tower-safe-recreate.sh) defaults to a dry run and gates an approved recreate on a clean torrent stop.
- [sync-telemetry.sh](sync-telemetry.sh): Mac SSH/rsync backfill sync (`StrictHostKeyChecking=yes`).
- [nightly-telemetry.sh](nightly-telemetry.sh): Nightly wrapper (sync + regression `--exit-on-alert` + 7-day markdown report).
- [check-telemetry-regressions.py](check-telemetry-regressions.py): 7-day rolling-median anomaly detector (UTC dates, boot-aware corrupt alerts).
- [daily-utc-report.py](daily-utc-report.py): Unified daily UTC report joiner (RT + VPN + Web) with deduplicated log warnings.
- Run telemetry unit tests with `python3 -B -m unittest discover -s telemetry -p 'test_*.py'`.
