# Contributing

Thanks for helping improve A205F Node.

## Development requirements

- Stable Rust (see `rust-toolchain.toml`)
- Cargo
- SQLite development tooling where required by the host platform

## Local workflow

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

## Pull requests

1. Open an issue for substantial changes before implementing them.
2. Keep changes focused and document configuration or API changes.
3. Add tests for new behavior and security-sensitive paths.
4. Never commit `.env`, credentials, database files, backups, or user data.
5. Ensure the CI workflow passes.

## Compatibility

The primary deployment target is 64-bit Android through Termux. Changes should avoid unnecessary background workers, large memory caches, and dependencies that require a full Linux distribution.
