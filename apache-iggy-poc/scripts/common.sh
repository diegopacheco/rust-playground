#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRIPTS="$ROOT/scripts"
LOGS="$ROOT/.run/logs"
BIN="$ROOT/target/release/apache-iggy-poc"
CONTAINER="apache-iggy-poc"
cd "$ROOT"

mkdir -p "$LOGS"

service_names() {
  cut -d= -f1 "$SCRIPTS/ports.env"
}

service_port() {
  awk -F= -v n="$1" '$1==n{print $2; exit}' "$SCRIPTS/ports.env"
}

service_url() {
  local port
  port="$(service_port "$1")"
  case "$1" in
    iggy) printf "iggy://localhost:%s\n" "$port" ;;
    iggy-ui) printf "http://localhost:%s/ui\n" "$port" ;;
  esac
}

export IGGY_USERNAME="${IGGY_USERNAME:-iggy}"
export IGGY_PASSWORD="${IGGY_PASSWORD:-iggy}"
export IGGY_TCP_PORT="$(service_port iggy)"
export IGGY_WEB_PORT="$(service_port iggy-ui)"
export IGGY_URL="iggy://$IGGY_USERNAME:$IGGY_PASSWORD@127.0.0.1:$IGGY_TCP_PORT"

port_pid() {
  lsof -ti "tcp:$1" -sTCP:LISTEN 2>/dev/null | head -1 || true
}

port_up() {
  [ -n "$(port_pid "$1")" ]
}

iggy_running() {
  [ "$(podman inspect -f '{{.State.Running}}' "$CONTAINER" 2>/dev/null || true)" = "true" ]
}

iggy_ready() {
  curl -fsS "http://127.0.0.1:$IGGY_WEB_PORT/ping" >/dev/null 2>&1
}

wait_iggy_ready() {
  local tries
  tries=60
  while [ "$tries" -gt 0 ]; do
    if iggy_ready; then return 0; fi
    sleep 1
    tries=$((tries - 1))
  done
  return 1
}

run_tests() {
  local label out count
  label="$1"
  shift
  out="$LOGS/$label.out"
  if ! cargo test --release "$@" >"$out" 2>&1; then
    cat "$out" >&2
    fail "$label tests failed"
  fi
  count="$(awk '/^test result: ok/ { total += $4 } END { print total + 0 }' "$out")"
  [ "$count" -gt 0 ] || fail "$label ran 0 tests"
  log "$label: $count tests passed"
}

require() {
  command -v "$1" >/dev/null 2>&1 || fail "$1 is required but not installed"
}

log() {
  printf "%s\n" "$*"
}

fail() {
  printf "ERROR: %s\n" "$*" >&2
  exit 1
}
