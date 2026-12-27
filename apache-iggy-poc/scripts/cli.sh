#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

[ -x "$BIN" ] || "$SCRIPTS/build-all.sh"
exec "$BIN" "$@"
