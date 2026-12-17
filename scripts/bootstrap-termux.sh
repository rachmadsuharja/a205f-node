#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

command -v rustc >/dev/null 2>&1 || {
  echo "Rust is not installed. Run: pkg install rust clang make pkg-config openssl git" >&2
  exit 1
}
command -v cargo >/dev/null 2>&1 || { echo "Cargo is missing from PATH." >&2; exit 1; }
command -v openssl >/dev/null 2>&1 || { echo "OpenSSL CLI is required to generate an API key: pkg install openssl-tool" >&2; exit 1; }

if [[ ! -f .env ]]; then
  API_KEY="$(openssl rand -hex 32)"
  cat > .env <<ENV
A20_BIND=127.0.0.1:8080
A20_API_KEY=${API_KEY}
A20_DATA_DIR=./data
A20_CORS_ORIGINS=
A20_LOG_LEVEL=info
A20_LOG_FORMAT=json
A20_MAX_CONCURRENT_REQUESTS=48
A20_REQUEST_TIMEOUT_SECS=15
ENV
  chmod 600 .env
  echo "Created .env with a new random API key. Keep it private."
else
  echo ".env already exists; leaving it unchanged."
fi

mkdir -p data logs
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
echo "Building A205F Node in release mode (CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS})..."
cargo build --release

echo
echo "Build complete. Run: ./scripts/start.sh"
echo "Default bind: 127.0.0.1:8080 (loopback only)."
echo "Data directory: ${ROOT_DIR}/data"
