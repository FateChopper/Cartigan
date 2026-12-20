#!/usr/bin/env bash
# Release builds always go through the original Alpha certificate check.
set -euo pipefail
exec python3 "$(dirname "$0")/build-preview.py" "$@"
