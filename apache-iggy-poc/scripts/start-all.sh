#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require podman-compose

if iggy_running; then
  log "iggy already running"
else
  for name in $(service_names); do
    port="$(service_port "$name")"
    if port_up "$port"; then fail "port $port for $name is already in use"; fi
  done
  podman-compose up -d
fi

wait_iggy_ready || fail "iggy did not answer, see: podman logs $CONTAINER"

"$SCRIPTS/status.sh"

log "links"
for name in $(service_names); do
  printf "%-10s %s\n" "$name" "$(service_url "$name")"
done
