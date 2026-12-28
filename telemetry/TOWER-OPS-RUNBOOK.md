# Tower Ops Runbook (`rusty-transmission` Stack)

> [!IMPORTANT]
> **Safety & Authority Boundary:**
> - **Read-Only Diagnostics** (`[READ-ONLY]`): safe to run for inspection; never mutate Tower, containers, cron, or host files.
> - **Approval-Gated Mutations** (`[APPROVAL-GATED]`): **require explicit user approval** before execution.
> - **SSH/scp:** always `StrictHostKeyChecking=yes` and `BatchMode=yes`; never `accept-new` or `ssh-keyscan`.
> - Keep SSH directory/key paths and `jq` field literals out of commands (the pre-tool secret hook blocks them); never retry a refusal.
> - AGY Auto is headless and auto-denies unsandboxed SSH confirmations: use an approved Claude session, the Unraid/Transmission browser UI, or give the user one command block.
> - Never print, log, or persist VPN endpoint IPs, forwarded port numbers, credentials, `.telemetry.netrc`, or torrent info-hashes.
> - Never remove or modify Docker volume `rusty-vpn-run` or container `/config` appdata.

---

## 1. Deploy from `main` by Pinned Digest (#25a, #4)

Always deploy using immutable `@sha256:...` digests. *(Historical baseline note: at initial runbook capture, production `rusty-transmission` ran `8de6a860`, contained in `origin/main`, and the `main/` worktree was on `feat/netns-rejoin` at `d2a295a3`—leave unrelated worktrees alone and do not merge or check out there. Always query live Tower state before deploying.)*

### 1.1 Pre-Deploy: Live State Check, Tag & Resolve Digest
```sh
# [READ-ONLY] Query live container state, image, and OCI revision on Tower
ssh -o StrictHostKeyChecking=yes -o BatchMode=yes root@tower.local \
  'docker inspect rusty-vpn-sidecar rusty-transmission rusty-transmission-web --format "{{.Name}} {{.State.Status}} {{.Image}} {{index .Config.Labels \"org.opencontainers.image.revision\"}}"'

# [APPROVAL-GATED] Refresh origin/main and fast-forward the local main branch (checked out nowhere)
git -C /Users/amartins/dev/1um/rusty-transmission/main fetch origin
git -C /Users/amartins/dev/1um/rusty-transmission/main fetch . origin/main:main

# [READ-ONLY] Verify the live running commit (set running_rev from the rusty-transmission revision above) is in origin/main and review pending commits
running_rev="<sha-from-docker-inspect>"
git -C /Users/amartins/dev/1um/rusty-transmission/main merge-base --is-ancestor "$running_rev" origin/main && echo ok
git -C /Users/amartins/dev/1um/rusty-transmission/main log --oneline "${running_rev}..origin/main"

# [APPROVAL-GATED] Tag the reviewed commit and push only the tag
git -C /Users/amartins/dev/1um/rusty-transmission/main tag -a v<release-tag> -m "Release <release-tag>" origin/main
git -C /Users/amartins/dev/1um/rusty-transmission/main push origin v<release-tag>

# [READ-ONLY] Resolve immutable multi-arch manifest digest from GHCR
docker buildx imagetools inspect ghcr.io/1um-org/rusty-vpn-sidecar:<tag>
docker buildx imagetools inspect ghcr.io/1um-org/rusty-transmission:<tag>
docker buildx imagetools inspect ghcr.io/1um-org/rusty-transmission-web:<tag>
```
Pin `<Repository>ghcr.io/1um-org/<image>@sha256:<manifest-digest></Repository>` in the Unraid XML / container template (`rusty-vpn-sidecar.xml`, `rusty-transmission.xml`, `rusty-transmission-web.xml`).

### 1.2 Mandatory Update & Recreate Order (`[APPROVAL-GATED]`)
0. **MANDATORY DEFAULT RULE — Stop all running torrents BEFORE stopping/recreating containers** (prevents private-tracker punishment / hit-and-run / phantom-peer penalties):
   - Record the hashes/IDs of currently active/non-paused torrents (status != 0) via Transmission RPC (`torrent_get` with `["id","hash_string","status"]`).
   - Send `torrent_stop` for all running torrents (or omit `ids` to stop all), then verify `active_torrent_count == 0` and that every previously running torrent reports `status == 0`. For tracker-backed torrents, verify completion of `event=stopped` announces with independent evidence, such as tracker-side logs, before stopping a container. Defer the deployment if completion cannot be verified.
   - Resume the recorded torrents ONLY after §1.3 post-deploy verification passes.
