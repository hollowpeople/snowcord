//! YMusicSync's connections: secure WebSockets to Yandex Music and to a Yandex speaker at home, and the search for such
//! speakers on the local network. The original had Node's sockets for this. Nothing else can be reached through here.

use std::collections::{HashMap, HashSet};
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use serde_json::{Value, json};

use super::illegalcord::spawn;

type Result<T> = std::result::Result<T, String>;

const HANDSHAKE_LIMIT: Duration = Duration::from_secs(15);
const TURN: Duration = Duration::from_millis(50);
const PING_EVERY: Duration = Duration::from_secs(30);
const SILENCE_LIMIT: Duration = Duration::from_secs(95);
const LARGEST_MESSAGE: usize = 8 << 20;
const MOST_CONNECTIONS: usize = 16;
const MDNS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(224, 0, 0, 251)), 5353);
const SERVICE: &str = "_yandexio._tcp.local";

fn say(err: impl std::fmt::Display) -> String {
    err.to_string()
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(say)?;
    Ok(bytes)
}

// ---- Who may be talked to

fn yandex(host: &str) -> bool {
    let plain = host.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'));
    plain && ["yandex.ru", "yandex.net", "yandex.com"].iter().any(|end| host.strip_suffix(end).is_some_and(|rest| rest.is_empty() || rest.ends_with('.')))
}

fn at_home(host: &str) -> Option<Ipv4Addr> {
    host.parse::<Ipv4Addr>().ok().filter(|ip| ip.is_private() || ip.is_loopback() || ip.is_link_local())
}

/// A speaker signs its own certificate, so there is nobody to ask about it. Only used for addresses at home.
#[derive(Debug)]
struct AnyCertificate(Arc<rustls::crypto::CryptoProvider>);

impl rustls::client::danger::ServerCertVerifier for AnyCertificate {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> std::result::Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, cert, signed, &self.0.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, signed, &self.0.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

fn secured(host: &str, port: u16, station: bool) -> Result<rustls::StreamOwned<rustls::ClientConnection, TcpStream>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().map_err(say)?;
    let mut config = if station {
        config.dangerous().with_custom_certificate_verifier(Arc::new(AnyCertificate(provider))).with_no_client_auth()
    } else {
        let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        config.with_root_certificates(roots).with_no_client_auth()
    };
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    let name = ServerName::try_from(host.to_owned()).map_err(say)?;
    let tls = rustls::ClientConnection::new(Arc::new(config), name).map_err(say)?;
    let mut last = "The host has no address".to_owned();
    for address in (host, port).to_socket_addrs().map_err(say)?.take(4) {
        match TcpStream::connect_timeout(&address, HANDSHAKE_LIMIT / 2) {
            Ok(socket) => {
                socket.set_nodelay(true).map_err(say)?;
                socket.set_read_timeout(Some(TURN)).map_err(say)?;
                socket.set_write_timeout(Some(HANDSHAKE_LIMIT)).map_err(say)?;
                return Ok(rustls::StreamOwned::new(tls, socket));
            }
            Err(err) => last = say(err),
        }
    }
    Err(last)
}

// ---- WebSocket

/// Bytes read into `data`: `None` when nothing came in this turn.
fn take(stream: &mut impl Read, data: &mut Vec<u8>) -> Result<Option<usize>> {
    let mut part = [0; 16 * 1024];
    match stream.read(&mut part) {
        Ok(0) => Err("Socket closed".into()),
        Ok(len) => {
            data.extend_from_slice(&part[..len]);
            Ok(Some(len))
        }
        Err(err) if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted) => Ok(None),
        Err(err) => Err(say(err)),
    }
}

fn header_safe(text: &str) -> bool {
    text.bytes().all(|byte| (0x20..0x7f).contains(&byte))
}

