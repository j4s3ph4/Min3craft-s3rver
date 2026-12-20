//! Minecraft Java 26.3 status/login wire handling (protocol 777).
//! Packet IDs and handshake fields are pinned to mj41/mc26-data extraction
//! commit d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6, docs/protocol.md,
//! docs/packets.md, and packet_schema.json. Transfer intent is not implemented.
#![forbid(unsafe_code)]

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::thread;
use std::time::Duration;
use sunrise_server::protocol::{login_disconnect, parse_login_start};

const GAME_VERSION: &str = "26.3";
const PROTOCOL_VERSION: i32 = 777;
const MAX_PACKET: usize = 65_536;
const MAX_HOST_BYTES: usize = 255;
const MAX_MOTD_BYTES: usize = 1024;
const MAX_CLIENTS: usize = 64;

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid Minecraft packet")
}

fn read_varint<R: Read>(reader: &mut R) -> io::Result<i32> {
    let mut value = 0u32;
    for index in 0..5 {
        let mut byte = [0u8; 1];
        reader.read_exact(&mut byte)?;
        if index == 4 && byte[0] & 0xf0 != 0 {
            return Err(invalid());
        }
        value |= u32::from(byte[0] & 0x7f) << (7 * index);
        if byte[0] & 0x80 == 0 {
            return Ok(value as i32);
        }
    }
    Err(invalid())
}

