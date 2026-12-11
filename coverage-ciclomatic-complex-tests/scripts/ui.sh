#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

port="$(service_port frontend)"
port_up "$port" || fail "frontend is not running on $port, run ./scripts/start-all.sh first"
log "opening $(service_url frontend)"
open_url "$(service_url frontend)"
