# Min3craft-s3rver / Sunrise Rust Server

A portable Minecraft Java Edition 26.3 server foundation written in Rust.

## Compatibility

| Item | Value |
|---|---|
| Target client | Minecraft Java Edition 26.3 |
| Protocol | 777 |
| Data version reference | 5023 |
| Edition | Java |
| Bedrock | Not supported |
| Runtime | Rust binary; no Java runtime required to run this Rust process |

The server currently implements server-list status/ping, protocol-version checking, bounded low-level VarInt/VarLong/String/UUID codecs, bounded frame reading, and an initial login parser/disconnect path. It does **not** yet authenticate accounts, send Login Success, complete configuration, synchronize registries, deliver chunks, or run gameplay. A server-list entry appearing green does not mean a player can join. This is not a playable Minecraft server.

## Build

Install stable Rust (edition 2024) and a C toolchain if your platform requires one.

```sh
git clone https://github.com/j4s3ph4/Min3craft-s3rver.git
cd Min3craft-s3rver
cargo fmt --all -- --check
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Run locally:

```sh
cargo run --release
```

The default bind address is `127.0.0.1:25565` (local machine only). To allow LAN connections, explicitly bind to all interfaces:

```sh
SUNRISE_BIND=0.0.0.0:25565 cargo run --release
```

On Windows PowerShell:

```powershell
$env:SUNRISE_BIND = "0.0.0.0:25565"
cargo run --release
```

Only expose the port on networks you trust. Configure host firewall rules deliberately; do not port-forward this status-only prototype as if it were a production game server.

## Configuration

| Environment variable | Default | Limits / purpose |
|---|---|---|
| `SUNRISE_BIND` | `127.0.0.1:25565` | Socket address; command-line argument takes precedence |
| `SUNRISE_MOTD` | `Sunrise Rust Server` | Status-list description; UTF-8 safely truncated to 1024 bytes and JSON escaped |
| `SUNRISE_MAX_PLAYERS` | `20` | Displayed capacity, accepted range 1–100000 |

The status endpoint has a 64-connection cap, 10-second read/write timeouts, and a 64 KiB packet limit. The advertised online player count remains zero because authenticated sessions are not implemented.

## Termux (Android ARM64)

```sh
pkg update
pkg install git rust clang -y
git clone https://github.com/j4s3ph4/Min3craft-s3rver.git
cd Min3craft-s3rver
cargo test --all-targets
cargo build --release
./target/release/sunrise-server 127.0.0.1:25565
```

## Void Linux

```sh
sudo xbps-install -Syu
sudo xbps-install -y git rust cargo clang
git clone https://github.com/j4s3ph4/Min3craft-s3rver.git
cd Min3craft-s3rver
cargo test --all-targets
cargo build --release
```

Run as an unprivileged user. The server does not need root privileges for port 25565.

## Experimental local world model

The repository also contains a small flat-world data model and binary edit persistence. This format is **not** Minecraft Anvil region storage and is not connected to the network server.

```sh
cargo run --bin world -- init world.bin
cargo run --bin world -- get world.bin 0 3 0
cargo run --bin world -- set world.bin 0 4 0 1
```

Block IDs: 0 air, 1 stone, 2 dirt, 3 grass. Back up files before editing. Do not run concurrent writers against the same world file.

## CI

GitHub Actions checks formatting, compilation, Clippy warnings, tests, and release builds on Linux, Windows, and macOS.

## Roadmap

- [x] Bounded VarInt and packet framing
- [x] Bounded low-level VarLong, String, and UUID codecs
- [x] Protocol-version mismatch rejection
- [x] Raw TCP status/ping and malformed-frame regression coverage
- [x] Java 26.3 status response (protocol 777)
- [x] Status ping/pong
- [x] Hostile-input bounds, bounded status MOTD, worker-spawn failure handling, and connection timeouts
- [x] Configurable bind address, MOTD, and displayed player capacity
- [x] Flat-world prototype and local edit persistence
- [x] Cross-platform CI matrix
- [x] Java 26.3 Login Start parsing and login disconnect response (initial slice only)
- [ ] Complete login success and configuration handoff
- [ ] Online-mode encryption and Mojang session authentication
- [ ] Configuration state and registry synchronization
- [ ] Minecraft-compatible chunk generation and transmission
- [ ] Player movement, entity tracking, and block interactions
- [ ] Anvil-compatible world storage and recovery
- [ ] Multiplayer integration tests using an unmodified vanilla client
- [ ] Versioned, tested release artifacts
- [x] CI green on the configured Linux, Windows, and macOS runners for commit `343e4e8e7e19d4c6e491bf3a73769dea2ac5f863` (run 50683584929)
- [ ] cargo-audit / dependency advisory review

## Security and project status

This is an incomplete protocol foundation, not a production or playable server. The current login handler deliberately refuses connections after parsing Login Start; it does not provide offline-mode access or pretend to authenticate a player. The TCP regression tests and codec helpers do not establish client interoperability. CI must pass on the current branch head before considering this foundation validated. Do not use it to host a public survival world. Before public deployment, implement and test authentication, packet-state validation, rate limiting, world persistence, backups, and client interoperability.

## License

GPL-3.0-only. Minecraft is a trademark of its respective owner. This independent project is not affiliated with Mojang or Microsoft.
