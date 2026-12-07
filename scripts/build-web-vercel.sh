#!/usr/bin/env bash
# Vercel build entry point for app.kinora.baen.io.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/build-web.sh
