#!/usr/bin/env bash
# Run on Tower after reviewing the pinned Unraid templates and the recreate command.
set -euo pipefail
set +x
umask 077

fail() {
  printf 'ERROR: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'USAGE'
Usage: tower-safe-recreate.sh [--dry-run | --apply --recreate /absolute/bash-script]
                              [--timeout SECONDS] [--rpc-port PORT]
                              [--prestop /absolute/collector]
Dry run is the default. Apply prompts for local Transmission RPC credentials.
USAGE
}

mode=""
recreate=""
wait_seconds=120
rpc_port=9091
prestop=/boot/config/custom/rusty-rt-telemetry.sh
while (( $# )); do
  case "$1" in
    --dry-run|--apply)
      [[ -z "$mode" ]] || fail "choose exactly one execution mode"
      mode="${1#--}"
      shift ;;
    --recreate|--timeout|--rpc-port|--prestop)
      (( $# >= 2 )) || fail "missing option value"
      case "$1" in
        --recreate) recreate="$2" ;;
        --timeout) wait_seconds="$2" ;;
        --rpc-port) rpc_port="$2" ;;
        --prestop) prestop="$2" ;;
      esac
      shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) usage >&2; fail "unknown option" ;;
  esac
done

[[ "$wait_seconds" =~ ^[1-9][0-9]{0,4}$ ]] || fail "invalid timeout"
[[ "$rpc_port" =~ ^[1-9][0-9]{0,4}$ ]] && (( rpc_port <= 65535 )) || fail "invalid RPC port"

vpn=rusty-vpn-sidecar
daemon=rusty-transmission
web=rusty-transmission-web
if [[ "$mode" != apply ]]; then
  cat <<PLAN
Dry run
1. Stop all torrents via local Transmission RPC.
2. Within ${wait_seconds}s, confirm zero active torrents and all statuses stopped.
   Abort if any torrent has trackers because RPC cannot confirm stopped announce completion.
3. Capture a pre-stop snapshot, recheck the drain, then stop $daemon with 60s grace.
4. Recreate $vpn and wait until healthy.
5. Recreate $daemon and verify its 60s stop timeout.
6. Recreate $web.
PLAN
  exit 0
fi

