#!/bin/sh
# U11a daemon entry: soak settings, dead-end route (uTP), log to /logs/$NAME.log (append; the driver truncates leech logs)
set -e
mkdir -p /cfg /logs
[ -f /cfg/settings.json ] || cp /u11s/settings.json /cfg/settings.json
i=0
until python3 /u11s/addroute.py tracker; do i=$((i + 1)); [ "$i" -ge 30 ] && { echo "addroute failed" >&2; exit 1; }; sleep 1; done
exec "$DAEMON_BIN" -f -g /cfg --log-level="$LOG_LEVEL" >>"/logs/$NAME.log" 2>&1
