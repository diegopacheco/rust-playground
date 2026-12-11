#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require sqlite3
[ -f "$SQLITE_FILE" ] || fail "no database at backend/storage/app/database.sqlite, run ./scripts/setup.sh first"
exec sqlite3 -header -column "$SQLITE_FILE" "$@"
