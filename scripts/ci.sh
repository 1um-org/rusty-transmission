#!/usr/bin/env bash
# CI entry point (D-011). Runs every step inside the dev container via scripts/dev.sh.
# Usage (from the host): scripts/ci.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$root/scripts/dev.sh" bash /w/scripts/ci-inner.sh
