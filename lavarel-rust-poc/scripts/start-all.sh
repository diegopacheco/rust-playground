#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

[ -x "$BACKEND_BIN" ] || fail "backend not built, run ./scripts/build-all.sh first"
[ -f "$ROOT/frontend/dist/index.html" ] || fail "frontend not built, run ./scripts/build-all.sh first"

export_backend_env
( cd "$ROOT/backend" && "$BACKEND_BIN" migrate --no-interaction ) >"$LOGS/migrate.log" 2>&1 || fail "migrations failed, see $LOGS/migrate.log"

start_bg backend "$ROOT/backend" "$BACKEND_BIN" serve
wait_port_up "$(service_port backend)" 60 || fail "backend did not open port $(service_port backend), see $LOGS/backend.log"
log "backend up on $(service_url backend)"

export_frontend_env
start_bg frontend "$ROOT/frontend" bun run preview
wait_port_up "$(service_port frontend)" 60 || fail "frontend did not open port $(service_port frontend), see $LOGS/frontend.log"
log "frontend up on $(service_url frontend)"

"$SCRIPTS/status.sh"

log "links"
for name in $(service_names); do
  printf "%-14s %s\n" "$name" "$(service_url "$name")"
done
