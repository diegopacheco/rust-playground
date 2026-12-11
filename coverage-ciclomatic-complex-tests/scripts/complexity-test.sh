#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require jq
require arborist

backend_report="$REPORTS/backend/complexity.json"
( cd "$BACKEND" && arborist . --gitignore --format json ) >"$backend_report"
log "backend top 10 functions by cyclomatic complexity:"
jq -r '[.[] | .path as $p | .functions[] | {c: .cyclomatic, at: "\($p):\(.start_line) \(.name)"}]
  | sort_by(-.c) | .[:10][] | "\(.c) \(.at)"' "$backend_report"
over="$(jq -r --argjson gate "$COMPLEXITY_GATE" '.[] | .path as $p | .functions[]
  | select(.cyclomatic > $gate) | "\($p):\(.start_line) \(.name) \(.cyclomatic)"' "$backend_report")"
[ -z "$over" ] || { printf "%s\n" "$over" >&2; fail "backend functions over cyclomatic $COMPLEXITY_GATE"; }

frontend_report="$REPORTS/frontend/complexity.json"
( cd "$FRONTEND" && bunx oxlint -c oxlint.report.json --format json src e2e ) >"$frontend_report" || true
jq -e '.diagnostics' "$frontend_report" >/dev/null || fail "oxlint did not write a json report"
log "frontend top 10 functions by cyclomatic complexity:"
jq -r '[.diagnostics[] | select(.code == "eslint(complexity)")
  | {c: (.message | capture("complexity of (?<n>[0-9]+)").n | tonumber), at: "\(.filename):\(.labels[0].span.line) \(.message | split(" has")[0])"}]
  | sort_by(-.c) | .[:10][] | "\(.c) \(.at)"' "$frontend_report"
( cd "$FRONTEND" && bunx oxlint -c .oxlintrc.json src e2e ) || fail "frontend functions over cyclomatic $COMPLEXITY_GATE"
log "complexity gate passed: no function over $COMPLEXITY_GATE"
