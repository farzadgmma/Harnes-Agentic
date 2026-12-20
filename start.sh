#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
export MNA_DATA_DIR="$ROOT/data"
export MNA_PORT="${MNA_PORT:-1234}"
export TMPDIR="$MNA_DATA_DIR/tmp"
export PIP_CACHE_DIR="$MNA_DATA_DIR/cache/pip"
export npm_config_cache="$MNA_DATA_DIR/cache/npm"
export npm_config_loglevel="silent"
export PLAYWRIGHT_BROWSERS_PATH="$MNA_DATA_DIR/cache/playwright"
mkdir -p "$TMPDIR" "$PIP_CACHE_DIR" "$npm_config_cache" "$PLAYWRIGHT_BROWSERS_PATH" "$MNA_DATA_DIR/logs"
if [ ! -d .venv ]; then python3 -m venv .venv; fi
.venv/bin/python -m pip install --disable-pip-version-check --cache-dir "$PIP_CACHE_DIR" -r requirements.txt
exec .venv/bin/python -m uvicorn app.main:app --host 127.0.0.1 --port "$MNA_PORT"