1. **Install the collector (§5.1 step 1), then capture a pre-stop snapshot** on Tower, before stopping `rusty-transmission`. Stop here if it fails:
   ```sh
   /bin/bash /boot/config/custom/rusty-rt-telemetry.sh --mode prestop
   ```
2. **Update/recreate `rusty-vpn-sidecar` FIRST** (keep `--cap-drop=ALL --cap-add=NET_ADMIN --security-opt=no-new-privileges:true --sysctl=net.ipv6.conf.all.disable_ipv6=1 --sysctl=net.ipv6.conf.default.disable_ipv6=1 --mount type=volume,src=rusty-vpn-run,dst=/run/vpn --restart=unless-stopped`), then **wait until `healthy`**:
   ```sh
   # [READ-ONLY]
   docker ps --filter name=rusty-vpn-sidecar --format '{{.Names}} {{.Status}}'
   ```
3. **Update/recreate `rusty-transmission` SECOND** (required because `--network container:rusty-vpn-sidecar` binds to the sidecar's old container ID until `rusty-transmission` is recreated; keep `--user=99:100 --cap-drop=ALL --read-only --security-opt=no-new-privileges:true --tmpfs=/tmp --mount type=volume,src=rusty-vpn-run,dst=/run/vpn,readonly,volume-nocopy --restart=unless-stopped --stop-timeout=60`; on Unraid, open the container's edit page and click **Apply** so an updated template takes effect).
4. **Update/recreate `rusty-transmission-web` THIRD** (keep `--add-host=host.docker.internal:host-gateway --user=99:100 --cap-drop=ALL --read-only --security-opt=no-new-privileges:true --restart=unless-stopped`).

For an approved scripted run on Tower, install `tower-safe-recreate.sh` alongside `tower-deploy-check.sh`. From the installation directory, run `/bin/bash ./tower-safe-recreate.sh` to print the plan. Apply with `/bin/bash ./tower-safe-recreate.sh --apply --recreate /absolute/path/to/recreate-one`, where the reviewed Bash script takes one container name and applies that container's saved, digest-pinned configuration. The wrapper runs the script through `/bin/bash`, so it can live on the `/boot` flash drive. Keep torrent clients from restarting work during maintenance and record active torrent IDs for manual resume after §1.3. The wrapper aborts when RPC lists tracker-backed torrents because inactive tracker rows can hide queued retries and the last announce result omits the event type. Use the manual checks above for those torrents. On failure, inspect the stack before proceeding.

### 1.3 Post-Deploy Verification (`[READ-ONLY]`)

From the installation directory, run `/bin/bash ./tower-deploy-check.sh` to verify Docker applied the 60-second daemon stop timeout from the template.
```sh
# 1. Container status & pinned image
docker ps --filter name=rusty- --format '{{.Names}} {{.Image}} {{.Status}}'

# 2. Read the shared network namespaces from the host. Both must print the same net:[inode].
for name in rusty-vpn-sidecar rusty-transmission; do
  pid=$(docker inspect --format '{{.State.Pid}}' "$name")
  if [ "$pid" -gt 0 ]; then readlink "/proc/$pid/ns/net"; fi
done

# 3. Sidecar native telemetry (verify healthy: true) & daemon healthcheck
docker exec rusty-vpn-sidecar vpn-sidecar telemetry
docker exec rusty-transmission transmission-daemon --healthcheck
```

