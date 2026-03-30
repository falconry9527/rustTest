#!/usr/bin/env bash
set -euo pipefail
export DATABASE_URL='mysql://root:ZAqbXlUeg0nnmWRXzyLbhSc9AXuZh4m9@127.0.0.1:3306/pledge_v21'

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

export CARGO_HOME="${CARGO_HOME:-$ROOT_DIR/.cargo}"
export BACKEND_PORT="${BACKEND_PORT:-3001}"
export FRONTEND_PORT="${FRONTEND_PORT:-5173}"

if [[ -z "${DATABASE_URL:-}" ]]; then
  echo "DATABASE_URL is required."
  echo "Example:"
  echo "  DATABASE_URL='mysql://USER:PASSWORD@localhost:3306/rust_auth_demo'"
  exit 1
fi

echo "[start] backend: $BACKEND_PORT"
echo "[start] frontend: $FRONTEND_PORT"

if [[ ! -d "$ROOT_DIR/frontend/node_modules" ]]; then
  echo "[start] installing frontend dependencies..."
  (cd "$ROOT_DIR/frontend" && npm install)
fi

echo "[start] running backend and frontend..."

(cd "$ROOT_DIR/backend" && cargo run) &
BACKEND_PID=$!

(cd "$ROOT_DIR/frontend" && npm run dev -- --port "$FRONTEND_PORT") &
FRONTEND_PID=$!

cleanup() {
  echo "[start] stopping..."
  kill "$BACKEND_PID" "$FRONTEND_PID" 2>/dev/null || true
}
trap cleanup INT TERM EXIT

wait "$BACKEND_PID"