/// Opens the WebSocket on a connected stream and gives what came right after the answer.
fn upgrade(stream: &mut (impl Read + Write), host: &str, path: &str, protocols: &[String]) -> Result<Vec<u8>> {
    if !path.starts_with('/') || ![host, path].into_iter().chain(protocols.iter().map(String::as_str)).all(header_safe) {
        return Err("The request has characters that can't be sent".into());
    }
    let base64 = base64::engine::general_purpose::STANDARD;
    let key = base64.encode(random::<16>()?);
    let mut request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n"
    );
    if !protocols.is_empty() {
        request.push_str(&format!("Sec-WebSocket-Protocol: {}\r\n", protocols.join(", ")));
    }
    request.push_str("Origin: https://music.yandex.ru\r\n\r\n");
    let start = Instant::now();
    stream.write_all(request.as_bytes()).and_then(|()| stream.flush()).map_err(say)?;
    let mut head = Vec::new();
    let end = loop {
        if let Some(end) = head.windows(4).position(|part| part == b"\r\n\r\n") {
            break end;
        }
        if head.len() > 64 * 1024 {
            return Err("Handshake response is too large".into());
        }
        if start.elapsed() > HANDSHAKE_LIMIT {
            return Err("Handshake timed out".into());
        }
        take(stream, &mut head).map_err(|err| if err == "Socket closed" { "Connection closed during handshake".into() } else { err })?;
    };
    let answer = String::from_utf8_lossy(&head[..end]).into_owned();
    let mut lines = answer.split("\r\n");
    let status = lines.next().unwrap_or_default();
    if !status.to_ascii_uppercase().starts_with("HTTP/1.1 101") {
        let known = |line: &&str| ["ynison-", "x-ynison", "grpc-message"].iter().any(|name| line.to_ascii_lowercase().starts_with(name));
        let details = lines.filter(known).collect::<Vec<_>>().join("; ");
        let details = if details.is_empty() { details } else { format!(" ({details})") };
        return Err(format!("Unexpected handshake response: {status}{details}"));
    }
    let accept = lines.filter_map(|line| line.split_once(':')).find(|(name, _)| name.eq_ignore_ascii_case("sec-websocket-accept"));
    let wanted = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let wanted = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY, wanted.as_bytes());
    if accept.is_none_or(|(_, value)| value.trim() != base64.encode(wanted)) {
        return Err("Invalid Sec-WebSocket-Accept".into());
    }
    Ok(head.split_off(end + 4))
}

fn send_frame(stream: &mut impl Write, kind: u8, payload: &[u8]) -> Result<()> {
    let mut frame = vec![0x80 | kind];
    match payload.len() {
        len @ 0..126 => frame.push(0x80 | len as u8),
        len @ 126..0x1_0000 => {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        }
        len => {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(len as u64).to_be_bytes());
        }
    }
    let mask = random::<4>()?;
    frame.extend_from_slice(&mask);
    frame.extend(payload.iter().enumerate().map(|(at, byte)| byte ^ mask[at % 4]));
    stream.write_all(&frame).and_then(|()| stream.flush()).map_err(say)
}

/// The first whole frame of `data`, taken out of it: whether it is the last of its message, its kind and its content.
fn next_frame(data: &mut Vec<u8>) -> Result<Option<(bool, u8, Vec<u8>)>> {
    let &[first, second, ..] = data.as_slice() else {
        return Ok(None);
    };
    if second & 0x80 != 0 {
        return Err("Server sent a masked frame".into());
    }
    let (at, len) = match second & 0x7f {
        126 => match data.get(2..4) {
            Some(len) => (4, u64::from(u16::from_be_bytes([len[0], len[1]]))),
            None => return Ok(None),
        },
        127 => match data.get(2..10).and_then(|len| len.try_into().ok()) {
            Some(len) => (10, u64::from_be_bytes(len)),
            None => return Ok(None),
        },
        len => (2, u64::from(len)),
    };
    if len > LARGEST_MESSAGE as u64 {
        return Err("Frame is too large".into());
    }
    let end = at + len as usize;
    if data.len() < end {
        return Ok(None);
    }
    let payload = data[at..end].to_vec();
    data.drain(..end);
    Ok(Some((first & 0x80 != 0, first & 0xf, payload)))
}

enum Order {
    Say(String),
    Close,
}

