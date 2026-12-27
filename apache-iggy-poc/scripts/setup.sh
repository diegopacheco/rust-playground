#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

for tool in cargo podman podman-compose curl lsof; do
  require "$tool"
done

podman-compose pull
cargo fetch
log "setup done"
