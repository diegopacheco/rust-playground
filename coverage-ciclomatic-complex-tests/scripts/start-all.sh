#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

log "starting"
[ -x "$BACKEND/target/release/parcelhub" ] || "$SCRIPTS/build-backend.sh"
[ -f "$FRONTEND/dist/index.html" ] || "$SCRIPTS/build-frontend.sh"

backend_port="$(service_port backend)"
frontend_port="$(service_port frontend)"

start_bg backend "$BACKEND" env PORT="$backend_port" REPORTS_DIR="$REPORTS" ./target/release/parcelhub
wait_port_up "$backend_port" 60 || fail "backend did not open port $backend_port, see $LOGS/backend.log"
log "backend up on $(service_url backend)"

start_bg frontend "$FRONTEND" env PORT="$frontend_port" BACKEND_URL="http://127.0.0.1:$backend_port" bunx vite preview
wait_port_up "$frontend_port" 60 || fail "frontend did not open port $frontend_port, see $LOGS/frontend.log"
log "frontend up on $(service_url frontend)"

"$SCRIPTS/status.sh"

log "links"
for name in $(service_names); do
  printf "%-10s %s\n" "$name" "$(service_url "$name")"
done
