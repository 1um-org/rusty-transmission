#!/bin/sh
# Container healthcheck (D-201): ask the RPC server for session stats.
# Address: rpc-bind-address, rpc-port and rpc-url from /config/settings.json (a wildcard bind address is probed on
# loopback; defaults 0.0.0.0, 9091, /transmission/).
# Credentials: TR_AUTH=user:password, or derived from TRANSMISSION_RPC_USERNAME/PASSWORD (the container
# env is the only env a healthcheck/`docker exec` sees; variables exported by the entrypoint are not), passed
# to transmission-remote with -ne.
# HTTP 401 counts as alive only when no credentials are available (e.g. authentication set in a mounted settings.json
# without the environment variables): the daemon answered, which is all that can be checked. When credentials were
# supplied, 401 means they are wrong and the check fails.
set -u
cfg=/config/settings.json
get() { jq -r --arg a "$1" --arg b "$2" '(.[$a] // .[$b] // empty) | tostring' "$cfg" 2>/dev/null; }

port=$(get rpc-port rpc_port); [ -n "$port" ] || port=9091
url=$(get rpc-url rpc_url); [ -n "$url" ] || url=/transmission/
bind=$(get rpc-bind-address rpc_bind_address)
case "$bind" in
  ""|0.0.0.0) host=127.0.0.1 ;;
  ::|"[::]") host=127.0.0.1 ;;
  *:*) host="[${bind#[}"; host="${host%]}]" ;;   # IPv6 literal: bracket it for the URL
  *) host=$bind ;;
esac
case "$url" in /*) ;; *) url=/$url ;; esac
url=${url%/}   # transmission-remote appends "/rpc/" itself

if [ -z "${TR_AUTH:-}" ] && [ -n "${TRANSMISSION_RPC_USERNAME:-}" ]; then
  TR_AUTH="$TRANSMISSION_RPC_USERNAME:${TRANSMISSION_RPC_PASSWORD:-}"
fi
auth=
if [ -n "${TR_AUTH:-}" ]; then auth=-ne; export TR_AUTH; fi

# shellcheck disable=SC2086
out=$(transmission-remote "http://$host:$port$url" $auth -si 2>&1) && exit 0
if [ -z "$auth" ]; then
  case "$out" in
    *"401: Unauthorized"*) exit 0 ;;
  esac
fi
echo "$out" >&2
exit 1
