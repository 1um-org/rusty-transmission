#!/usr/bin/env bash
# Capture Web liveness and aggregate RPC proxy log counts on the Tower host.
set -euo pipefail
umask 077

root="${TOWER_WEB_DIR:-/mnt/user/appdata/rusty-web-telemetry}"
port="${WEB_HEALTH_PORT:-9092}"
if [[ ! "$port" =~ ^[1-9][0-9]{0,4}$ ]] || (( port > 65535 )); then
  echo "ERROR: invalid WEB_HEALTH_PORT" >&2
  exit 2
fi

if [[ "$root" == /mnt/user || "$root" == /mnt/user/* ]]; then
  if ! { mountpoint -q /mnt/user && [[ -d /mnt/user/appdata ]]; }; then
    echo "ERROR: /mnt/user must be mounted with appdata available" >&2
    exit 1
  fi
fi

exec 9>"${TOWER_WEB_LOCK:-/var/lock/rusty-web-telemetry.lock}"
flock -n 9 || exit 0
mkdir -p "$root"

container=rusty-transmission-web
inspect='{{.State.Running}}|{{.State.StartedAt}}|{{.RestartCount}}|{{index .Config.Labels "org.opencontainers.image.revision"}}'
if ! metadata="$(timeout 10 docker inspect --format "$inspect" "$container" 2>/dev/null)"; then
  echo "ERROR: cannot inspect Web container" >&2
  exit 1
fi
IFS='|' read -r running started_at restarts revision <<< "$metadata"
case "$running" in
  true|false) ;;
  *) echo "ERROR: invalid Web container status" >&2; exit 1 ;;
esac
[[ "$revision" =~ ^[0-9a-fA-F]{7,64}$ ]] || revision=""
[[ "$restarts" =~ ^(0|[1-9][0-9]*)$ ]] || restarts=null

captured="$(date -u +%s)"
healthy=false
if [[ "$running" == true ]]; then
  if code="$(curl -q --noproxy '*' --max-time 5 --silent --output /dev/null \
    --write-out '%{http_code}' "http://127.0.0.1:$port/healthz" 2>/dev/null)" && [[ "$code" == 200 ]]; then
    healthy=true
  fi
fi

# Count only recognized proxy events from the retained logs of this container.
# The counters exclude static assets and can undercount after rotation or replacement.
write_day() (
  local day_start="$1" window_end="$2"
  local utc_date requests bad_gateway counts staged
  utc_date="$(jq -nr --argjson ts "$day_start" '$ts | strftime("%Y-%m-%d")')"
  requests=null
  bad_gateway=null
  if counts="$(timeout 30 docker logs --since "${utc_date}T00:00:00Z" --until "$window_end" "$container" 2>&1 |
    awk '
      /rusty_transmission_web::proxy: rpc proxy (request|error) / &&
      /[[:space:]]path="?\/transmission\/rpc"?[[:space:]]/ &&
      /[[:space:]]status=[1-5][0-9][0-9]([[:space:]]|$)/ {
        requests++
        if ($0 ~ /[[:space:]]status=502([[:space:]]|$)/) bad_gateway++
      }
      END { printf "%d %d\n", requests, bad_gateway }
    ')"; then
    read -r requests bad_gateway <<< "$counts"
  elif (( window_end == day_start + 86400 )) && [[ -f "$root/$utc_date.json" ]]; then
    return 0  # Keep yesterday's last successful capture when log finalization fails.
  fi

  staged="$(mktemp "$root/.web.XXXXXX")"
  trap 'if [[ -f "$staged" ]]; then unlink "$staged"; fi' EXIT
  if (( window_end == day_start + 86400 )); then
    # A post-midnight probe cannot describe yesterday. Keep its last in-day metadata.
    local prior='{}'
    if [[ -f "$root/$utc_date.json" ]]; then
      prior="$(jq -ce --arg day "$utc_date" --argjson start "$day_start" --argjson end "$window_end" '
        select(.collector == "tower-web-v1" and .utc_date == $day)
        | select(.captured_unix_s | type == "number" and . >= $start and . < $end)
        | {captured_unix_s, running, healthy, docker_restart_count, uptime_s, revision}
      ' "$root/$utc_date.json" 2>/dev/null)" || prior='{}'
    fi
    jq -n --arg day "$utc_date" --argjson prior "$prior" \
      --argjson requests "$requests" --argjson bad_gateway "$bad_gateway" '
        {schema_version: 1, collector: "tower-web-v1", utc_date: $day,
         captured_unix_s: null, running: null, healthy: null,
         docker_restart_count: null, uptime_s: null, revision: null}
        + $prior + {requests_total: $requests, status_502: $bad_gateway}
      ' > "$staged"
    mv -f -- "$staged" "$root/$utc_date.json"
    return
  fi
  jq -n \
    --arg day "$utc_date" --argjson captured "$captured" \
    --arg started "$started_at" --arg revision "$revision" \
    --argjson running "$running" --argjson healthy "$healthy" --argjson restarts "$restarts" \
    --argjson requests "$requests" --argjson bad_gateway "$bad_gateway" '
      (try ($started | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601) catch null) as $boot
      | {
        schema_version: 1, collector: "tower-web-v1",
        utc_date: $day, captured_unix_s: $captured,
        running: $running, healthy: $healthy, docker_restart_count: $restarts,
        uptime_s: (if $running and $boot != null and $boot > 0 and $boot <= $captured then $captured - $boot else null end),
        revision: (if $revision == "" then null else $revision end),
        requests_total: $requests, status_502: $bad_gateway
      }
    ' > "$staged"
  mv -f -- "$staged" "$root/$utc_date.json"
)

day_start=$(( captured - captured % 86400 ))
# The first hourly run of a new UTC day also closes out yesterday's last hour.
if (( captured - day_start < 3600 )); then
  write_day "$(( day_start - 86400 ))" "$day_start"
fi
write_day "$day_start" "$captured"