/// Runs an open connection until it ends, and gives the reason.
fn talk(stream: &mut (impl Read + Write), mut data: Vec<u8>, orders: &Receiver<Order>, heard: &Sender<String>) -> Result<()> {
    let mut parts: Option<Vec<u8>> = None;
    let (mut last_heard, mut last_ping) = (Instant::now(), Instant::now());
    loop {
        while let Some((last, kind, payload)) = next_frame(&mut data)? {
            match (kind, parts.is_some()) {
                (0x8, _) => {
                    let code = payload.get(..2).map_or(1005, |code| u16::from_be_bytes([code[0], code[1]]));
                    let detail = String::from_utf8_lossy(payload.get(2..).unwrap_or_default()).into_owned();
                    let _ = send_frame(stream, 0x8, &1000u16.to_be_bytes());
                    let detail = if detail.is_empty() { detail } else { format!(": {detail}") };
                    return Err(format!("Server closed the connection ({code}{detail})"));
                }
                (0x9, _) => send_frame(stream, 0xa, &payload)?,
                (0xa, _) => {}
                (0x1, false) => parts = Some(payload),
                (0x0, true) => parts.as_mut().unwrap().extend_from_slice(&payload),
                (0x0, false) => return Err("Continuation frame without a start frame".into()),
                (0x1, true) => return Err("Nested fragmented message".into()),
                _ => return Err(format!("Unsupported opcode {kind}")),
            }
            if parts.as_ref().is_some_and(|parts| parts.len() > LARGEST_MESSAGE) {
                return Err("Message is too large".into());
            }
            if last && kind < 2
                && let Some(whole) = parts.take()
                && heard.send(String::from_utf8_lossy(&whole).into_owned()).is_err()
            {
                return Ok(());
            }
        }
        loop {
            match orders.try_recv() {
                Ok(Order::Say(text)) => send_frame(stream, 0x1, text.as_bytes())?,
                Ok(Order::Close) | Err(TryRecvError::Disconnected) => {
                    let _ = send_frame(stream, 0x8, &1000u16.to_be_bytes());
                    return Ok(());
                }
                Err(TryRecvError::Empty) => break,
            }
        }
        if last_ping.elapsed() > PING_EVERY {
            last_ping = Instant::now();
            send_frame(stream, 0x9, &[])?;
        }
        match take(stream, &mut data)? {
            Some(_) => last_heard = Instant::now(),
            None if last_heard.elapsed() > SILENCE_LIMIT => return Err("The connection went quiet".into()),
            None => {}
        }
    }
}

struct Connection {
    orders: Sender<Order>,
    heard: Mutex<Receiver<String>>,
    ended: Mutex<String>,
}

static CONNECTIONS: LazyLock<Mutex<HashMap<u64, Arc<Connection>>>> = LazyLock::new(Mutex::default);

fn connections() -> std::sync::MutexGuard<'static, HashMap<u64, Arc<Connection>>> {
    CONNECTIONS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn open<S: Read + Write + Send + 'static>(mut stream: S, host: &str, path: &str, protocols: &[String]) -> Result<Value> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let rest = upgrade(&mut stream, host, path, protocols)?;
    let ((orders, ordered), (hear, heard)) = (channel(), channel());
    let connection = Arc::new(Connection { orders, heard: Mutex::new(heard), ended: Mutex::default() });
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let own = connection.clone();
    let work = move || {
        let reason = talk(&mut stream, rest, &ordered, &hear).err().unwrap_or_else(|| "Client closed".into());
        *own.ended.lock().unwrap_or_else(PoisonError::into_inner) = reason;
        // The reader is told by the end of `hear`, so the reason is there first.
        drop(hear);
    };
    connections().insert(id, connection);
    if let Err(err) = std::thread::Builder::new().name("equicord-yandex".into()).spawn(work) {
        connections().remove(&id);
        return Err(say(err));
    }
    Ok(id.into())
}

/// `yandexConnect(host, port, path, protocols, station)`: a job that gives the connection's number.
fn connect(args: &Value) -> Result<Value> {
    let host = args[0].as_str().unwrap_or_default().to_ascii_lowercase();
    let port = args[1].as_u64().and_then(|port| u16::try_from(port).ok()).filter(|&port| port != 0).ok_or("Expected a port")?;
    let path = args[2].as_str().unwrap_or("/").to_owned();
    let protocols: Vec<String> = args[3].as_array().into_iter().flatten().filter_map(|text| Some(text.as_str()?.to_owned())).collect();
    let station = args[4].as_bool() == Some(true);
    if station && at_home(&host).is_none() || !station && !(yandex(&host) && port == 443) {
        return Err(format!("{host} is not a Yandex address"));
    }
    if connections().len() >= MOST_CONNECTIONS {
        return Err("Too many connections".into());
    }
    spawn(move || {
        let name = if port == 443 { host.clone() } else { format!("{host}:{port}") };
        open(secured(&host, port, station)?, &name, &path, &protocols)
    })
}

