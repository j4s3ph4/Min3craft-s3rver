# Sunrise Rust Server

Portable Minecraft Java Edition status and ping responder written in Rust.

## Status

Version 0.1 is a protocol foundation, **not a playable server**. Login, worlds, authentication and gameplay are not implemented. The advertised protocol is 777.

## Build

Install a current stable Rust toolchain (edition 2024), then:

```sh
cargo build --release
cargo run --release -- 127.0.0.1:25565
```

On Termux install Rust with `pkg install rust clang`. On Void Linux install Rust and Cargo with your package manager. Windows and macOS require a working Rust toolchain.

The optional first argument is the bind address. Without it the server listens on all IPv4 interfaces on port 25565. Use loopback for local testing. For LAN access, connect to the host's LAN IP.

## Checks

```sh
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets -- -D warnings
```

## License

GPL-3.0-only. Minecraft is a trademark of its respective owner. This is an independent project.
