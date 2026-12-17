# A205F Node

**A lightweight, self-hosted API server built with Rust for Android devices running Termux.**

A205F Node turns a spare Samsung Galaxy A20 into a small application server for personal APIs, automation, and low-volume integrations. It uses a single Rust process and SQLite, keeping deployment and maintenance practical on a mobile device.

> **Target device:** Samsung Galaxy A20 · Android 11 · ARM64 · 3 GB RAM · Termux  
> **Release:** `0.1.0` — initial release
>
> **Status:** The project includes CI and automated tests, but has not yet completed device-level validation on the target phone. Do not rely on it for critical workloads until you have tested it under your own operating conditions.

## Features

- **Rust HTTP server** powered by Tokio and Axum.
- **SQLite persistence** with WAL mode and startup migrations.
- **Authenticated API** using a required API key.
- **REST endpoints** with JSON responses, input validation, and pagination.
- **Operational endpoints** for health, readiness, system information, and metrics.
- **Database backups** through SQLite's online backup mechanism.
- **Resource limits** for request size, concurrency, and request duration.
- **Termux support** with bootstrap, start, stop, health-check, backup, and optional boot scripts.
- **CI checks** for formatting, linting, tests, and release builds.

The initial application resource is `notes`, which provides a persistent CRUD API that can be extended for other use cases.

## Requirements

### Android device

- Samsung Galaxy A20 or another ARM64 Android device.
- Android 11 or later recommended.
- Termux from a supported distribution source.
- At least 1 GB of free internal storage recommended for the initial build and runtime data. More space may be needed depending on the Rust toolchain and dependencies.

Install Termux:Boot from the **same distribution source** as Termux if you plan to enable startup after reboot. Do not mix add-ons from different signing sources.

## Deploy to Termux

### 1. Install build dependencies

Open Termux and run:

```bash
pkg update && pkg upgrade -y
pkg install -y git rust clang make pkg-config openssl-tool curl
```

If the build later reports that OpenSSL is unavailable, install the Termux OpenSSL package:

```bash
pkg install -y openssl
```

Check the device architecture:

```bash
uname -m
rustc --version
cargo --version
```

The expected architecture for the Galaxy A20 is `aarch64`.

### 2. Clone the repository

Replace the URL with your GitHub repository:

```bash
cd "$HOME"
git clone https://github.com/YOUR_GITHUB_USERNAME/a205f-node.git
cd a205f-node
```

### 3. Build the server

```bash
chmod +x scripts/*.sh
CARGO_BUILD_JOBS=1 ./scripts/bootstrap-termux.sh
```

The bootstrap script checks the required tools, creates a `.env` file with a new API key when one does not already exist, prepares the data and log directories, and builds the optimized release binary.

The first build may take some time. Use one Cargo build job on the Galaxy A20 to reduce memory pressure.

### 4. Start and verify

Start the server:

```bash
./scripts/start.sh
```

Keep the Termux session open while testing. In another Termux session, run:

```bash
./scripts/healthcheck.sh
```

A successful check returns HTTP `200` from both `/healthz` and `/readyz`.

### 5. Make an API request

Load the API key from `.env` without printing it into public logs or sharing it:

```bash
API_KEY="$(sed -n 's/^A20_API_KEY=//p' .env)"
```

Create a note:

```bash
curl --fail-with-body \
  -H "x-api-key: ${API_KEY}" \
  -H 'content-type: application/json' \
  -d '{"title":"First note","content":"A205F Node is running."}' \
  http://127.0.0.1:8080/api/v1/notes
```

List notes:

```bash
curl --fail-with-body \
  -H "x-api-key: ${API_KEY}" \
  http://127.0.0.1:8080/api/v1/notes
```

## Configuration

Configuration is read from environment variables when the server starts. The bootstrap script creates `.env` if it does not exist.

| Variable | Default | Description |
|---|---|---|
| `A20_BIND` | `127.0.0.1:8080` | Address and port to listen on. |
| `A20_API_KEY` | Required | API key with at least 32 characters. |
| `A20_DATA_DIR` | `./data` | Directory for database and backups. |
| `A20_DATABASE_PATH` | `./data/a205f-node.sqlite3` | Optional explicit SQLite database path. |
| `A20_CORS_ORIGINS` | Empty | Comma-separated list of exact allowed browser origins. |
| `A20_LOG_LEVEL` | `info` | Log level: `info`, `debug`, or `warn`. |
| `A20_LOG_FORMAT` | `json` | Log format: `json` or `pretty`. |
| `A20_MAX_CONCURRENT_REQUESTS` | `64` | Maximum concurrent requests (`1`–`512`). |
| `A20_REQUEST_TIMEOUT_SECS` | `15` | Request timeout in seconds (`1`–`120`). |

Generate a new API key with:

```bash
openssl rand -hex 32
```

Update `A20_API_KEY` in `.env`, then restart the server for the change to take effect. Never commit `.env` to Git.

### Network access

**Local access (recommended):**

```dotenv
A20_BIND=127.0.0.1:8080
```

**Access from devices on your trusted Wi-Fi network:**

```dotenv
A20_BIND=0.0.0.0:8080
```

With LAN binding enabled, use `http://PHONE_LAN_IP:8080` from another device on the same network. The network must allow device-to-device connections.

A205F Node serves plain HTTP and does not encrypt traffic. For access over the internet, keep the server bound to `127.0.0.1` and use an authenticated VPN or HTTPS tunnel in front of it. **Do not expose the phone's listener directly through router port forwarding.**

## API reference

Base URL (local): `http://127.0.0.1:8080`

All routes under `/api/v1` require this header:

```http
x-api-key: YOUR_SECRET_API_KEY
```

The health endpoints are public and return minimal status information.