/// `yandexNext(id)`: a job that waits for the next message, `{ message }`, or the end, `{ closed: reason }`.
fn next(args: &Value) -> Result<Value> {
    let id = args[0].as_u64().unwrap_or_default();
    let connection = connections().get(&id).cloned().ok_or("The connection is closed")?;
    spawn(move || {
        let heard = connection.heard.lock().unwrap_or_else(PoisonError::into_inner).recv();
        Ok(match heard {
            Ok(message) => json!({ "message": message }),
            Err(_) => {
                connections().remove(&id);
                json!({ "closed": *connection.ended.lock().unwrap_or_else(PoisonError::into_inner) })
            }
        })
    })
}

fn order(args: &Value, order: Order) -> Result<Value> {
    let id = args[0].as_u64().unwrap_or_default();
    Ok(connections().get(&id).is_some_and(|connection| connection.orders.send(order).is_ok()).into())
}

// ---- Speakers at home

fn encode_name(name: &str, out: &mut Vec<u8>) {
    for label in name.split('.').filter(|label| !label.is_empty()) {
        let label = &label.as_bytes()[..label.len().min(63)];
        out.push(label.len() as u8);
        out.extend_from_slice(label);
    }
    out.push(0);
}

/// Asks to be answered directly, as this socket is not the one the answers for everybody go to.
fn query(questions: &[(&str, u16)]) -> Vec<u8> {
    let mut out = vec![0; 12];
    out[5] = questions.len() as u8;
    for (name, kind) in questions {
        encode_name(name, &mut out);
        out.extend_from_slice(&kind.to_be_bytes());
        out.extend_from_slice(&0x8001u16.to_be_bytes());
    }
    out
}

/// The name at `at` and where the data goes on after it.
fn read_name(data: &[u8], at: usize) -> Option<(String, usize)> {
    let (mut labels, mut at, mut next) = (Vec::new(), at, None);
    for _ in 0..128 {
        match *data.get(at)? {
            0 => return Some((labels.join("."), next.unwrap_or(at + 1))),
            len if len & 0xc0 == 0xc0 => {
                next.get_or_insert(at + 2);
                at = usize::from(len & 0x3f) << 8 | usize::from(*data.get(at + 1)?);
            }
            len => {
                let end = at + 1 + usize::from(len);
                labels.push(String::from_utf8_lossy(data.get(at + 1..end)?).into_owned());
                at = end;
            }
        }
    }
    None
}

#[derive(Default)]
struct Records {
    instances: HashSet<String>,
    services: HashMap<String, (String, u16)>,
    texts: HashMap<String, HashMap<String, String>>,
    addresses: HashMap<String, Ipv4Addr>,
}

impl Records {
    /// Keeps what an answer says and gives the speakers it named first.
    fn read(&mut self, data: &[u8]) -> Vec<String> {
        let mut found = Vec::new();
        let _ = self.read_all(data, &mut found);
        found
    }

