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
fn read_packet(s: &mut TcpStream) -> io::Result<Vec<u8>> {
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
    if state != 1 { return Ok(()); }
    let request = read_packet(&mut s)?;
    let mut r = &request[..];
    if read_varint(&mut r)? != 0 { return Err(invalid()); }
    let json = r#"{"version":{"name":"Sunrise Rust 0.1","protocol":777},"players":{"max":6,"online":0,"sample":[]},"description":{"text":"Sunrise Rust Server"}}"#;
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
    let address = std::env::args().nth(1).unwrap_or_else(|| "0.0.0.0:25565".into());
    let listener = TcpListener::bind(&address)?;
    let clients = Arc::new(AtomicUsize::new(0));
    println!("Sunrise Rust Server v0.1 — listening on {address}");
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
