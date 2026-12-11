#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

log "tests started"
"$SCRIPTS/unit-test.sh"
"$SCRIPTS/property-test.sh"
"$SCRIPTS/integration-test.sh"
"$SCRIPTS/coverage-test.sh"
"$SCRIPTS/complexity-test.sh"
"$SCRIPTS/e2e-test.sh"

log "tests per type"
for file in "$REPORTS"/*/tests-*.xml; do
  printf "%-36s %s tests\n" "${file#$REPORTS/}" "$(count_cases "$file")"
done
log "tests passed"
