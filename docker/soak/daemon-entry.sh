#!/bin/sh
# Entry point of every daemon container of the soak (reference and Rust). The config and download directories are
# persistent bind mounts (target/soak/{cfg,dl}/<name>). The log (stderr: log lines, panic and abort messages) goes to
# /logs/<name>.log (target/soak/logs), so that the driver can read the last lines of a daemon that died.
# `timeout` is only a safety net (the driver stops the daemons at the end of the soak with the RPC session_close).
# addroute.py gives the container a dead-end default route (via the tracker container, which does not forward) so that
# libtransmission believes it has a source address and sends UDP (uTP); the network stays internal.
set -e
mkdir -p /cfg /logs
[ -f /cfg/settings.json ] || cp /soak-bin/settings.json /cfg/settings.json
i=0
until python3 /soak-bin/addroute.py tracker; do      # the tracker container may not be resolvable yet
  i=$((i + 1)); [ "$i" -ge 30 ] && { echo "addroute failed" >&2; exit 1; }
  sleep 1
done
exec timeout -s TERM "${DAEMON_TIMEOUT:-30000}" "$DAEMON_BIN" -f -g /cfg --log-level=info >>"/logs/$SOAK_NAME.log" 2>&1
