#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

if ! iggy_running; then
  trap '"$SCRIPTS/stop-all.sh"' EXIT
  "$SCRIPTS/start-all.sh"
fi

run_tests integration --test broker
