#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ ! -f .env ]]; then
  echo "Missing .env. Run ./scripts/bootstrap-termux.sh first." >&2
  exit 1
fi
if [[ ! -x target/release/a205f-node ]]; then
  echo "Release binary not found. Run ./scripts/bootstrap-termux.sh first." >&2
  exit 1
fi

set -a
# shellcheck disable=SC1091
source .env
set +a
exec ./target/release/a205f-node
