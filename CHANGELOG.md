# Changelog

All notable changes to this project are documented here.

## [0.1.0] - 2026-12-17

### Added
- Axum-based asynchronous HTTP API.
- API-key authentication for application and administrative endpoints.
- SQLite persistence with WAL mode and embedded migrations.
- Note CRUD endpoints with input validation and pagination.
- Liveness, readiness, system-information, and Prometheus text-format metrics endpoints.
- SQLite online backup endpoint.
- Request IDs, structured tracing, gzip compression, request-size limits, concurrency limits, and request timeouts.
- Graceful shutdown and Termux:Boot integration scripts.
- GitHub Actions quality checks and Dependabot configuration.
