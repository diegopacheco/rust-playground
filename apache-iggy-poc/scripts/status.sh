#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

printf "%-10s %-6s %-6s %s\n" SERVICE PORT STATE PID
for name in $(service_names); do
  port="$(service_port "$name")"
  pid="$(port_pid "$port")"
  if iggy_running && [ -n "$pid" ]; then
    printf "%-10s %-6s %-6s %s\n" "$name" "$port" UP "$pid"
  else
    printf "%-10s %-6s %-6s %s\n" "$name" "$port" DOWN "-"
  fi
done
