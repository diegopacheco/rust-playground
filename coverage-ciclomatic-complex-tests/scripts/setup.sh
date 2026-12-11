#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

log "setup started"
require cargo
require rustup
require bun
require jq

[ -n "$(nightly_toolchain)" ] || rustup toolchain install nightly --component llvm-tools-preview
rustup component add llvm-tools-preview --toolchain "$(nightly_toolchain)"
command -v cargo-nextest >/dev/null 2>&1 || cargo install cargo-nextest --locked
command -v cargo-llvm-cov >/dev/null 2>&1 || cargo install cargo-llvm-cov --locked
command -v arborist >/dev/null 2>&1 || cargo install arborist-cli --locked

( cd "$BACKEND" && cargo fetch )
( cd "$FRONTEND" && bun install && bunx playwright install chromium )

for entry in /.run/ /reports/; do
  grep -qxF "$entry" "$ROOT/.gitignore" 2>/dev/null || printf "%s\n" "$entry" >>"$ROOT/.gitignore"
done

log "setup done"
