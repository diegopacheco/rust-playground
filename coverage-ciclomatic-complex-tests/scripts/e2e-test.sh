#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

frontend_port="$(service_port frontend)"
started=0
if ! port_up "$frontend_port"; then
  "$SCRIPTS/start-all.sh"
  started=1
fi

status=0
( cd "$FRONTEND" && FRONTEND_URL="$(service_url frontend)" bunx playwright test ) || status=$?
[ "$started" -eq 0 ] || "$SCRIPTS/stop-all.sh"
[ "$status" -eq 0 ] || fail "frontend e2e tests failed"
check_ran "frontend e2e" "$REPORTS/frontend/tests-e2e.xml"
