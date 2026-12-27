#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require podman-compose
podman-compose down
if iggy_running; then fail "iggy is still running"; fi
log "stopped"
