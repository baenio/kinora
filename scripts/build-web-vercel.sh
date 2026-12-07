#!/usr/bin/env bash
# Vercel build entry point for the browser app.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/build-web.sh
