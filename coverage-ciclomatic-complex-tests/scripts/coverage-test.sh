#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require jq
nightly="$(nightly_toolchain)"
[ -n "$nightly" ] || fail "a nightly toolchain is needed for branch coverage, run ./scripts/setup.sh"

report="$REPORTS/backend/coverage.json"
( cd "$BACKEND" && cargo "+$nightly" llvm-cov nextest --release --branch --no-tests=fail \
  --ignore-filename-regex 'src/main\.rs$' --json --summary-only --output-path "$report" ) || fail "backend coverage run failed"
read -r lc lt lp bc bt bp < <(jq -r '.data[0].totals
  | "\(.lines.covered) \(.lines.count) \(.lines.percent) \(.branches.covered) \(.branches.count) \(.branches.percent)"' "$report")
log "backend lines: $lc of $lt covered, $lp%"
log "backend branches: $bc of $bt covered, $bp%"
[ "$lt" -gt 0 ] || fail "backend measured 0 lines"
at_least "$lp" "$LINE_GATE" || fail "backend line coverage $lp% is under $LINE_GATE%"
at_least "$bp" "$BRANCH_GATE" || fail "backend branch coverage $bp% is under $BRANCH_GATE%"

status=0
( cd "$FRONTEND" && bunx vitest run --coverage ) || status=$?
summary="$FRONTEND/coverage/coverage-summary.json"
[ -f "$summary" ] || fail "$summary missing, the frontend test run failed"
cp "$summary" "$REPORTS/frontend/coverage.json"
read -r lp lc lt < <(jq -r '.total.lines | "\(.pct) \(.covered) \(.total)"' "$summary")
read -r bp bc bt < <(jq -r '.total.branches | "\(.pct) \(.covered) \(.total)"' "$summary")
log "frontend lines: $lc of $lt covered, $lp%"
log "frontend branches: $bc of $bt covered, $bp%"
[ "$lt" -gt 0 ] || fail "frontend measured 0 lines"
at_least "$lp" "$LINE_GATE" || fail "frontend line coverage $lp% is under $LINE_GATE%"
at_least "$bp" "$BRANCH_GATE" || fail "frontend branch coverage $bp% is under $BRANCH_GATE%"
[ "$status" -eq 0 ] || fail "vitest exited with $status"
log "coverage gates passed"
