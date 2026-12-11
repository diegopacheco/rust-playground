#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

require cargo

run_counted backend-integration passed bash -c "cd '$ROOT/backend' && cargo test --release --test tasks"