### Endpoints

| Method | Path | Authentication | Description |
|---|---|---:|---|
| `GET` | `/healthz` | No | Process liveness check. |
| `GET` | `/readyz` | No | Database readiness check. |
| `GET` | `/api/v1` | Yes | API name and version. |
| `GET` | `/api/v1/system` | Yes | Runtime and system information. |
| `GET` | `/api/v1/metrics` | Yes | Prometheus-format process metrics. |
| `POST` | `/api/v1/admin/backup` | Yes | Create a database snapshot. |
| `GET` | `/api/v1/notes` | Yes | List notes. |
| `POST` | `/api/v1/notes` | Yes | Create a note. |
| `GET` | `/api/v1/notes/{id}` | Yes | Retrieve a note. |
| `PUT` | `/api/v1/notes/{id}` | Yes | Replace a note. |
| `DELETE` | `/api/v1/notes/{id}` | Yes | Delete a note. |

### Notes examples

Create a note:

```bash
curl --fail-with-body \
  -H "x-api-key: ${API_KEY}" \
  -H 'content-type: application/json' \
  -d '{"title":"Deployment checklist","content":"Build, deploy, verify, and back up."}' \
  http://127.0.0.1:8080/api/v1/notes
```

List notes with pagination:

```bash
curl --fail-with-body \
  -H "x-api-key: ${API_KEY}" \
  'http://127.0.0.1:8080/api/v1/notes?limit=25&offset=0'
```

`limit` defaults to `50` and must be between `1` and `100`. `offset` defaults to `0` and must be non-negative.

A note requires a non-empty `title` of at most 160 characters. `content` is optional and limited to 50,000 characters. JSON request bodies are limited to 1 MiB.

## Security

A205F Node is intended for a single administrator and a trusted access path.

- Every application and administrative API route requires the API key in the `x-api-key` header.
- The API key is not returned by the API and should be kept in `.env` or the process environment.
- `.env`, database files, backups, and logs are excluded from Git.
- CORS is disabled unless exact origins are configured. CORS is not a substitute for authentication.
- Request size, concurrency, and duration are bounded.
- SQL queries use parameterized statements.

### Important limitations

A205F Node does not currently provide built-in TLS, multi-user accounts, role-based access control, API-key rotation endpoints, per-client rate limiting, or an administration dashboard. Its API key does not encrypt HTTP traffic.

For remote access, use a trusted VPN or HTTPS tunnel with authentication and access controls. Do not send the API key over an untrusted network.

## Operations

### Stop the server

```bash
./scripts/stop.sh
```

### Enable startup after reboot (optional)

1. Install Termux:Boot from the same distribution source as Termux.
2. Open Termux:Boot once from Android.
3. Run the installation script from the project directory:

   ```bash
   ./scripts/install-boot.sh
   ```

4. Reboot and verify that the service starts.

The boot script uses a wake lock and restarts the process if it exits. Android and Samsung battery-management policies may still stop background processes. Set Termux battery usage to **Unrestricted**, remove it from sleeping-app lists, keep the phone ventilated, and use a reliable power source.

To disable automatic startup:

```bash
rm -f "$HOME/.termux/boot/40-a205f-node"
```

### Logs

Foreground logs appear in the Termux session. When started through Termux:Boot, logs are written to:

```text
logs/server.log
```

Monitor storage use periodically and rotate or archive the log when needed.

### Backups

Create a database snapshot:

```bash
./scripts/backup.sh
```

Backups are stored in `data/backups/` by default. Keep a copy on another device or storage provider; a backup stored only on the phone will not protect against device loss or storage failure.

To restore a backup, stop the server first, copy the chosen snapshot over the configured database file, then start the server and verify `/readyz` and your data. Never replace the database while the server is running.

### Update the server

From the project directory on the phone:

```bash
./scripts/stop.sh
git pull --ff-only
CARGO_BUILD_JOBS=1 cargo build --release
./scripts/start.sh
```

Keep a separate backup before updating, especially when the database contains important data.

## Troubleshooting

| Problem | What to check |
|---|---|
| `A20_API_KEY is required` | Run `./scripts/bootstrap-termux.sh` and check that `.env` contains `A20_API_KEY`. |
| Address already in use | Stop the existing process or change `A20_BIND`. |
| API returns `401` | Check the `x-api-key` header against the value in `.env`. |
| `/readyz` returns `503` | Check storage space, database path, permissions, and server logs. |
| Build is killed | Close other apps and build with `CARGO_BUILD_JOBS=1`. |
| Server stops when the screen turns off | Review Termux battery settings and Samsung sleeping-app settings. |
| Another device cannot connect | Confirm `A20_BIND=0.0.0.0:8080` and check that the Wi-Fi network allows device-to-device traffic. |
| Backup fails | Check free storage and write access to the data directory. |

<details>
<summary>Development and contribution notes</summary>

The recommended development workflow is to edit and test on your computer, then push to GitHub. Clone and compile the repository inside Termux for the target device. A development machine needs Git, a stable Rust toolchain, Cargo, and a GitHub repository.

Before pushing changes, run:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

Commit `Cargo.lock` so dependency versions are pinned. Do not commit `.env`, database files, backups, or logs. GitHub Actions runs the project's CI checks on pushes and pull requests to `main`.

To connect a new local repository to GitHub:

```bash
git init -b main
git add .
git commit -m "Initial A205F Node server"
git remote add origin https://github.com/YOUR_GITHUB_USERNAME/a205f-node.git
git push -u origin main
```

Replace `YOUR_GITHUB_USERNAME` with your GitHub username. If the repository already has a Git history and a `main` branch, do not run `git init` again; add the remote and push the existing branch instead.

</details>

## License

A205F Node is released under the [MIT License](LICENSE).
