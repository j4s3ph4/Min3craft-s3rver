# Stage 1 — Repository audit

**Status:** IN DEVELOPMENT  
**Audit date:** 2026-12-20  
**Repository:** https://github.com/j4s3ph4/Min3craft-s3rver  
**Audited branch:** `dev` (created from the existing feature branch)  
**Audit starting commit:** `55395b247ca1a5104b4c4fb4d01839875acdb8c2`

## 1. Repository and history

The repository default branch is `main`, at `2e468cd3bafc7d6f5156c91b4d93ade0d387bd09`. The existing feature branch `feat/java-26.3-play-protocol` is at `55395b247ca1a5104b4c4fb4d01839875acdb8c2` and contains the first login-protocol slice and a tag-triggered release workflow.

The `dev` branch was created from that feature-branch head so existing work is retained. The existing draft PR remains open: [#1](https://github.com/j4s3ph4/Min3craft-s3rver/pull/1). No branch was force-pushed, no existing code was deleted, and no release was published.

Recent history shows the project evolved from a status-only TCP server, added a small experimental world/edit model and local binary persistence, then added bounded protocol helpers, a Login Start parser, a login disconnect, and release automation. The protocol branch is still a foundation, not a playable-server implementation.

## 2. Baseline build and test evidence

GitHub Actions run [50681807863](https://github.com/j4s3ph4/Min3craft-s3rver/actions/runs/50681807863), run number 34, completed successfully for commit `55395b247ca1a5104b4c4fb4d01839875acdb8c2`.

| Runner | fmt | check | clippy | tests | release build |
|---|---:|---:|---:|---:|---:|
| ubuntu-latest | PASS | PASS | PASS | PASS | PASS |
| macos-latest | PASS | PASS | PASS | PASS | PASS |
| windows-latest | PASS | PASS | PASS | PASS | PASS |

The recorded workflow steps ran:
- `cargo fmt --all -- --check`
- `cargo check --all-targets`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --all-targets`
- `cargo build --release`

This is remote CI evidence for the audited feature-branch commit. No claim is made that these commands were run locally during this audit. CI does not yet cover Linux ARM64 or macOS x86_64, and it does not run `cargo audit` or a dependency/license policy check.

## 3. Current implementation inventory

| Area | Current state | Audit result |
|---|---|---|
| TCP listener | Implemented in `src/main.rs` | Thread-per-connection, 64-connection cap, 10-second read/write timeouts |
| Handshake | Partial | Parses packet ID, protocol integer, hostname, port and intent; protocol version is logged but not rejected when incompatible |
| Status response | Implemented | JSON server-list response; version and protocol constants are hardcoded |
| Status ping/pong | Implemented | Echoes the 64-bit ping payload |
| Frame / VarInt | Partial | Basic bounded VarInt and frame helpers exist; implementation cap is 64 KiB |
| Login Start | Partial | Feature branch parses username and UUID |
| Login disconnect | Partial | Feature branch can send a framed disconnect |
| Online authentication | Missing | No RSA key exchange, AES-CFB8 stream cipher, server hash, or session-service verification |
| Offline login | Missing | No separate, explicit development-only offline path |
| Login Success / Login Ack | Missing | No successful login transition |
| Configuration / registries | Missing | No registry, tags, known-packs, feature-flag, or finish-configuration exchange |
| Play / chunks / movement | Missing | No playable session or chunk packet delivery |
| World model | Prototype only | `src/world.rs` is a tiny flat block/edit model; not connected to network gameplay |
| Persistence | Prototype only | `src/storage.rs` stores a custom binary format, not Anvil `.mca`, `level.dat`, or playerdata |
| Admin / TOML config | Missing | Current configuration is environment-variable based |
| Tests | Basic | Unit and storage tests exist; no raw TCP integration suite or vanilla-client acceptance evidence |
| Release pipeline | Partial | Draft-release workflow exists for Linux x86_64, Windows x86_64, and macOS ARM64 only; no published artifacts |

## 4. Files and architecture observations

Current source files include:
- `src/main.rs`: TCP server, handshake/status handling, and feature-branch login-disconnect path.
- `src/lib.rs`: exports `protocol` on the feature branch, plus `storage` and `world`.
- `src/protocol.rs`: bounded VarInt, packet framing, connection-state helpers, Login Start parsing, and login-disconnect encoding.
- `src/world.rs`: small deterministic flat-world model with a custom edit map.
- `src/storage.rs`: local custom-format persistence using a temporary file.
- `src/bin/world.rs`: command-line tool for the experimental local world model.
- `tests/storage.rs`: storage tests.
- `.github/workflows/ci.yml`: Linux, Windows, and macOS CI.
- `.github/workflows/release.yml` on the feature branch: tag-triggered draft release packaging.

Both the library and server binary forbid unsafe Rust. The repository declares `GPL-3.0-only` in Cargo metadata, but the audited tree does not currently contain a root `LICENSE` file. Add the complete GPL-3.0 license text before a public release. The current package has no third-party Cargo dependencies.

The requested architecture (`protocol/`, `network/`, `auth/`, `config_state/`, `world/`, `generation/`, `storage/`, `entities/`, `gameplay/`, `commands/`, `security/`, `metrics/`) is not present yet. Existing modules should be retained and moved/refactored incrementally with tests, rather than discarded.

## 5. Protocol source verification

The version identifiers are now independently cross-checked against a version-pinned extraction of Mojang's unobfuscated 26.3 server jar:

- Extracted data repository: https://github.com/mj41/mc26-data/tree/mc-26.3
- Exact extraction commit: `d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6`
- Extracted metadata: https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/_meta.json
- Generated version report: https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/version.json
- Generated protocol description: https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/docs/protocol.md
- Generated packet tables: https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/docs/packets.md
- Generated packet schema: https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/packet_schema.json
- Generated packet IDs: https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/packets.json
- Independent protocol reference: https://minecraft.wiki/w/Java_Edition_protocol/Packets
- Protocol-version reference: https://minecraft.wiki/w/Protocol_version

The extracted metadata identifies Minecraft 26.3, protocol version 777, world/data version 5023, Java runtime version 25, and the Mojang server-jar SHA-1 `33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c`. The extraction commit records that it was generated from Mojang's server jar by the mc26 extractor. The Minecraft Wiki protocol page also identifies 26.3 / protocol 777.

The generated protocol description confirms:
- The handshake intent values are 1 (status), 2 (login), and 3 (transfer).
- Login serverbound packet IDs include Hello 0, Key 1, Custom Query Answer 2, Login Acknowledged 3, and Cookie Response 4.
- Login clientbound packet IDs include Login Disconnect 0, Hello 1, Login Finished 2, Login Compression 3, Custom Query 4, and Cookie Request 5.
- The login acknowledgement moves the connection to Configuration; the configuration finish acknowledgement moves it to Play.
- The uncompressed frame length uses a 21-bit VarInt length (1..2,097,151); the documented maximum inflated packet body is 8 MiB.
- Compression uses a data-length VarInt and a zlib stream. Encryption is AES-128/CFB8/NoPadding with the shared secret as key and IV, maintained as a continuous stream.

**Verification boundary:** protocol version and data version are verified. The extraction contains the packet IDs and typed wire schemas needed for implementation. No vanilla packet capture has been made for this repository, and the existing Rust parser has not yet been proven byte-for-byte against a 26.3 client/server capture. Packet details must be read from the pinned schema and tested before implementation; do not infer IDs from older protocol versions.

The data repository's README describes its JSON as extracted from Mojang's unobfuscated server jars, including registries, packet IDs, packet wire schemas, NBT schemas, and vanilla data-generator output. Do not copy large generated data or Mojang assets into this repository without first deciding the required subset, licensing implications, provenance, and reproducible generation process.

## 6. Broken, incomplete, and risky areas

1. **No playable login:** the server intentionally disconnects login attempts. This is expected current scope, not a regression.
2. **Protocol-version enforcement absent:** handshake currently logs the client's protocol number but does not enforce compatibility.
3. **Frame limit is conservative and not protocol-derived:** the current 64 KiB cap is below the documented 21-bit framing maximum. Keep a configurable defensive cap, but make it deliberate and test both framing limits and inflated-size limits.
4. **Timeout and connection management are minimal:** thread-per-client and a fixed connection cap are acceptable for the prototype but need lifecycle, panic containment, graceful shutdown, and resource-budget design.
5. **World persistence is not Minecraft-compatible:** custom binary data must never be described as Anvil or used to overwrite Minecraft worlds.
6. **Storage recovery behavior needs review:** a missing custom world file creates an empty prototype world; malformed existing files return an error. Preserve the no-silent-reset property when migrating to production world storage.
7. **No authentication/security subsystem:** online mode must remain unavailable until the full cryptographic and session-verification flow is implemented and tested.
8. **No registry source pipeline in this repository:** generated registry reports and packet schemas need a pinned source/version, checksum verification, and deterministic regeneration tooling.
9. **Documentation and legal packaging incomplete:** no architecture/protocol/admin/deployment/testing docs, contributing guide, security policy, changelog, or root GPL license file were found on the audited tree.
10. **Release coverage incomplete:** no Linux ARM64 or macOS x86_64 build target; no published release exists. Existing workflow only creates a draft release after a tag push.
11. **No real client acceptance evidence:** no online/offline vanilla client join, configuration completion, terrain rendering, multiplayer, or persistence acceptance run is recorded.

## 7. Stage 1 exit checklist

- [x] Inspect repository metadata, branches, tree, recent commits, and open PR.
- [x] Identify the existing implementation and preserve it.
- [x] Record remote CI baseline evidence.
- [x] Verify Java 26.3 protocol and data version from pinned generated data.
- [x] Record packet schema/protocol source locations and extraction provenance.
- [x] Document implementation gaps and risks.
- [ ] Run the full gate locally on a clean checkout (not available during this remote repository audit).
- [ ] Add a raw TCP integration test (Stage 2).
- [ ] Capture and compare a real vanilla 26.3 exchange (manual acceptance prerequisite).

## 8. Next implementation stage

Proceed to Stage 2 on `dev`: build protocol primitives and bounded framing from the pinned 26.3 schema; add compression handling with strict decompressed-size limits; split transport and protocol state from the listener; enforce complete packet consumption; validate handshake intent/version; and add raw TCP integration tests for status and malformed frames. Keep the current status behavior passing throughout.

## References

- [Minecraft Wiki — Java Edition protocol packets](https://minecraft.wiki/w/Java_Edition_protocol/Packets) (protocol dissection for 26.3; CC BY-SA 3.0 content).
- [Minecraft Wiki — protocol version](https://minecraft.wiki/w/Protocol_version).
- [mc26-data — 26.3 generated data](https://github.com/mj41/mc26-data/tree/mc-26.3), pinned extraction commit `d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6`.
- [mc26-data — extraction metadata](https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/_meta.json).
- [mc26-data — generated protocol](https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/docs/protocol.md).
- [mc26-data — generated packet tables](https://raw.githubusercontent.com/mj41/mc26-data/mc-26.3/docs/packets.md).


## 9. Follow-up verification — 2026-12-20

The initial inventory above describes the state at the audit starting commit and is retained as historical evidence. Subsequent commits on `dev` added bounded VarLong/String/UUID helpers, a bounded frame reader, protocol-version rejection, and raw-TCP status/ping/malformed-frame/incompatible-version regression tests. The current source rejects any protocol version other than 777 and accepts only status (1) and login (2) handshake next-states; transfer (3) is not implemented and is rejected. The current protocol implementation status is documented in [docs/PROTOCOL.md](PROTOCOL.md).

GitHub Actions run [50683584929](https://github.com/j4s3ph4/Min3craft-s3rver/actions/runs/50683584929) completed successfully for commit `343e4e8e7e19d4c6e491bf3a73769dea2ac5f863` on the configured Ubuntu, Windows, and macOS runners. This is remote CI evidence only; it is not a vanilla-client acceptance test, a cargo-audit result, or proof of gameplay compatibility. Linux ARM64 and macOS x86_64 remain outside the configured matrix.

The root GPL-3.0-only license text and project security/contribution documents are being added after this audit. The implementation remains non-playable: successful login, online authentication, Configuration, Play, chunks, gameplay, and Anvil persistence are not present.
