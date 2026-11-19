#!/bin/sh
# Entry point of every daemon container of the swarm (reference and Rust): install the static settings, then run
# the daemon in the foreground exactly as `transmission-daemon -f -g /cfg`. DAEMON_BIN names the binary, SWARM_LOG_LEVEL
# (default info; error|critical|warn|info|debug|trace) the log level.
# U8 settings injection: if /cfg/u8-overrides.json exists (written by the U8 driver, which sees every daemon's config volume at
# /cfgs/<daemon>) its keys are merged over /swarm/settings.json before the daemon starts. The file stays across container
# restarts (restart: always, used by the u8-watch scenarios: RPC session_close, then compose restarts the container).
set -e
mkdir -p /cfg
cp /swarm/settings.json /cfg/settings.json
if [ -f /cfg/u8-overrides.json ]; then
  python3 - <<'PY'
import json
s = json.load(open("/swarm/settings.json"))
s.update(json.load(open("/cfg/u8-overrides.json")))
json.dump(s, open("/cfg/settings.json", "w"), indent=1)
PY
fi
# SWARM_ROUTE=1: install a dead-end default route (tools/swarm/addroute.py) so that libtransmission believes it has a
# source address and sends UDP (UDP trackers, uTP, DHT). Needs CAP_NET_ADMIN (granted in compose.yml).
if [ "${SWARM_ROUTE:-0}" = 1 ]; then python3 /swarm/addroute.py tracker; fi
exec "$DAEMON_BIN" -f -g /cfg --log-level="${SWARM_LOG_LEVEL:-info}"
