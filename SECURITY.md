# Security Policy

## Supported versions

Security fixes are currently accepted for the actively developed `dev` branch. There is no stable release yet.

## Reporting a vulnerability

Do not publish exploitable details, credentials, private player data, or world files in a public issue. Use GitHub's private vulnerability reporting for this repository when available. If private reporting is unavailable, contact the repository maintainer through a private channel before disclosure. Include the affected commit, impact, reproduction steps, and any relevant sanitized logs.

## Deployment status

This project is not currently a playable or production-ready Minecraft server. Do not expose it to the public internet or use it for valuable worlds. The current network path is a limited status/ping prototype with an initial login parser that disconnects; authentication, gameplay, and Minecraft-compatible persistence are not implemented.

## Security design requirements

- Keep `#![forbid(unsafe_code)]`; do not add unsafe code to bypass a design problem.
- Treat every network byte and environment variable as untrusted.
- Bound packet lengths, decompressed sizes, strings, concurrent connections, queues, and work per connection before allocation or processing.
- Reject malformed, truncated, oversized, unexpected, and trailing packet data without panicking.
- Online mode must fail closed. Never silently downgrade to offline mode or represent an offline UUID as an authenticated Mojang identity.
- Do not log access tokens, shared secrets, private keys, session responses, full player data, or world contents.
- Use maintained cryptographic crates and verify their APIs and security advisories before implementing authentication.
- Persist worlds using atomic writes, backups, and explicit corruption errors; never silently replace damaged data with a fresh world.
- Keep dependencies pinned by Cargo.lock and review advisories before releases.

## Current known limitations

See [README.md](README.md), [docs/AUDIT.md](docs/AUDIT.md), and [docs/PROTOCOL.md](docs/PROTOCOL.md). A green CI run is not a security audit or proof of vanilla-client compatibility.
