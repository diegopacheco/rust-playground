#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

iggy_ready || fail "iggy is not running, run ./scripts/start-all.sh first"
url="$(service_url iggy-ui)"
log "opening $url"
if command -v open >/dev/null 2>&1; then open "$url"; else xdg-open "$url"; fi
