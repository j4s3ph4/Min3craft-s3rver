//! Version-pinned Java 26.3 (protocol 777) handshake/login wire helpers.
//! Packet IDs and field layouts are version-specific; do not reuse for other releases.
//! Source: mj41/mc26-data extraction commit d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6,
//! docs/protocol.md, docs/packets.md, and packet_schema.json.
use std::io::{self, Read};

pub const JAVA_VERSION: &str = "26.3";
pub const PROTOCOL_VERSION: i32 = 777;
pub const MAX_PACKET_BYTES: usize = 65_536;
pub const MAX_USERNAME_BYTES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Handshake,
    Status,
    Login,
    Configuration,
    Play,
    Closed,
}

impl ConnectionState {
    pub fn from_handshake_intent(intent: i32) -> io::Result<Self> {
        match intent {
            1 => Ok(Self::Status),
            2 => Ok(Self::Login),
            _ => Err(invalid("unsupported handshake intent")),
        }
    }

    pub fn acknowledge_login(&mut self) -> io::Result<()> {
        if *self != Self::Login {
            return Err(invalid("login acknowledgement in wrong state"));
        }
        *self = Self::Configuration;
        Ok(())
    }

    pub fn finish_configuration(&mut self) -> io::Result<()> {
        if *self != Self::Configuration {
            return Err(invalid("configuration acknowledgement in wrong state"));
        }
        *self = Self::Play;
        Ok(())
    }

