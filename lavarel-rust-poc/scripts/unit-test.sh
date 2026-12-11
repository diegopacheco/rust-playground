#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require cargo
require bun

run_counted backend-unit passed bash -c "cd '$ROOT/backend' && cargo test --release --lib"
run_counted frontend-unit pass bash -c "cd '$ROOT/frontend' && bun run test"
