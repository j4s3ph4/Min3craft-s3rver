# Changelog

## Unreleased

- Added a repository audit and pinned Minecraft Java 26.3 protocol/data-version provenance.
- Added bounded VarLong, String, UUID, and frame-reading helpers.
- Enforced protocol version 777 and added raw-TCP status, ping/pong, malformed-frame, and incompatible-version tests.
- Added protocol status documentation and completed the GPL-3.0-only license, security policy, contribution guide, and changelog.
- Bounded the configurable MOTD, handled client-worker thread creation failures without leaking the connection count, rejected unsupported transfer intent, and tested one-byte fragmented frame reads.
- The server remains a non-playable protocol foundation; see README.md for missing authentication, Configuration, Play, chunks, gameplay, and Anvil persistence.
