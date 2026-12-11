#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

log "setup started"

require cargo
require bun

( cd "$ROOT/backend" && cargo fetch )
( cd "$ROOT/frontend" && bun install )

"$SCRIPTS/build-backend.sh"

export_backend_env
fresh_db=0
[ -f "$SQLITE_FILE" ] || fresh_db=1
( cd "$ROOT/backend" && "$BACKEND_BIN" migrate --no-interaction )
if [ "$fresh_db" -eq 1 ]; then
  ( cd "$ROOT/backend" && "$BACKEND_BIN" db:seed --no-interaction )
fi

if ! grep -q '^\.run/$' "$ROOT/.gitignore" 2>/dev/null; then
  printf ".run/\n" >>"$ROOT/.gitignore"
fi

log "setup done"
