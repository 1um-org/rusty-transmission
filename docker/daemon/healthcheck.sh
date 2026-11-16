#!/bin/sh
# Container healthcheck (D-201): ask the RPC server for session stats. HTTP 401 counts as alive.
# Credentials: TR_AUTH=user:password, or derived from TRANSMISSION_RPC_USERNAME/PASSWORD (the container
# env is the only env a healthcheck/`docker exec` sees; variables exported by the entrypoint are not), passed
# to transmission-remote with -ne. Without credentials (e.g. auth set in a mounted settings.json) the 401 is enough.
set -u
port=$(jq -r '.["rpc-port"] // .["rpc_port"] // 9091' /config/settings.json 2>/dev/null) || port=9091
[ -n "$port" ] || port=9091

if [ -z "${TR_AUTH:-}" ] && [ -n "${TRANSMISSION_RPC_USERNAME:-}" ]; then
  TR_AUTH="$TRANSMISSION_RPC_USERNAME:${TRANSMISSION_RPC_PASSWORD:-}"
fi
auth=
if [ -n "${TR_AUTH:-}" ]; then auth=-ne; export TR_AUTH; fi

# shellcheck disable=SC2086
out=$(transmission-remote "127.0.0.1:$port" $auth -si 2>&1) && exit 0
case "$out" in
  *401*|*nauthorized*) exit 0 ;;
esac
echo "$out" >&2
exit 1
