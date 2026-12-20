#![forbid(unsafe_code)]
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use std::thread;
use std::time::Duration;

const MAX_PACKET: usize = 65_536;
const MAX_CLIENTS: usize = 64;
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid Minecraft packet")
}
fn read_varint<R: Read>(r: &mut R) -> io::Result<i32> {
    let mut value = 0u32;
    for i in 0..5 {
        let mut b = [0u8; 1];
        r.read_exact(&mut b)?;
        if i == 4 && b[0] & 0xf0 != 0 { return Err(invalid()); }
        value |= ((b[0] & 0x7f) as u32) << (7 * i);
        if b[0] & 0x80 == 0 { return Ok(value as i32); }
    }
    Err(invalid())
}
fn write_varint(value: i32, out: &mut Vec<u8>) {
    let mut v = value as u32;
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 { b |= 0x80; }
        out.push(b);
        if v == 0 { break; }
    }
}
fn read_packet<R: Read>(s: &mut R) -> io::Result<Vec<u8>> {
    let len = read_varint(s)?;
    if len <= 0 || len as usize > MAX_PACKET { return Err(invalid()); }
    let mut buf = vec![0; len as usize];
    s.read_exact(&mut buf)?;
    Ok(buf)
}
fn packet(id: i32, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    write_varint(id, &mut body);
    body.extend_from_slice(data);
    let mut out = Vec::new();
    write_varint(body.len() as i32, &mut out);
    out.extend_from_slice(&body);
    out
}
fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c <= '\u{1f}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn handle(mut s: TcpStream) -> io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(10)))?;
    s.set_write_timeout(Some(Duration::from_secs(10)))?;
    let handshake = read_packet(&mut s)?;
    let mut r = &handshake[..];
    if read_varint(&mut r)? != 0 { return Err(invalid()); }
    let protocol = read_varint(&mut r)?;
    let len = read_varint(&mut r)?;
    if !(0..=1024).contains(&len) { return Err(invalid()); }
    let mut host = vec![0; len as usize];
    r.read_exact(&mut host)?;
    let mut port = [0; 2];
    r.read_exact(&mut port)?;
    let state = read_varint(&mut r)?;
    println!("[CLIENT] protocol={protocol} state={state}");
    if state != 1 {
        println!("[LOGIN] Gameplay is not implemented yet");
        return Ok(());
    }
    let request = read_packet(&mut s)?;
    let mut r = &request[..];
    if read_varint(&mut r)? != 0 { return Err(invalid()); }
    let motd = std::env::var("SUNRISE_MOTD").unwrap_or_else(|_| "Sunrise Rust Server".into());
    let json = format!(r#"{{"version":{{"name":"Sunrise Rust 26.3-dev","protocol":777}},"players":{{"max":6,"online":0,"sample":[]}},"description":{{"text":{}}}}}"#, json_string(&motd));
    let mut data = Vec::new();
    write_varint(json.len() as i32, &mut data);
    data.extend_from_slice(json.as_bytes());
    s.write_all(&packet(0, &data))?;
    let ping = read_packet(&mut s)?;
    let mut r = &ping[..];
    if read_varint(&mut r)? != 1 { return Err(invalid()); }
    let mut payload = [0; 8];
    r.read_exact(&mut payload)?;
    s.write_all(&packet(1, &payload))
}
fn main() -> io::Result<()> {
    let address = std::env::args().nth(1)
        .or_else(|| std::env::var("SUNRISE_BIND").ok())
        .unwrap_or_else(|| "127.0.0.1:25565".into());
    let listener = TcpListener::bind(&address)?;
    let clients = Arc::new(AtomicUsize::new(0));
    println!("Sunrise Rust Server 26.3-dev — listening on {address}");
    for connection in listener.incoming() {
        let stream = match connection {
            Ok(s) => s,
            Err(e) => { eprintln!("[ERROR] {e}"); continue; }
        };
        if clients.fetch_add(1, Ordering::AcqRel) >= MAX_CLIENTS {
            clients.fetch_sub(1, Ordering::AcqRel);
            continue;
        }
        let active = Arc::clone(&clients);
        thread::spawn(move || {
            if let Err(e) = handle(stream) { eprintln!("[CLIENT ERROR] {e}"); }
            active.fetch_sub(1, Ordering::AcqRel);
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varints_round_trip() {
        for n in [0, 1, 127, 128, 255, 16384, i32::MAX, -1, i32::MIN] {
            let mut bytes = Vec::new();
            write_varint(n, &mut bytes);
            assert_eq!(read_varint(&mut &bytes[..]).unwrap(), n);
        }
    }

    #[test]
    fn rejects_invalid_varints() {
        assert!(read_varint(&mut &[0x80, 0x80, 0x80, 0x80, 0x80][..]).is_err());
        assert!(read_varint(&mut &[0x80][..]).is_err());
    }

    #[test]
    fn packet_round_trip() {
        let bytes = packet(1, b"hello");
        let body = read_packet(&mut &bytes[..]).unwrap();
        let mut r = &body[..];
        assert_eq!(read_varint(&mut r).unwrap(), 1);
        assert_eq!(r, b"hello");
    }

    #[test]
    fn rejects_oversized_packets() {
        let mut bytes = Vec::new();
        write_varint((MAX_PACKET + 1) as i32, &mut bytes);
        assert!(read_packet(&mut &bytes[..]).is_err());
    }
}