    fn read_all(&mut self, data: &[u8], found: &mut Vec<String>) -> Option<()> {
        let half = |at: usize| Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?));
        let mut at = 12;
        for _ in 0..half(4)? {
            at = read_name(data, at)?.1 + 4;
        }
        for _ in 0..u32::from(half(6)?) + u32::from(half(8)?) + u32::from(half(10)?) {
            let (name, record) = read_name(data, at)?;
            let (name, start) = (name.to_lowercase(), record + 10);
            let end = start + usize::from(half(record + 8)?);
            let content = data.get(start..end)?;
            match half(record)? {
                12 if name == SERVICE => {
                    let (instance, _) = read_name(data, start)?;
                    if self.instances.len() < 64 && self.instances.insert(instance.clone()) {
                        found.push(instance);
                    }
                }
                33 if content.len() > 6 => {
                    let (target, _) = read_name(data, start + 6)?;
                    self.services.insert(name, (target.to_lowercase(), half(start + 4)?));
                }
                16 => {
                    let (mut entries, mut rest) = (HashMap::new(), content);
                    while let Some((&len, tail)) = rest.split_first() {
                        let (text, tail) = tail.split_at(usize::from(len).min(tail.len()));
                        if let Some((key, value)) = String::from_utf8_lossy(text).split_once('=') {
                            entries.insert(key.to_owned(), value.to_owned());
                        }
                        rest = tail;
                    }
                    self.texts.insert(name, entries);
                }
                1 => {
                    if let Ok(ip) = <[u8; 4]>::try_from(content) {
                        self.addresses.insert(name, ip.into());
                    }
                }
                _ => {}
            }
            at = end;
        }
        Some(())
    }

    fn stations(&self) -> Vec<Value> {
        let station = |instance: &String| {
            let key = instance.to_lowercase();
            let ((target, port), entries) = (self.services.get(&key)?, self.texts.get(&key)?);
            let id = entries.get("deviceId").or_else(|| entries.get("device_id"))?;
            let host = self.addresses.get(target).map_or_else(|| target.clone(), ToString::to_string);
            let name = entries.get("name").map_or_else(|| instance.split('.').next().unwrap_or_default(), String::as_str);
            let platform = entries.get("platform").map_or("", String::as_str);
            Some(json!({ "deviceId": id, "platform": platform, "name": name, "host": host, "port": port }))
        };
        self.instances.iter().filter_map(station).collect()
    }
}

fn discover() -> Result<Value> {
    const ASK_AT: [u64; 7] = [0, 500, 1_500, 3_000, 6_000, 10_000, 13_000];
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(say)?;
    socket.set_read_timeout(Some(Duration::from_millis(200))).map_err(say)?;
    let (start, mut asked, mut records) = (Instant::now(), 0, Records::default());
    let mut data = [0; 9000];
    while start.elapsed() < Duration::from_secs(15) {
        if ASK_AT.get(asked).is_some_and(|&at| start.elapsed() >= Duration::from_millis(at)) {
            asked += 1;
            // Without a network there is nobody to ask, and the next time may be better.
            let _ = socket.send_to(&query(&[(SERVICE, 12)]), MDNS);
        }
        // Windows reports an unreachable receiver of an earlier question here, which says nothing about the others.
        let Ok((len, _)) = socket.recv_from(&mut data) else {
            continue;
        };
        for instance in records.read(&data[..len]) {
            let _ = socket.send_to(&query(&[(&instance, 33), (&instance, 16)]), MDNS);
        }
    }
    Ok(records.stations().into())
}

