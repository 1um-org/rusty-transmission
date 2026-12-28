# Telemetry & Tower Ops (`rusty-transmission` Stack)

Use these scripts for all telemetry collection, regression checks, and daily UTC reporting across `rusty-transmission`, `rusty-vpn-sidecar`, and `rusty-transmission-web`.

## Automatic Workflow for Future Sessions
1. **Sync snapshots from Tower (SSH, no plaintext HTTP Basic / `.telemetry.netrc`):**
   ```sh
   /Users/amartins/dev/1um/rusty-transmission/telemetry/sync-telemetry.sh --backfill
   ```
2. **Check 7-day rolling-median regressions (exits non-zero on alert):**
   ```sh
   python3 /Users/amartins/dev/1um/rusty-transmission/telemetry/check-telemetry-regressions.py \
     --rt-dir /Users/amartins/dev/1um/rusty-transmission/telemetry/synced/rt \
     --vpn-dir /Users/amartins/dev/1um/rusty-transmission/telemetry/synced/vpn \
     --format text --exit-on-alert
   ```
3. **Generate unified daily UTC report (RT + VPN + Web):**
   ```sh
   python3 /Users/amartins/dev/1um/rusty-transmission/telemetry/daily-utc-report.py \
     --rt-dir /Users/amartins/dev/1um/rusty-transmission/telemetry/synced/rt \
     --vpn-dir /Users/amartins/dev/1um/rusty-transmission/telemetry/synced/vpn \
     --web-dir /Users/amartins/dev/1um/rusty-transmission/telemetry/synced/web \
     --log-files /Users/amartins/dev/1um/rusty-transmission/telemetry/telemetry-sync.log \
     --days 7 --format markdown
   ```
4. **Before stopping/updating `rusty-transmission` on Tower:** stop all running torrents via Transmission RPC and wait for `active_torrent_count == 0` ([TOWER-OPS-RUNBOOK.md](TOWER-OPS-RUNBOOK.md) §1.2 Step 0), capture a pre-stop snapshot (`tower-collect-rt.sh --mode prestop`), then always recreate in order: **`rusty-vpn-sidecar` (wait healthy) → `rusty-transmission` → `rusty-transmission-web`**.
5. **Or run the combined nightly wrapper** (sync + regression `--exit-on-alert` + 7-day markdown report; always emits report even on alert):
   ```sh
   /Users/amartins/dev/1um/rusty-transmission/telemetry/nightly-telemetry.sh
   ```

## Files
- [TOWER-OPS-RUNBOOK.md](TOWER-OPS-RUNBOOK.md): Full Tower install, pinned-digest deploy, shared-netns NET I/O, memory limits, and LaunchAgent cutover runbook.
- [tower-collect-rt.sh](tower-collect-rt.sh): Tower-side hourly + pre-stop collector (includes cgroup `memory.stat`, `/proc/<pid>/io`, `cgroup io.stat`).
- [sync-telemetry.sh](sync-telemetry.sh): Mac SSH/rsync backfill sync (`StrictHostKeyChecking=yes`).
- [nightly-telemetry.sh](nightly-telemetry.sh): Nightly wrapper (sync + regression `--exit-on-alert` + 7-day markdown report).
- [check-telemetry-regressions.py](check-telemetry-regressions.py): 7-day rolling-median anomaly detector (UTC dates, boot-aware corrupt alerts).
- [daily-utc-report.py](daily-utc-report.py): Unified daily UTC report joiner (RT + VPN + Web) with deduplicated log warnings.
- [test_telemetry_ops.py](test_telemetry_ops.py): Unit tests (`python3 test_telemetry_ops.py`).
