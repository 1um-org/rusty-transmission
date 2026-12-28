#!/usr/bin/env bash
# Verify that Docker applied the 60-second shutdown grace from the Unraid template.
set -euo pipefail

if ! stop_timeout="$(docker inspect --format '{{.Config.StopTimeout}}' rusty-transmission 2>/dev/null)"; then
  echo "ERROR: cannot inspect rusty-transmission stop timeout" >&2
  exit 1
fi
if [[ "$stop_timeout" != 60 ]]; then
  echo "ERROR: rusty-transmission needs --stop-timeout=60 in the applied template" >&2
  exit 1
fi
echo "rusty-transmission stop timeout is 60 seconds"
