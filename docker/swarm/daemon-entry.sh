#!/bin/sh
# Entry point of every daemon container of the swarm (reference and Rust): install the static settings, then run
# the daemon in the foreground exactly as `transmission-daemon -f -g /cfg`. DAEMON_BIN names the binary, SWARM_LOG_LEVEL
# (default info; error|critical|warn|info|debug|trace) the log level.
set -e
mkdir -p /cfg
cp /swarm/settings.json /cfg/settings.json
# SWARM_ROUTE=1: install a dead-end default route (tools/swarm/addroute.py) so that libtransmission believes it has a
# source address and sends UDP (UDP trackers, uTP, DHT). Needs CAP_NET_ADMIN (granted in compose.yml).
if [ "${SWARM_ROUTE:-0}" = 1 ]; then python3 /swarm/addroute.py tracker; fi
exec "$DAEMON_BIN" -f -g /cfg --log-level="${SWARM_LOG_LEVEL:-info}"
