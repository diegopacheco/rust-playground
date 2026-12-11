#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require cargo
log "building backend (release)"
( cd "$ROOT/backend" && cargo build --release ) || fail "backend build failed"
log "backend built: $BACKEND_BIN"
