# Protocol implementation status

**Target:** Minecraft Java 26.3, protocol 777  
**Pinned schema source:** `mj41/mc26-data`, branch `mc-26.3`, extraction commit `d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6`.  
**Status:** IN DEVELOPMENT — status transport only; not a playable login implementation.

## Implemented and tested

- TCP handshake parsing for the status intent.
- Status request and JSON status response advertising Java 26.3 / protocol 777.
- Ping request and Pong response echoing the exact 64-bit payload.
- Bounded handshake/frame reads and socket read/write timeouts.
- Handshake protocol-version enforcement for protocol 777.
- Bounded VarLong, String and UUID codecs in the protocol library.
- A reusable bounded frame reader using read_exact for fragmented TCP delivery.
- Login Start parsing and a framed Login Disconnect remain available in the existing protocol foundation; successful authentication is not implemented.
- Raw-TCP integration tests launch the actual server binary, perform status + ping, send malformed and incompatible-protocol frames, and verify the server process remains alive.
- A one-byte-at-a-time reader test verifies frame decoding when the input reader returns fragmented data.
- The production handshake rejects unsupported transfer intent (3); the low-level state helper also rejects it.

## Important gaps

- The production handshake rejects protocol versions other than 777 before processing status or login.
- The production frame limit remains a conservative 64 KiB implementation cap. The pinned 26.3 protocol documentation describes a 21-bit frame length and an 8 MiB maximum inflated packet body. These are distinct limits; raising the cap requires explicit allocation and decompression budgets.
- Compression and NBT codecs are not implemented. The current VarLong, UUID and String codecs are low-level bounded primitives; packet-specific validation and NBT support remain outstanding.
- No raw-TCP login/configuration/play integration test exists yet.
- Transfer intent (handshake next-state 3) is deliberately rejected; only status (1) and login (2) are accepted.
- Sunrise client compatibility has not been tested.

## Source of packet facts

Packet layouts and IDs must be taken from the pinned generated reports, not older protocol versions:

- `docs/protocol.md` and `docs/packets.md` in [the pinned generated data tree](https://github.com/mj41/mc26-data/tree/d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6).
- [Minecraft Wiki Java Edition protocol packet reference](https://minecraft.wiki/w/Java_Edition_protocol/Packets), used as an independent cross-check.

The status request/response and ping/pong packet IDs used by the integration test are the status-state IDs in the pinned protocol schema. The test is deliberately a wire-level test against the compiled server executable, not a unit test of helper functions.

## Stage 2 acceptance boundary

The integration tests are evidence for status + ping + malformed-frame handling and incompatible-protocol rejection over real TCP. A unit test verifies frame reads from a reader that returns one byte per read, but this is not a packet-capture or real-client fragmentation test. Timeout behavior, compression, NBT, and packet-specific codec coverage remain outstanding. Stage 2 must remain IN DEVELOPMENT until those are implemented and independently tested.