pub fn register() {
    use super::natives::register;

    register("yandexConnect", connect);
    register("yandexNext", next);
    register("yandexSend", |args| order(args, Order::Say(args[1].as_str().ok_or("Expected text")?.to_owned())));
    register("yandexClose", |args| order(args, Order::Close));
    register("yandexStations", |_| spawn(discover));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_yandex_and_the_home_network_are_reached() {
        assert!(yandex("ynison.music.yandex.ru") && yandex("yandex.net"));
        for host in ["notyandex.ru", "yandex.ru.example.com", "example.com/.yandex.ru", "a@b.yandex.ru", ""] {
            assert!(!yandex(host), "{host}");
        }
        assert!(at_home("192.168.1.20").is_some() && at_home("10.0.0.4").is_some());
        assert!(at_home("8.8.8.8").is_none() && at_home("speaker.local").is_none());
        assert!(connect(&json!(["example.com", 443, "/", [], false])).is_err());
        assert!(connect(&json!(["ynison.music.yandex.ru", 443, "/", [], true])).is_err());
    }

    #[test]
    fn messages_go_both_ways() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                head.push(byte[0]);
            }
            let head = String::from_utf8(head).unwrap();
            assert!(head.contains("Sec-WebSocket-Protocol: Bearer, v2\r\n"));
            let key = head.split("Sec-WebSocket-Key: ").nth(1).unwrap().split("\r\n").next().unwrap();
            let accept = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
            let accept = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY, accept.as_bytes());
            let accept = base64::engine::general_purpose::STANDARD.encode(accept);
            write!(stream, "HTTP/1.1 101 Switching Protocols\r\nSec-WebSocket-Accept: {accept}\r\n\r\n").unwrap();
            // A message in two parts with a ping between them, then a long one.
            stream.write_all(b"\x01\x03hel\x89\x01x\x80\x02lo").unwrap();
            let long = "y".repeat(70_000);
            stream.write_all(&[0x81, 127, 0, 0, 0, 0, 0, 1, 0x11, 0x70]).unwrap();
            stream.write_all(long.as_bytes()).unwrap();
            let mut frames = Vec::new();
            for _ in 0..2 {
                let mut start = [0; 6];
                stream.read_exact(&mut start).unwrap();
                let mut payload = vec![0; usize::from(start[1] & 0x7f)];
                stream.read_exact(&mut payload).unwrap();
                payload.iter_mut().enumerate().for_each(|(at, byte)| *byte ^= start[2 + at % 4]);
                frames.push((start[0], payload));
            }
            frames.sort();
            stream.write_all(b"\x88\x05\x03\xe8bye").unwrap();
            frames
        });
        let stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(TURN)).unwrap();
        let id = open(stream, "test", "/", &["Bearer".into(), "v2".into()]).unwrap().as_u64().unwrap();
        let connection = connections().get(&id).cloned().unwrap();
        let heard = connection.heard.lock().unwrap();
        assert_eq!(heard.recv().unwrap(), "hello");
        assert_eq!(heard.recv().unwrap().len(), 70_000);
        assert_eq!(order(&json!([id]), Order::Say("hi".into())).unwrap(), true);
        assert!(heard.recv().is_err());
        assert_eq!(*connection.ended.lock().unwrap(), "Server closed the connection (1000: bye)");
        assert_eq!(server.join().unwrap(), [(0x81, b"hi".to_vec()), (0x8a, b"x".to_vec())]);
        connections().remove(&id);
    }

    #[test]
    fn a_speaker_is_read_from_its_answer() {
        let mut data = vec![0, 0, 0x84, 0, 0, 0, 0, 4, 0, 0, 0, 0];
        let record = |data: &mut Vec<u8>, name: &str, kind: u16, content: &[u8]| {
            encode_name(name, data);
            data.extend_from_slice(&kind.to_be_bytes());
            data.extend_from_slice(&[0, 1, 0, 0, 0, 120]);
            data.extend_from_slice(&(content.len() as u16).to_be_bytes());
            data.extend_from_slice(content);
        };
        let name = |name: &str| {
            let mut out = Vec::new();
            encode_name(name, &mut out);
            out
        };
        record(&mut data, SERVICE, 12, &name("Kitchen._yandexio._tcp.local"));
        record(&mut data, "Kitchen._yandexio._tcp.local", 33, &[&[0, 0, 0, 0, 0x07, 0xc1][..], &name("Speaker.local")].concat());
        record(&mut data, "kitchen._yandexio._tcp.local", 16, b"\x0cdeviceId=abc\x10platform=yandexm");
        record(&mut data, "speaker.local", 1, &[192, 168, 1, 7]);
        let mut records = Records::default();
        assert_eq!(records.read(&data), ["Kitchen._yandexio._tcp.local"]);
        assert!(records.read(&data).is_empty());
        let wanted = json!({ "deviceId": "abc", "platform": "yandexm", "name": "Kitchen", "host": "192.168.1.7", "port": 1985 });
        assert_eq!(records.stations(), [wanted]);
        // Cut short anywhere, it is read as far as it goes.
        for len in 0..data.len() {
            Records::default().read(&data[..len]);
        }
    }

    #[test]
    #[ignore = "reaches Yandex, without any account"]
    fn yandex_answers() {
        let mut stream = secured("ynison.music.yandex.ru", 443, false).unwrap();
        let path = "/redirector.YnisonRedirectService/GetRedirectToYnison";
        let answer = upgrade(&mut stream, "ynison.music.yandex.ru", path, &["Bearer".into(), "v2".into()]);
        crate::log(&format!("{answer:?}"));
        assert!(answer.map_or_else(|err| err.starts_with("Unexpected handshake response: HTTP/1.1"), |_| true));
    }
}
