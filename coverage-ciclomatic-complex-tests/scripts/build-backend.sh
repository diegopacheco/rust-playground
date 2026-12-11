#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require cargo
( cd "$BACKEND" && cargo build --release ) || fail "backend build failed"
log "backend built: backend/target/release/parcelhub"
