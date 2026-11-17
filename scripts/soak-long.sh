#!/usr/bin/env bash
# Multi-day soak (X6 follow-up): scripts/soak.sh in long mode, in a fully isolated copy under $SOAK_LONG_DIR. See docs/phase4/soak-long.md.
#   scripts/soak-long.sh start|status|sync|rotate|stop|collect|clean     (commands and env: see scripts/soak.sh)
# Env: PROJ=soaklong, SOAK_LONG_DIR=target/soak-long (data/, bin/, compose.yml, pid files), SOAK_OUT=ci-logs/soak-long,
#   SOAK_TIMEOUT=259200 (72 h hard limit), SOAK_NTORRENTS=40, SOAK_WORKERS=3, SRC_BIN, FORCE=1. Tags, project, network are derived from PROJ.
root="${SOAK_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
export SOAK_ROOT="$root" SOAK_MODE=long PROJ="${PROJ:-soaklong}" SOAK_TIMEOUT="${SOAK_TIMEOUT:-259200}"
export SOAK_LONG_DIR="${SOAK_LONG_DIR:-$root/target/soak-long}"
if [ "$PROJ" != soaklong ] && [ "$SOAK_LONG_DIR" = "$root/target/soak-long" ]; then echo "FAIL: PROJ=$PROJ needs its own SOAK_LONG_DIR (the default holds the soaklong run)"; exit 1; fi
export SOAK_DIR="$SOAK_LONG_DIR/data" BIN_DIR="$SOAK_LONG_DIR/bin" COMPOSE="$SOAK_LONG_DIR/compose.yml"
export SOAK_OUT="${SOAK_OUT:-$root/ci-logs/soak-long}" SOAK_RESULTS="${SOAK_RESULTS:-$root/docs/phase4/soak-long-results.md}"
exec "$(dirname "${BASH_SOURCE[0]}")/soak.sh" "$@"
