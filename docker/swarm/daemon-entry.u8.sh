#!/bin/sh
# U8 entry point (override of docker/swarm/daemon-entry.sh, see compose.u8.yml): as the base entry script, plus settings
# injection: if /cfg/u8-overrides.json exists (written by the driver, which mounts /cfg of every daemon at /cfg/<daemon>) its
# keys are merged over /swarm/settings.json before the daemon starts. The file stays across container restarts
# (restart: always, used by the u8-watch scenarios: RPC session_close, then compose restarts the container).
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
if [ "${SWARM_ROUTE:-0}" = 1 ]; then python3 /swarm/addroute.py tracker; fi
exec "$DAEMON_BIN" -f -g /cfg --log-level="${SWARM_LOG_LEVEL:-info}"
