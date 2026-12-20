//! Raw TCP regression test for the Java 26.3 status path.
//! Handshake/status packet layouts are pinned to mc26-data mc-26.3
//! extraction commit d48a84ec43b97f41a01244bf0b6ab1d7a6b97bc6
//! (docs/protocol.md and docs/packets.md); protocol 777.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const PROTOCOL: i32 = 777;

fn put_varint(mut value: i32, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value as u8) & 0x7f;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn get_varint(input: &mut &[u8]) -> i32 {
    let mut value = 0u32;
    for index in 0..5 {
        let byte = input[0];
        *input = &input[1..];
        value |= u32::from(byte & 0x7f) << (index * 7);
        if byte & 0x80 == 0 {
            return value as i32;
        }
    }
    panic!("server returned malformed VarInt");
}

fn send_packet(stream: &mut TcpStream, id: i32, payload: &[u8]) {
    let mut body = Vec::new();
    put_varint(id, &mut body);
    body.extend_from_slice(payload);
    let mut frame = Vec::new();
    put_varint(body.len() as i32, &mut frame);
    frame.extend_from_slice(&body);
    stream.write_all(&frame).expect("write packet");
}

fn read_packet(stream: &mut TcpStream) -> Vec<u8> {
    let mut length = 0u32;
    for index in 0..5 {
        let mut byte = [0];
        stream.read_exact(&mut byte).expect("read frame length");
        length |= u32::from(byte[0] & 0x7f) << (index * 7);
        if byte[0] & 0x80 == 0 {
            let mut body = vec![0; length as usize];
            stream.read_exact(&mut body).expect("read frame body");
            return body;
        }
    }
    panic!("server returned oversized VarInt length");
}

fn handshake(protocol: i32) -> Vec<u8> {
    let mut payload = Vec::new();
    put_varint(protocol, &mut payload);
    put_varint(9, &mut payload);
    payload.extend_from_slice(b"localhost");
    payload.extend_from_slice(&25565u16.to_be_bytes());
    put_varint(1, &mut payload);
    payload
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start_server() -> (Server, String) {
    let reservation = TcpListener::bind("127.0.0.1:0").expect("reserve port");
    let address = reservation.local_addr().expect("local address").to_string();
    drop(reservation);
    let child = Command::new(env!("CARGO_BIN_EXE_sunrise-server"))
        .arg(&address)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start server binary");
    let server = Server(child);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(stream) = TcpStream::connect(&address) {
            drop(stream);
            break;
        }
        assert!(Instant::now() < deadline, "server did not start");
        thread::sleep(Duration::from_millis(20));
    }
    (server, address)
}

#[test]
fn rejects_incompatible_protocol_version() {
    let (mut server, address) = start_server();
    let mut client = TcpStream::connect(&address).expect("connect incompatible client");
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    send_packet(&mut client, 0, &handshake(PROTOCOL - 1));
    let mut byte = [0];
    let read = client.read(&mut byte);
    assert!(
        matches!(read, Err(_) | Ok(0)),
        "incompatible protocol was accepted"
    );
    assert!(server.0.try_wait().expect("check server process").is_none());
}

#[test]
fn raw_tcp_status_ping_and_malformed_frame_are_handled_without_server_exit() {
    let (mut server, address) = start_server();
    let mut client = TcpStream::connect(&address).expect("connect status client");
    client
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    send_packet(&mut client, 0, &handshake(PROTOCOL));
    send_packet(&mut client, 0, &[]);
    let status = read_packet(&mut client);
    let mut status = &status[..];
    assert_eq!(get_varint(&mut status), 0);
    let json_len = get_varint(&mut status) as usize;
    assert!(status.len() >= json_len);
    let json = std::str::from_utf8(&status[..json_len]).expect("status JSON");
    assert!(json.contains("\"protocol\":777"));
    assert!(json.contains("\"name\":\"26.3\""));

    let ping_payload = 0x1020_3040_5060_7080i64.to_be_bytes();
    send_packet(&mut client, 1, &ping_payload);
    let pong = read_packet(&mut client);
    let mut pong = &pong[..];
    assert_eq!(get_varint(&mut pong), 1);
    assert_eq!(pong, ping_payload);

    let mut malformed = TcpStream::connect(&address).expect("connect malformed client");
    malformed
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    // A five-byte VarInt with forbidden high bits must be rejected.
    malformed
        .write_all(&[0xff, 0xff, 0xff, 0xff, 0x10])
        .unwrap();
    let mut byte = [0];
    let read = malformed.read(&mut byte);
    assert!(
        matches!(read, Err(_) | Ok(0)),
        "malformed peer was not closed"
    );

    assert!(
        server.0.try_wait().expect("check server process").is_none(),
        "server process exited after malformed input"
    );
}
