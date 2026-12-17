#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail

BASE_URL="${A20_BASE_URL:-http://127.0.0.1:8080}"
curl --fail --silent --show-error "${BASE_URL}/healthz" >/dev/null
curl --fail --silent --show-error "${BASE_URL}/readyz" >/dev/null
echo "A205F Node is healthy at ${BASE_URL}"