fn write_varint(value: i32, output: &mut Vec<u8>) {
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

fn read_packet<R: Read>(reader: &mut R) -> io::Result<Vec<u8>> {
    let length = read_varint(reader)?;
    if length <= 0 || length as usize > MAX_PACKET {
        return Err(invalid());
    }
    let mut packet = vec![0; length as usize];
    reader.read_exact(&mut packet)?;
    Ok(packet)
}

fn packet(packet_id: i32, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    write_varint(packet_id, &mut body);
    body.extend_from_slice(data);
    let mut output = Vec::new();
    write_varint(body.len() as i32, &mut output);
    output.extend_from_slice(&body);
    output
}

fn json_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn truncate_utf8(value: &str, max_bytes: usize) -> &str {
    let mut end = 0;
    for (index, character) in value.char_indices() {
        let next = index + character.len_utf8();
        if next > max_bytes {
            break;
        }
        end = next;
    }
    &value[..end]
}

fn configured_max_players() -> usize {
    std::env::var("SUNRISE_MAX_PLAYERS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| (1..=100_000).contains(value))
        .unwrap_or(20)
}

fn status_response() -> Vec<u8> {
    let motd = std::env::var("SUNRISE_MOTD").unwrap_or_else(|_| "Sunrise Rust Server".to_owned());
    let motd = truncate_utf8(&motd, MAX_MOTD_BYTES);
    let max_players = configured_max_players();
    let json = format!(
        r#"{{"version":{{"name":{},"protocol":{}}},"players":{{"max":{},"online":0,"sample":[]}},"description":{{"text":{}}}}}"#,
        json_string(GAME_VERSION),
        PROTOCOL_VERSION,
        max_players,
        json_string(&motd),
    );
    let mut data = Vec::new();
    write_varint(json.len() as i32, &mut data);
    data.extend_from_slice(json.as_bytes());
    packet(0, &data)
}

fn handle(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;

    let handshake = read_packet(&mut stream)?;
    let mut input = &handshake[..];
    if read_varint(&mut input)? != 0 {
        return Err(invalid());
    }

    let client_protocol = read_varint(&mut input)?;
    if client_protocol != PROTOCOL_VERSION {
        return Err(invalid());
    }
    let host_length = read_varint(&mut input)?;
    if !(0..=MAX_HOST_BYTES as i32).contains(&host_length) {
        return Err(invalid());
    }
    let mut host = vec![0; host_length as usize];
    input.read_exact(&mut host)?;
    std::str::from_utf8(&host).map_err(|_| invalid())?;

    let mut port = [0u8; 2];
    input.read_exact(&mut port)?;
    let next_state = read_varint(&mut input)?;
    if !input.is_empty() || !(next_state == 1 || next_state == 2) {
        return Err(invalid());
    }

    println!(
        "[CLIENT] host={} protocol={} state={}",
        String::from_utf8_lossy(&host),
        client_protocol,
        next_state
    );

    match next_state {
        1 => {
            let request = read_packet(&mut stream)?;
            let mut input = &request[..];
            if read_varint(&mut input)? != 0 || !input.is_empty() {
                return Err(invalid());
            }
            stream.write_all(&status_response())?;

            let ping = read_packet(&mut stream)?;
            let mut input = &ping[..];
            if read_varint(&mut input)? != 1 || input.len() != 8 {
                return Err(invalid());
            }
            let mut payload = [0u8; 8];
            input.read_exact(&mut payload)?;
            stream.write_all(&packet(1, &payload))
        }
        2 => {
            let login_packet = read_packet(&mut stream)?;
            let login = parse_login_start(&login_packet)?;
            println!(
                "[LOGIN] username={} profile={:02x?}",
                login.username, login.profile_id
            );
            stream.write_all(&login_disconnect(
                "This server build does not yet provide online authentication or gameplay.",
            )?)
        }
        _ => unreachable!(),
    }
}

fn main() -> io::Result<()> {
    let address = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("SUNRISE_BIND").ok())
        .unwrap_or_else(|| "127.0.0.1:25565".to_owned());
    let listener = TcpListener::bind(&address)?;
    let clients = Arc::new(AtomicUsize::new(0));
    println!(
        "Sunrise Rust Server {GAME_VERSION} (protocol {PROTOCOL_VERSION}) listening on {address}"
    );

    for connection in listener.incoming() {
        let stream = match connection {
            Ok(stream) => stream,
            Err(error) => {
                eprintln!("[ERROR] {error}");
                continue;
            }
        };

        if clients.fetch_add(1, Ordering::AcqRel) >= MAX_CLIENTS {
            clients.fetch_sub(1, Ordering::AcqRel);
            drop(stream);
            continue;
        }

        let active_clients = Arc::clone(&clients);
        let spawn_result = thread::Builder::new()
            .name("sunrise-client".to_owned())
            .spawn(move || {
                if let Err(error) = handle(stream) {
                    eprintln!("[CLIENT ERROR] {error}");
                }
                active_clients.fetch_sub(1, Ordering::AcqRel);
            });
        if let Err(error) = spawn_result {
            clients.fetch_sub(1, Ordering::AcqRel);
            eprintln!("[ERROR] could not start client worker: {error}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varints_round_trip() {
        for number in [0, 1, 127, 128, 255, 16_384, i32::MAX, -1, i32::MIN] {
            let mut bytes = Vec::new();
            write_varint(number, &mut bytes);
            assert_eq!(read_varint(&mut &bytes[..]).unwrap(), number);
        }
    }

    #[test]
    fn rejects_invalid_varints() {
        assert!(read_varint(&mut &[0x80, 0x80, 0x80, 0x80, 0x80][..]).is_err());
        assert!(read_varint(&mut &[0x80][..]).is_err());
        assert!(read_varint(&mut &[0xff, 0xff, 0xff, 0xff, 0x10][..]).is_err());
    }

    #[test]
    fn packet_round_trip() {
        let bytes = packet(1, b"hello");
        let body = read_packet(&mut &bytes[..]).unwrap();
        let mut input = &body[..];
        assert_eq!(read_varint(&mut input).unwrap(), 1);
        assert_eq!(input, b"hello");
    }

    #[test]
    fn rejects_oversized_packets() {
        let mut bytes = Vec::new();
        write_varint((MAX_PACKET + 1) as i32, &mut bytes);
        assert!(read_packet(&mut &bytes[..]).is_err());
    }

    #[test]
    fn motd_truncation_preserves_utf8_boundaries() {
        assert_eq!(truncate_utf8("abc☀def", 6), "abc☀");
        assert_eq!(truncate_utf8("abc☀def", 5), "abc");
        assert_eq!(truncate_utf8("abc", 0), "");
    }

    #[test]
    fn status_advertises_java_26_3_protocol() {
        let response = status_response();
        let body = read_packet(&mut &response[..]).unwrap();
        let mut input = &body[..];
        assert_eq!(read_varint(&mut input).unwrap(), 0);
        let length = read_varint(&mut input).unwrap() as usize;
        let json = std::str::from_utf8(&input[..length]).unwrap();
        assert!(json.contains(r#""name":"26.3","protocol":777"#));
    }

    #[test]
    fn json_escapes_control_characters() {
        assert_eq!(json_string("a\n\"b"), "\"a\\n\\\"b\"");
    }
}
