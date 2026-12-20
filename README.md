# Min3craft-s3rver / Sunrise Rust Server

A portable Minecraft Java Edition 26.3 server foundation written in Rust.

## Target compatibility

- Minecraft Java Edition: 26.3 (release)
- Network protocol: 777
- Minecraft data version: 5023
- Bedrock Edition and other Java versions: not supported

The status endpoint advertises 26.3; login and gameplay are not implemented. A successful server-list ping does not mean a player can join.


## Current status

**Experimental, not yet playable.** The TCP listener implements server-list status and ping. Login and gameplay are not implemented. The advertised protocol number is 777; this is not a claim of gameplay compatibility.

The library includes a deterministic flat world model with bounded binary edit persistence and unit tests. It is not connected to the network yet.

## Build and run

Install stable Rust (edition 2024), then:

```sh
cargo build --release
cargo run --release -- 127.0.0.1:25565
```

The optional argument is a socket address. Without it, the server binds to `127.0.0.1:25565`. Use loopback for local testing; use the host LAN address for other devices.

### Termux

```sh
pkg install git rust clang -y
git clone https://github.com/j4s3ph4/Min3craft-s3rver.git
cd Min3craft-s3rver
cargo run --release -- 127.0.0.1:25565
```

### Void Linux

Install Rust and a C toolchain with XBPS, then run the build commands above. Windows, macOS and Linux are also covered by the CI build matrix; actual device compatibility requires testing.

## Local world tools

The experimental world model is stored separately from the network server. It is not a Minecraft Anvil world and is not yet playable in a client.

```sh
cargo run --bin world -- init world.bin
cargo run --bin world -- get world.bin 0 3 0
cargo run --bin world -- set world.bin 0 4 0 1
```

Block IDs: 0 air, 1 stone, 2 dirt, 3 grass. Saves stage a temporary file before replacement. Do not run concurrent writers against the same world file. Back up world files before editing.

## Checks

```sh
cargo fmt
cargo check --all-targets
cargo test --all-targets
cargo build --release
```

## Roadmap

- [x] Status and ping framing
- [x] Bounded packet reads and connection limit
- [x] Flat world model and edit serialization
- [x] Protocol and world unit tests
- [x] Cross-platform CI configuration
- [ ] Version-specific login and authentication
- [x] Local world file storage and editing CLI
- [ ] Network world lifecycle
- [ ] Chunk encoding and delivery
- [ ] Player movement and block interaction
- [ ] Multiplayer state synchronization
- [ ] Durable world saves and backups
- [ ] End-to-end client testing
- [ ] Signed and tested platform releases

## License

GPL-3.0-only. Minecraft is a trademark of its respective owner. This independent project is not affiliated with Mojang or Microsoft.
