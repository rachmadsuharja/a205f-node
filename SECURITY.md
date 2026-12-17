# Security Policy

## Supported versions

Security fixes are applied to the latest released version on the `main` branch. Older versions are not guaranteed to receive backports.

## Reporting a vulnerability

Do not disclose exploitable vulnerabilities in public issues. Use GitHub's **Private vulnerability reporting** feature for this repository. Include the affected version, impact, reproduction steps, and any suggested mitigation. Do not include real API keys, personal data, or production database files.

## Operational security

- Keep `.env`, SQLite databases, backups, and logs out of version control.
- Use a unique API key with at least 32 random characters.
- Keep the server bound to `127.0.0.1` unless LAN access is required.
- For remote access, use an authenticated encrypted tunnel or VPN. Do not expose the raw HTTP port directly to the public internet.
- Restrict CORS to exact trusted origins. CORS is not an authentication mechanism.
- Store the phone in a physically controlled location and keep Android/Termux packages updated.
