#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PID_FILE="$ROOT_DIR/data/a205f-node-supervisor.pid"
if [[ -f "$PID_FILE" ]]; then
  SUPERVISOR_PID="$(cat "$PID_FILE")"
  kill "$SUPERVISOR_PID" 2>/dev/null || true
  sleep 1
  rm -f "$PID_FILE"
fi
pkill -x a205f-node 2>/dev/null || true
termux-wake-unlock 2>/dev/null || true
echo "A205F Node supervisor and server process stopped (if they were running)."
