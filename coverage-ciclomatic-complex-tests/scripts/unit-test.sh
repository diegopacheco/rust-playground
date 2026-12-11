#!/usr/bin/env bash
set -euo pipefail
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/common.sh"

backend_tests unit 'kind(lib) & not test(/::props::/)'
frontend_tests unit