    pub fn close(&mut self) {
        *self = Self::Closed;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginStart {
    pub username: String,
    pub profile_id: [u8; 16],
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub fn read_varint<R: Read>(reader: &mut R) -> io::Result<i32> {
    let mut value = 0u32;
    for index in 0..5 {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        if index == 4 && byte[0] & 0xf0 != 0 {
            return Err(invalid("VarInt overflow"));
        }
        value |= u32::from(byte[0] & 0x7f) << (7 * index);
        if byte[0] & 0x80 == 0 {
            return Ok(value as i32);
        }
    }
    Err(invalid("VarInt too long"))
}

pub fn write_varint(value: i32, output: &mut Vec<u8>) {
    let mut value = value as u32;
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        output.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Java protocol VarLong codec: signed values use ten-byte two's-complement VarLongs.
pub fn read_varlong<R: Read>(reader: &mut R) -> io::Result<i64> {
    let mut value = 0u64;
    for index in 0..10 {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        if index == 9 && byte[0] & 0xfe != 0 {
            return Err(invalid("VarLong overflow"));
        }
        value |= u64::from(byte[0] & 0x7f) << (7 * index);
        if byte[0] & 0x80 == 0 {
            return Ok(value as i64);
        }
    }
    Err(invalid("VarLong too long"))
}

pub fn write_varlong(value: i64, output: &mut Vec<u8>) {
    let mut value = value as u64;
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        output.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Java protocol String: VarInt byte length followed by valid UTF-8.
/// The caller supplies a context-specific byte limit to prevent allocation abuse.
pub fn read_string<R: Read>(reader: &mut R, max_bytes: usize) -> io::Result<String> {
    let length = read_varint(reader)?;
    if length < 0 || length as usize > max_bytes {
        return Err(invalid("string length exceeds configured limit"));
    }
    let mut bytes = vec![0; length as usize];
    reader.read_exact(&mut bytes)?;
    String::from_utf8(bytes).map_err(|_| invalid("string is not UTF-8"))
}

pub fn write_string(value: &str, output: &mut Vec<u8>, max_bytes: usize) -> io::Result<()> {
    if value.len() > max_bytes || value.len() > i32::MAX as usize {
        return Err(invalid("string length exceeds configured limit"));
    }
    write_varint(value.len() as i32, output);
    output.extend_from_slice(value.as_bytes());
    Ok(())
}

/// UUID wire representation is the 16-byte network-order value.
pub fn read_uuid<R: Read>(reader: &mut R) -> io::Result<[u8; 16]> {
    let mut uuid = [0u8; 16];
    reader.read_exact(&mut uuid)?;
    Ok(uuid)
}

pub fn write_uuid(uuid: &[u8; 16], output: &mut Vec<u8>) {
    output.extend_from_slice(uuid);
}

/// Read one bounded, length-prefixed packet body. read_exact handles fragmented TCP delivery.
pub fn read_frame<R: Read>(reader: &mut R, max_bytes: usize) -> io::Result<Vec<u8>> {
    let length = read_varint(reader)?;
    if length <= 0 || length as usize > max_bytes {
        return Err(invalid("frame length exceeds configured limit"));
    }
    let mut body = vec![0u8; length as usize];
    reader.read_exact(&mut body)?;
    Ok(body)
}

pub fn frame_packet(packet_id: i32, payload: &[u8]) -> io::Result<Vec<u8>> {
    let mut body = Vec::with_capacity(payload.len() + 5);
    write_varint(packet_id, &mut body);
    body.extend_from_slice(payload);
    if body.is_empty() || body.len() > MAX_PACKET_BYTES {
        return Err(invalid("packet exceeds configured size limit"));
    }
    let mut framed = Vec::with_capacity(body.len() + 5);
    write_varint(body.len() as i32, &mut framed);
    framed.extend_from_slice(&body);
    Ok(framed)
}

pub fn parse_login_start(packet: &[u8]) -> io::Result<LoginStart> {
    let mut input = packet;
    if read_varint(&mut input)? != 0 {
        return Err(invalid("expected Login Start packet"));
    }
    let name_len = read_varint(&mut input)?;
    if !(1..=MAX_USERNAME_BYTES as i32).contains(&name_len) {
        return Err(invalid("invalid username length"));
    }
    let name_len = name_len as usize;
    if input.len() < name_len + 16 {
        return Err(invalid("truncated Login Start"));
    }
    let username = std::str::from_utf8(&input[..name_len])
        .map_err(|_| invalid("username is not UTF-8"))?
        .to_owned();
    if !username
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(invalid("username contains invalid characters"));
    }
    let mut profile_id = [0u8; 16];
    profile_id.copy_from_slice(&input[name_len..name_len + 16]);
    if input.len() != name_len + 16 {
        return Err(invalid("unexpected trailing Login Start data"));
    }
    Ok(LoginStart {
        username,
        profile_id,
    })
}

fn json_escape(input: &str) -> String {
    let mut output = String::with_capacity(input.len() + 2);
    for ch in input.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            c if c <= '\u{1f}' => output.push_str(&format!("\\u{:04x}", c as u32)),
            c => output.push(c),
        }
    }
    output
}

/// Java 26.3 Login Disconnect: clientbound packet ID 0, JSON text component.
pub fn login_disconnect(reason: &str) -> io::Result<Vec<u8>> {
    let json = format!(r#"{{"text":"{}"}}"#, json_escape(reason));
    let mut payload = Vec::with_capacity(json.len() + 5);
    write_varint(json.len() as i32, &mut payload);
    payload.extend_from_slice(json.as_bytes());
    frame_packet(0, &payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_intents_are_version_state_checked() {
        assert_eq!(
            ConnectionState::from_handshake_intent(1).unwrap(),
            ConnectionState::Status
        );
        assert_eq!(
            ConnectionState::from_handshake_intent(2).unwrap(),
            ConnectionState::Login
        );
        assert!(ConnectionState::from_handshake_intent(3).is_err());
        assert!(ConnectionState::from_handshake_intent(4).is_err());
    }

    #[test]
    fn state_machine_rejects_out_of_order_transitions() {
        let mut state = ConnectionState::Login;
        assert!(state.finish_configuration().is_err());
        state.acknowledge_login().unwrap();
        assert_eq!(state, ConnectionState::Configuration);
        state.finish_configuration().unwrap();
        assert_eq!(state, ConnectionState::Play);
        state.close();
        assert_eq!(state, ConnectionState::Closed);
    }

    #[test]
    fn parses_login_start_username_and_uuid() {
        let mut packet = vec![0, 4, b'T', b'e', b's', b't'];
        packet.extend_from_slice(&[7; 16]);
        let login = parse_login_start(&packet).unwrap();
        assert_eq!(login.username, "Test");
        assert_eq!(login.profile_id, [7; 16]);
    }

    #[test]
    fn rejects_invalid_login_start() {
        let mut packet = vec![0, 4, b'b', b'a', b'd', b'!'];
        packet.extend_from_slice(&[0; 16]);
        assert!(parse_login_start(&packet).is_err());
        assert!(parse_login_start(&[0, 1, b'A']).is_err());
    }

    #[test]
    fn varlong_round_trips_boundaries() {
        for value in [0, 1, 127, 128, i32::MAX as i64, i64::MAX, -1, i64::MIN] {
            let mut encoded = Vec::new();
            write_varlong(value, &mut encoded);
            assert_eq!(read_varlong(&mut &encoded[..]).unwrap(), value);
        }
    }

    #[test]
    fn string_codec_enforces_limits_and_utf8() {
        let mut encoded = Vec::new();
        write_string("Sunrise ☀", &mut encoded, 64).unwrap();
        assert_eq!(read_string(&mut &encoded[..], 64).unwrap(), "Sunrise ☀");
        assert!(read_string(&mut &encoded[..], 2).is_err());
        assert!(read_string(&mut &[1, 0xff][..], 8).is_err());
    }

    #[test]
    fn uuid_codec_round_trips_exactly() {
        let uuid = [0x5a; 16];
        let mut encoded = Vec::new();
        write_uuid(&uuid, &mut encoded);
        assert_eq!(read_uuid(&mut &encoded[..]).unwrap(), uuid);
    }

    #[test]
    fn frame_reader_handles_fragmented_input_and_rejects_large_frames() {
        let frame = [3, 1, 2, 3];
        let mut fragmented = std::io::Cursor::new(frame);
        assert_eq!(read_frame(&mut fragmented, 8).unwrap(), [1, 2, 3]);
        assert!(read_frame(&mut &[9, 0, 0, 0, 0, 0, 0, 0, 0, 0][..], 8).is_err());
    }

    #[test]
    fn frame_reader_handles_one_byte_at_a_time_tcp_delivery() {
        struct OneByteReader<'a> {
            remaining: &'a [u8],
        }

        impl Read for OneByteReader<'_> {
            fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
                if output.is_empty() || self.remaining.is_empty() {
                    return Ok(0);
                }
                output[0] = self.remaining[0];
                self.remaining = &self.remaining[1..];
                Ok(1)
            }
        }

        let mut reader = OneByteReader {
            remaining: &[3, 0xaa, 0xbb, 0xcc],
        };
        assert_eq!(read_frame(&mut reader, 8).unwrap(), [0xaa, 0xbb, 0xcc]);
    }

    #[test]
    fn login_disconnect_is_a_framed_clientbound_packet() {
        let bytes = login_disconnect("Login unavailable").unwrap();
        let mut input = &bytes[..];
        let size = read_varint(&mut input).unwrap() as usize;
        assert_eq!(size, input.len());
        assert_eq!(read_varint(&mut input).unwrap(), 0);
        let json_len = read_varint(&mut input).unwrap() as usize;
        let json = std::str::from_utf8(&input[..json_len]).unwrap();
        assert_eq!(json, r#"{"text":"Login unavailable"}"#);
    }

    #[test]
    fn disconnect_reason_is_json_escaped() {
        let bytes = login_disconnect("bad \"input\"").unwrap();
        assert!(bytes.windows(2).any(|part| part == b"\\\""));
    }
}
