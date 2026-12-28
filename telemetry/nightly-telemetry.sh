#!/usr/bin/env bash
# Nightly telemetry wrapper: sync -> 7d regression check -> 7d UTC markdown report.
set -euo pipefail
umask 077

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DATA_DIR="${SYNC_DATA_DIR:-$SCRIPT_DIR}"
RT_DIR="$DATA_DIR/synced/rt"
VPN_DIR="$DATA_DIR/synced/vpn"
WEB_DIR="$DATA_DIR/synced/web"
LOG_FILE="$DATA_DIR/telemetry-sync.log"

sync_rc=0
"$SCRIPT_DIR/sync-telemetry.sh" "$@" || sync_rc=$?
(( sync_rc == 0 )) || echo "WARN: sync-telemetry.sh exited with status $sync_rc" >&2

check_rc=0
python3 -B "$SCRIPT_DIR/check-telemetry-regressions.py" \
  --rt-dir "$RT_DIR" --vpn-dir "$VPN_DIR" \
  --window-days 7 --format text --exit-on-alert || check_rc=$?
(( check_rc == 0 )) || echo "WARN: check-telemetry-regressions.py exited with status $check_rc" >&2

echo ""

report_rc=0
python3 -B "$SCRIPT_DIR/daily-utc-report.py" \
  --rt-dir "$RT_DIR" --vpn-dir "$VPN_DIR" --web-dir "$WEB_DIR" \
  --log-files "$LOG_FILE" --days 7 --format markdown || report_rc=$?
(( report_rc == 0 )) || echo "ERROR: daily-utc-report.py exited with status $report_rc" >&2

(( sync_rc == 0 )) || exit "$sync_rc"
(( check_rc <= 1 )) || exit "$check_rc"
(( report_rc == 0 )) || exit "$report_rc"
(( check_rc == 0 )) || exit 1