[[ "$recreate" == /* && -f "$recreate" ]] ||
  fail "supply an absolute path to a recreate Bash script"
[[ "$prestop" == /* && -f "$prestop" ]] ||
  fail "supply an absolute path to a pre-stop script"
script_dir="$(cd "$(dirname "$0")" && pwd)"
deploy_check="$script_dir/tower-deploy-check.sh"
[[ -f "$deploy_check" ]] || fail "install the sibling tower-deploy-check.sh"
for tool in curl jq docker flock timeout; do
  command -v "$tool" >/dev/null || fail "missing utility: $tool"
done

exec 9>"${RT_RECREATE_LOCK:-/var/lock/rusty-transmission-recreate.lock}"
flock -n 9 || fail "another recreate is in progress"

unset rpc_user rpc_password rpc_credentials session_id
IFS= read -r -p 'Transmission RPC username: ' rpc_user || fail "RPC username required"
IFS= read -rs -p 'Transmission RPC password: ' rpc_password || fail "RPC password required"
[[ ! -t 0 ]] || printf '\n' >&2
[[ -n "$rpc_user" && "$rpc_user" != *:* && -n "$rpc_password" &&
   "$rpc_user$rpc_password" != *[[:cntrl:]]* ]] || fail "invalid RPC credentials"
rpc_credentials="$rpc_user:$rpc_password"
rpc_credentials="${rpc_credentials//\\/\\\\}"
rpc_credentials="${rpc_credentials//\"/\\\"}"
unset rpc_user rpc_password
session_id=""

rpc() {
  local request="$1" deadline="$2" remaining response headers code
  local attempt
  for attempt in 1 2; do
    remaining=$(( deadline - SECONDS ))
    (( remaining > 0 )) || fail "RPC drain verification timed out"
    (( remaining <= 10 )) || remaining=10
    response="$(
      {
        printf 'user = "%s"\n' "$rpc_credentials"
        if [[ -n "$session_id" ]]; then
          printf 'header = "X-Transmission-Session-Id: %s"\n' "$session_id"
        fi
      } | curl -q --config - --noproxy '*' --http1.1 --silent --include \
        --max-time "$remaining" --header 'Content-Type: application/json' \
        --data-binary "$request" "http://127.0.0.1:$rpc_port/transmission/rpc" 2>/dev/null || exit 1
      printf '\n.'  # Preserve the header separator even when the HTTP body is empty.
    )" || fail "Transmission RPC transport failed or timed out"
    (( SECONDS < deadline )) || fail "RPC drain verification timed out"
    response="${response%$'\n.'}"
    response="${response//$'\r\n'/$'\n'}"
    [[ "$response" == *$'\n\n'* ]] || fail "invalid Transmission HTTP response"
    headers="${response%%$'\n\n'*}"
    read -r _ code _ <<< "${headers%%$'\n'*}"
    case "$code" in
      409)
        session_id="$(awk 'tolower($1) == "x-transmission-session-id:" {print $2}' <<< "$headers")"
        [[ "$session_id" =~ ^[a-zA-Z0-9]{1,128}$ ]] || fail "invalid Transmission RPC session challenge"
        ;;
      200)
        rpc_result="$(jq -ecs '
          select(length == 1) | .[0]
          | select(.jsonrpc == "2.0" and .id == 1 and (has("error") | not))
          | .result | objects
        ' <<< "${response#*$'\n\n'}" 2>/dev/null)" || fail "Transmission RPC rejected the request or returned invalid JSON"
        return 0
        ;;
      *) fail "Transmission RPC returned an unexpected HTTP status" ;;
    esac
  done
  fail "Transmission RPC session challenge failed"
}

active_count() {
  rpc '{"jsonrpc":"2.0","id":1,"method":"session_stats","params":{}}' "$1"
  active="$(jq -er '.active_torrent_count | numbers | select(. >= 0 and . == floor)' \
    <<< "$rpc_result" 2>/dev/null)" || fail "invalid active_torrent_count"
}

all_stopped() {
  active_count "$1"
  [[ "$active" == 0 ]] || return 1
  rpc '{"jsonrpc":"2.0","id":1,"method":"torrent_get","params":{"fields":["status","tracker_stats"]}}' "$1"
  local stopped
  stopped="$(jq -r '
    if (.torrents | type) == "array" and all(.torrents[]; (.status | type) == "number"
        and (.tracker_stats | type) == "array")
    then all(.torrents[]; .status == 0)
    else error("invalid torrent status or tracker data") end
  ' <<< "$rpc_result" 2>/dev/null)" || fail "invalid torrent status or tracker data"
  [[ "$stopped" == true ]] || return 1
  # Inactive tracker rows hide queued stopped retries, so their state cannot prove a drain.
  jq -e 'all(.torrents[]; .tracker_stats == [])' <<< "$rpc_result" >/dev/null ||
    fail "cannot verify stopped announce completion for tracker-backed torrents via RPC"
}

container_id() {
  local id
  id="$(docker inspect --format '{{.Id}}' "$1" 2>/dev/null)" &&
    [[ "$id" =~ ^[a-f0-9]{64}$ ]] || fail "cannot identify $1"
  printf '%s\n' "$id"
}

recreate_one() {
  local name="$1" prior_id="$2" new_id
  /bin/bash "$recreate" "$name" 9>&- >/dev/null 2>&1 || fail "recreate command failed for $name"
  new_id="$(container_id "$name")" || fail "cannot verify recreation of $name"
  [[ "$new_id" != "$prior_id" ]] || fail "container was not replaced: $name"
  [[ "$(docker inspect --format '{{.State.Running}}' "$name" 2>/dev/null)" == true ]] ||
    fail "recreated container is not running: $name"
}

old_vpn="$(container_id "$vpn")" || exit 1
old_daemon="$(container_id "$daemon")" || exit 1
old_web="$(container_id "$web")" || exit 1

deadline=$(( SECONDS + wait_seconds ))
rpc '{"jsonrpc":"2.0","id":1,"method":"torrent_stop","params":{}}' "$deadline"
while ! all_stopped "$deadline"; do
  (( SECONDS < deadline )) || fail "torrents did not stop before the timeout"
  sleep 1
done

/bin/bash "$prestop" --mode prestop 9>&- >/dev/null 2>&1 || fail "pre-stop telemetry failed"
all_stopped "$(( SECONDS + 10 ))" || fail "torrents became active before container stop"
unset rpc_credentials session_id rpc_result

# The daemon must release the old VPN namespace before replacing the sidecar.
# Use explicit grace here so a prior template missing the setting also drains cleanly.
docker stop --time 60 "$daemon" >/dev/null 2>&1 || fail "could not stop $daemon"
recreate_one "$vpn" "$old_vpn"
deadline=$(( SECONDS + wait_seconds ))
while :; do
  remaining=$(( deadline - SECONDS ))
  (( remaining > 0 )) || fail "VPN sidecar did not become healthy before the timeout"
  health="$(timeout "$remaining" docker inspect --format '{{.State.Health.Status}}' "$vpn" 2>/dev/null)" ||
    fail "cannot verify VPN sidecar health"
  [[ "$health" == healthy ]] && break
  sleep 1
done

recreate_one "$daemon" "$old_daemon"
/bin/bash "$deploy_check"
recreate_one "$web" "$old_web"
printf '%s\n' 'Stack recreated. Complete post-deploy verification before resuming torrents.'