### 1.4 Duplicate Instance & Restart Alerts
`check-telemetry-regressions.py` reports:
- **`config_mount_containers` alert** (> 1 running container used the daemon's `/config` source): two daemons share one appdata. List them, then (`[APPROVAL-GATED]`) stop the extra one. Do not delete its appdata.
  ```sh
  # [READ-ONLY]
  docker ps -q | xargs docker inspect --format '{{.Name}}{{range .Mounts}}{{if eq .Destination "/config"}} {{.Source}}{{end}}{{end}}'
  ```
- **`daemon_boots` warning** (more than 3 boots seen in one UTC day; hourly snapshots can miss some, and it does not fail the check): look for a flapping tunnel or a crash loop.
  ```sh
  # [READ-ONLY]
  docker inspect --format '{{.RestartCount}} {{.State.StartedAt}}' rusty-transmission
  docker logs --since 24h rusty-transmission 2>&1 | tail -n 100
  docker exec rusty-vpn-sidecar vpn-sidecar telemetry
  ```
  Do not paste log or telemetry output anywhere without removing endpoint IPs, ports and info-hashes.

---

## 2. Diagnose Unraid `apply update` Digest Mismatch on `rusty-vpn-sidecar` (#25b)

Unraid can show `apply update` on `rusty-vpn-sidecar` even when `org.opencontainers.image.revision` matches the running commit (`3774a2d`).

### 2.1 Read-Only Diagnostics (`[READ-ONLY]`)
```sh
# Compare local container image ID, OCI revision, and RepoDigests
docker inspect rusty-vpn-sidecar --format '{{.Image}} {{index .Config.Labels "org.opencontainers.image.revision"}}'
docker image inspect ghcr.io/1um-org/rusty-vpn-sidecar:latest --format '{{json .RepoDigests}}'

# Compare against remote GHCR manifest list digest
docker buildx imagetools inspect ghcr.io/1um-org/rusty-vpn-sidecar:latest

# Check Unraid dockerMan cached update status
grep -A6 'rusty-vpn-sidecar' /var/lib/docker/unraid-update-status.json
```

### 2.2 Causes & Resolution
- **Causes:**
  1. Multi-arch manifest list digest (`imagetools inspect` top-level `Digest`) differs from the pulled platform-specific image digest in `RepoDigests`.
  2. `:latest` was rebuilt or re-tagged on GHCR with a new manifest digest even though `org.opencontainers.image.revision` (`3774a2d`) did not change.
  3. Stale Unraid dockerMan update cache in `/var/lib/docker/unraid-update-status.json`.
- **Resolution (`[APPROVAL-GATED]`):**
  - **Preferred:** Pin `Repository` to `ghcr.io/1um-org/rusty-vpn-sidecar@sha256:<manifest-digest>` so `:latest` drift never triggers spurious updates.
  - **Alternative:** Click **Check for Updates** in Unraid Docker tab, then recreate `rusty-vpn-sidecar` **first** and `rusty-transmission` **second** (§1.2).

---

## 3. Single-Counting Shared-Netns Docker `NET I/O` (#25c)

`rusty-transmission` uses `--network container:rusty-vpn-sidecar`, so both containers share one `net:[inode]` namespace. `docker stats` reads the same interface counters for both and reports identical `NET I/O` (e.g. `104 GB / 83.3 GB` each).

- **Rule:** Deduplicate containers by `readlink /proc/<pid>/ns/net` and attribute `eth0`/`wg0` I/O **once** to the netns owner (`rusty-vpn-sidecar`). Exclude `rusty-transmission` from aggregate `NET I/O` totals.

```sh
# [READ-ONLY] Deduplicate netns and print interface byte counters once per net:[inode]
seen=""
for c in $(docker ps -q --filter name=rusty-); do
  name=$(docker inspect -f '{{.Name}}' "$c" | tr -d /)
  pid=$(docker inspect -f '{{.State.Pid}}' "$c")
  ns=$(readlink "/proc/$pid/ns/net")
  case " $seen " in
    *" $ns "*) echo "$name -> shared $ns (skip NET I/O)" ;;
    *) seen="$seen $ns"; echo "$name -> owner $ns"; nsenter -t "$pid" -n ip -s link show dev eth0; nsenter -t "$pid" -n ip -s link show dev wg0 2>/dev/null || true ;;
  esac
done
```

---

## 4. Recommended Per-Container Memory Limits (#25d)

All three containers currently default to host RAM (`62.72 GiB`). Add explicit `--memory` and equal `--memory-swap` (disables swap) in each template's `ExtraParams` (`[APPROVAL-GATED]`):

| Container | Initial `ExtraParams` Limit | Notes / Follow-up |
|---|---|---|
| `rusty-vpn-sidecar` | `--memory=128m --memory-swap=128m` | Observed ~5 MiB RSS |
| `rusty-transmission-web` | `--memory=128m --memory-swap=128m` | Lightweight HTTP proxy |
| `rusty-transmission` | `--memory=2g --memory-swap=2g` | Headroom while investigating #1/#12 (`815.9 MiB` Docker mem vs `271.4 MiB` RSS); tighten to `1536m` after #1/#12 verification |

### Verification (`[READ-ONLY]`)
```sh
# Inspect cgroup v2 memory usage, breakdown, and OOM kill events on Tower
for name in rusty-vpn-sidecar rusty-transmission rusty-transmission-web; do
  cid=$(docker inspect -f '{{.Id}}' "$name")
  cg="/sys/fs/cgroup/system.slice/docker-${cid}.scope"
  echo "=== $name ==="
  echo "current: $(cat "$cg/memory.current") B"
  grep -E '^(anon|file|slab|sock) ' "$cg/memory.stat"
  grep -E '^(oom|oom_kill) ' "$cg/memory.events"
done
```

---

## 5. Tower Cron, Pre-Stop Hook & Mac SSH Sync Cutover (#25e, #3)

### 5.1 Tower Collector & Cron (`[APPROVAL-GATED]`)
1. Copy `tower-collect-rt.sh` from Mac to Tower and validate syntax:
   ```sh
   scp -o StrictHostKeyChecking=yes -o BatchMode=yes /Users/amartins/dev/1um/rusty-transmission/telemetry/tower-collect-rt.sh root@tower.local:/boot/config/custom/rusty-rt-telemetry.sh
   ssh -o StrictHostKeyChecking=yes -o BatchMode=yes root@tower.local 'chmod 0755 /boot/config/custom/rusty-rt-telemetry.sh && bash -n /boot/config/custom/rusty-rt-telemetry.sh'
   ```
2. Install hourly Dynamix cron on Tower and reload cron:
   ```sh
   ssh -o StrictHostKeyChecking=yes -o BatchMode=yes root@tower.local 'cat <<'\''EOF'\'' > /boot/config/plugins/dynamix/rusty-rt-telemetry.cron
   0 * * * * /bin/bash /boot/config/custom/rusty-rt-telemetry.sh --mode hourly >/dev/null 2>&1
   EOF
   update_cron'
   ```
3. **Pre-stop hook** (prevents counter loss on container restart or array shutdown):
   - **Before manual stop/update of `rusty-transmission`:** first stop all running torrents via Transmission RPC and wait for `active_torrent_count == 0` (**§1.2 Step 0**), then capture the pre-stop snapshot:
     ```sh
     /bin/bash /boot/config/custom/rusty-rt-telemetry.sh --mode prestop
     ```
   - **Array stop:** Add `/bin/bash /boot/config/custom/rusty-rt-telemetry.sh --mode prestop` to `/boot/config/stop` (or Unraid User Scripts **"At Stopping of Array"**).

4. Install `telemetry/tower-collect-web.sh` under `/boot/config/custom/` and add it to hourly Dynamix cron. It probes the local published Web port (`WEB_HEALTH_PORT`, default 9092) and writes one atomic snapshot per UTC day to `/mnt/user/appdata/rusty-web-telemetry`, the existing Web sync source (`TOWER_WEB_DIR`). The first hourly run after UTC midnight closes out the previous day. Counts cover retained RPC proxy logs at the configured log level and can be incomplete after rotation or replacement.

### 5.2 Mac SSH Sync Cutover (`[APPROVAL-GATED]`)
1. **Verify SSH host key:**
   ```sh
   ssh -o StrictHostKeyChecking=yes -o BatchMode=yes root@tower.local 'echo ok'
   ```
2. **Test backfill sync** from the checkout root. To also run the regression check and the seven-day report, use `telemetry/nightly-telemetry.sh --backfill`.
   ```sh
   telemetry/sync-telemetry.sh --backfill
   ```
3. **Migrate LaunchAgent** from `com.rusty-transmission.telemetry.plist` to `com.rusty-transmission.telemetry-sync.plist.example`:
   ```sh
   launchctl unload ~/Library/LaunchAgents/com.rusty-transmission.telemetry.plist
   cp /Users/amartins/dev/1um/rusty-transmission/telemetry/com.rusty-transmission.telemetry-sync.plist.example ~/Library/LaunchAgents/com.rusty-transmission.telemetry-sync.plist
   launchctl load ~/Library/LaunchAgents/com.rusty-transmission.telemetry-sync.plist
   ```
4. **Retire legacy HTTP Basic auth config** once SSH sync is verified:
   - Remove `~/Library/LaunchAgents/com.rusty-transmission.telemetry.plist` and `/Users/amartins/dev/1um/rusty-transmission/telemetry/.telemetry.netrc` (one literal path per `rm`).
5. **Run regression & daily UTC reports (`[READ-ONLY]`):** *(Note: RT/VPN transfer counters are since-boot cumulative within each boot session; the check alerts on corrupt counters only when they grow. Dates are UTC.)*
   ```sh
   python3 telemetry/check-telemetry-regressions.py \
     --rt-dir telemetry/synced/rt \
     --vpn-dir telemetry/synced/vpn \
     --format text --exit-on-alert

   python3 telemetry/daily-utc-report.py \
     --rt-dir telemetry/synced/rt \
     --vpn-dir telemetry/synced/vpn \
     --web-dir telemetry/synced/web \
     --log-files telemetry/telemetry-sync.log \
     --days 7 --format markdown
   ```
