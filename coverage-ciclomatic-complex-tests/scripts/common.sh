#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRIPTS="$ROOT/scripts"
RUN="$ROOT/.run"
LOGS="$RUN/logs"
REPORTS="$ROOT/reports"
BACKEND="$ROOT/backend"
FRONTEND="$ROOT/frontend"
LINE_GATE=80
BRANCH_GATE=70
COMPLEXITY_GATE=15
cd "$ROOT"

mkdir -p "$RUN" "$LOGS" "$REPORTS/backend" "$REPORTS/frontend"

SERVICES="$(grep -v '^[[:space:]]*#' "$SCRIPTS/ports.env" | grep '=' || true)"

service_names() {
  printf "%s\n" "$SERVICES" | sed '/^$/d' | cut -d= -f1
}

service_port() {
  printf "%s\n" "$SERVICES" | sed '/^$/d' | awk -F= -v n="$1" '$1==n{print $2; exit}'
}

service_url() {
  case "$1" in
    backend) printf "http://localhost:%s/api\n" "$(service_port "$1")" ;;
    *) printf "http://localhost:%s\n" "$(service_port "$1")" ;;
  esac
}

port_pid() {
  lsof -ti "tcp:$1" -sTCP:LISTEN 2>/dev/null | head -1 || true
}

port_up() {
  [ -n "$(port_pid "$1")" ]
}

wait_port_up() {
  local tries
  tries="${2:-60}"
  while [ "$tries" -gt 0 ]; do
    if port_up "$1"; then return 0; fi
    sleep 1
    tries=$((tries - 1))
  done
  return 1
}

wait_port_down() {
  local tries
  tries="${2:-30}"
  while [ "$tries" -gt 0 ]; do
    if ! port_up "$1"; then return 0; fi
    sleep 1
    tries=$((tries - 1))
  done
  return 1
}

start_bg() {
  local name dir
  name="$1"
  dir="$2"
  shift 2
  if [ -f "$RUN/$name.pid" ] && kill -0 "$(cat "$RUN/$name.pid")" 2>/dev/null; then
    log "$name already running"
    return 0
  fi
  ( cd "$dir" && exec "$@" >"$LOGS/$name.log" 2>&1 ) &
  echo $! >"$RUN/$name.pid"
  log "$name started pid $!"
}

stop_bg() {
  local name pid port
  name="$1"
  if [ -f "$RUN/$name.pid" ]; then
    pid="$(cat "$RUN/$name.pid")"
    if kill -0 "$pid" 2>/dev/null; then
      pkill -TERM -P "$pid" 2>/dev/null || true
      kill -TERM "$pid" 2>/dev/null || true
    fi
    rm -f "$RUN/$name.pid"
  fi
  port="$(service_port "$name")"
  wait_port_down "$port" 10 || true
  pid="$(port_pid "$port")"
  if [ -n "$pid" ]; then kill -KILL "$pid" 2>/dev/null || true; fi
  log "$name stopped"
}

open_url() {
  if command -v open >/dev/null 2>&1; then
    open "$1"
  elif command -v xdg-open >/dev/null 2>&1; then
    xdg-open "$1"
  else
    fail "no browser opener found, open $1 manually"
  fi
}

require() {
  command -v "$1" >/dev/null 2>&1 || fail "$1 is required but not installed, run ./scripts/setup.sh"
}

nightly_toolchain() {
  rustup toolchain list | awk '/^nightly/{print $1; exit}'
}

nextest_junit() {
  printf "%s\n" "$BACKEND/target/nextest/default/junit.xml"
}

count_cases() {
  [ -f "$1" ] || { echo 0; return 0; }
  grep -o '<testcase' "$1" | wc -l | tr -d ' '
}

check_ran() {
  local label file count
  label="$1"
  file="$2"
  count="$(count_cases "$file")"
  log "$label: $count tests ran, report $file"
  [ "$count" -gt 0 ] || fail "$label ran 0 tests"
}

backend_tests() {
  local kind filter status
  kind="$1"
  filter="$2"
  status=0
  rm -f "$(nextest_junit)"
  ( cd "$BACKEND" && cargo nextest run --release --no-tests=fail -E "$filter" ) || status=$?
  [ -f "$(nextest_junit)" ] && cp "$(nextest_junit)" "$REPORTS/backend/tests-$kind.xml"
  [ "$status" -eq 0 ] || fail "backend $kind tests failed"
  check_ran "backend $kind" "$REPORTS/backend/tests-$kind.xml"
}

frontend_tests() {
  local kind out status
  kind="$1"
  out="$REPORTS/frontend/tests-$kind.xml"
  status=0
  ( cd "$FRONTEND" && bunx vitest run --project "$kind" --reporter=default --reporter=junit --outputFile.junit="$out" ) || status=$?
  [ "$status" -eq 0 ] || fail "frontend $kind tests failed"
  check_ran "frontend $kind" "$out"
}

at_least() {
  awk -v p="$1" -v g="$2" 'BEGIN { exit !(p >= g) }'
}

log() {
  printf "%s\n" "$*"
}

fail() {
  printf "ERROR: %s\n" "$*" >&2
  exit 1
}
