#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"
if [[ ! -f .env ]]; then
  echo "Missing .env" >&2
  exit 1
fi
set -a
# shellcheck disable=SC1091
source .env
set +a
BASE_URL="${A20_BASE_URL:-http://127.0.0.1:8080}"
: "${A20_API_KEY:?A20_API_KEY must be set in .env}"
curl --fail --silent --show-error \
  --request POST \
  --header "x-api-key: ${A20_API_KEY}" \
  "${BASE_URL}/api/v1/admin/backup"
echo
