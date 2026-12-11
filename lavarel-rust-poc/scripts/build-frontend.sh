#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require bun
export_frontend_env
log "building frontend against $VITE_API_URL"
( cd "$ROOT/frontend" && bun run build ) || fail "frontend build failed"
log "frontend built: $ROOT/frontend/dist"
