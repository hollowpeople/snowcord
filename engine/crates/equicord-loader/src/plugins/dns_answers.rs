//! CustomDNS's half of the system: asks a DNS server of the user's choice, and gives its answers to Phoenix in place of
//! what the system would find. Phoenix keeps checking the certificate for the host's name, so an answer can fail but
//! not fake a host.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::illegalcord::spawn;

struct Answer {
    addresses: Vec<IpAddr>,
    until: Instant,
}

static ANSWERS: RwLock<Option<HashMap<String, Answer>>> = RwLock::new(None);

/// The address to use for a host, or none to leave it to the system.
pub fn answer(host: &str) -> Option<String> {
    static TURN: AtomicUsize = AtomicUsize::new(0);
    let answers = ANSWERS.read().ok()?;
    let answer = answers.as_ref()?.get(&host.trim_end_matches('.').to_ascii_lowercase())?;
    if Instant::now() > answer.until {
        return None;
    }
    // Trying again gets another address, should one be down.
    let turn = TURN.fetch_add(1, Ordering::Relaxed);
    answer.addresses.get(turn.checked_rem(answer.addresses.len())?).map(IpAddr::to_string)
}

fn host_name(value: &Value) -> Result<String, String> {
    let name = value.as_str().unwrap_or_default().trim_end_matches('.').to_ascii_lowercase();
    let label = |label: &str| {
        (1..=63).contains(&label.len()) && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    };
    if name.len() <= 253 && name.split('.').all(label) { Ok(name) } else { Err("That is not a host name".into()) }
}

fn question(id: u16, host: &str, family: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(host.len() + 18);
    out.extend(id.to_be_bytes());
    // A plain question that wants the server to look further, one question, nothing else.
    out.extend([1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    for label in host.split('.') {
        out.push(label.len() as u8);
        out.extend(label.as_bytes());
    }
    out.extend([0, 0, if family == 6 { 28 } else { 1 }, 0, 1]);
    out
}

fn skip_name(data: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match *data.get(at)? {
            0 => return Some(at + 1),
            len if len & 0xc0 == 0xc0 => return Some(at + 2),
            len => at += usize::from(len) + 1,
        }
    }
}

fn read_answer(data: &[u8], id: u16, family: u8) -> Result<Vec<IpAddr>, String> {
    let half = |at: usize| Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?));
    if half(0) != Some(id) || data.len() < 12 || data[2] & 0x80 == 0 {
        return Err("The DNS server gave a bad answer".into());
    }
    match data[3] & 0xf {
        0 => {}
        3 => return Err("The host does not exist".into()),
        code => return Err(format!("The DNS server refused the question ({code})")),
    }
    let list = || {
        let mut at = 12;
        for _ in 0..half(4)? {
            at = skip_name(data, at)? + 4;
        }
        let mut found = Vec::new();
        for _ in 0..half(6)? {
            at = skip_name(data, at)?;
            let (kind, len) = (half(at)?, usize::from(half(at + 8)?));
            let value = data.get(at + 10..at + 10 + len)?;
            match (kind, family) {
                (1, 4) => found.push(IpAddr::from(<[u8; 4]>::try_from(value).ok()?)),
                (28, 6) => found.push(IpAddr::from(<[u8; 16]>::try_from(value).ok()?)),
                _ => {}
            }
            at += 10 + len;
        }
        Some(found)
    };
    list().ok_or_else(|| "The DNS server gave a bad answer".into())
}

fn ask(server: IpAddr, host: &str, family: u8, limit: Duration) -> Result<Vec<IpAddr>, String> {
    let mut id = [0; 2];
    getrandom::fill(&mut id).map_err(|err| err.to_string())?;
    let id = u16::from_be_bytes(id);
    let any: IpAddr = if server.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let run = || -> std::io::Result<Vec<u8>> {
        let socket = UdpSocket::bind(SocketAddr::new(any, 0))?;
        socket.set_read_timeout(Some(limit))?;
        socket.connect(SocketAddr::new(server, 53))?;
        socket.send(&question(id, host, family))?;
        let mut data = vec![0; 4096];
        let len = socket.recv(&mut data)?;
        data.truncate(len);
        Ok(data)
    };
    let data = run().map_err(|err| match err.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => "DNS request timed out.".to_owned(),
        _ => err.to_string(),
    })?;
    read_answer(&data, id, family)
}

/// `resolveDns(host, servers, family, timeoutMs)`: a job that gives the addresses the first server with an answer has.
fn resolve(args: &Value) -> Result<Value, String> {
    let host = host_name(&args[0])?;
    let family = if args[2].as_u64() == Some(6) { 6 } else { 4 };
    let limit = Duration::from_millis(args[3].as_u64().unwrap_or(5000).clamp(200, 10_000));
    let servers: Vec<IpAddr> = args[1]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|server| server.as_str()?.trim().parse().ok())
        .take(4)
        .collect();
    if servers.is_empty() {
        return Err("No DNS servers configured.".into());
    }
    spawn(move || {
        let mut last = "No addresses returned.".to_owned();
        let limit = limit / servers.len() as u32;
        for server in servers {
            match ask(server, &host, family, limit) {
                Ok(found) if !found.is_empty() => {
                    return Ok(found.iter().map(IpAddr::to_string).collect::<Vec<_>>().into());
                }
                Ok(_) => {}
                Err(err) => last = err,
            }
        }
        Err(last)
    })
}

/// `setDnsAnswers({ host: { addresses, seconds } })`: what Phoenix's next lookups get. Null gives them back to the system.
fn set_answers(args: &Value) -> Result<Value, String> {
    let answers = args[0].as_object().map(|hosts| {
        hosts
            .iter()
            .filter_map(|(host, answer)| {
                let host = host_name(&json!(host)).ok()?;
                let list = answer["addresses"].as_array()?;
                let addresses: Vec<IpAddr> = list.iter().filter_map(|address| address.as_str()?.parse().ok()).collect();
                let seconds = answer["seconds"].as_u64()?.min(3600);
                (!addresses.is_empty()).then(|| (host, Answer { addresses, until: Instant::now() + Duration::from_secs(seconds) }))
            })
            .collect::<HashMap<_, _>>()
    });
    let count = answers.as_ref().map_or(0, HashMap::len);
    *ANSWERS.write().unwrap_or_else(|err| err.into_inner()) = answers;
    Ok(count.into())
}

pub fn register() {
    use super::natives::register;

    crate::api::settings_model::on_change(|key| {
        if key == "plugins.CustomDNS.enabled" && !crate::api::settings_model::get_or(key, false) {
            let _ = set_answers(&json!([null]));
        }
    });
    register("resolveDns", resolve);
    register("setDnsAnswers", set_answers);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_and_its_answer() {
        let sent = question(0x1234, "gateway.discord.gg", 4);
        assert_eq!(sent[..12], [0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&sent[12..], b"\x07gateway\x07discord\x02gg\0\0\x01\0\x01");
        let mut reply = sent.clone();
        reply[2] = 0x81;
        reply[7] = 2;
        // An alias first, then an address, both with a pointer for a name.
        reply.extend(b"\xc0\x0c\0\x05\0\x01\0\0\0\x3c\0\x02\xc0\x0c");
        reply.extend(b"\xc0\x0c\0\x01\0\x01\0\0\0\x3c\0\x04\xa2\x9f\x80\xe9");
        assert_eq!(read_answer(&reply, 0x1234, 4), Ok(vec![IpAddr::from([162, 159, 128, 233])]));
        assert_eq!(read_answer(&reply, 0x1234, 6), Ok(vec![]));
        assert!(read_answer(&reply, 1, 4).is_err());
        for len in 0..reply.len() {
            let _ = read_answer(&reply[..len], 0x1234, 4);
        }
        reply[3] = 3;
        assert!(read_answer(&reply, 0x1234, 4).is_err());
    }

    #[test]
    fn answers_are_used_until_they_are_old() {
        let given = json!([{ "Discord.test": { "addresses": ["10.0.0.1", "10.0.0.2", "x"], "seconds": 60 },
            "old.test": { "addresses": ["10.0.0.3"], "seconds": 0 }, "bad host": { "addresses": ["10.0.0.4"], "seconds": 60 } }]);
        assert_eq!(set_answers(&given), Ok(2.into()));
        let (first, second) = (answer("discord.test").unwrap(), answer("DISCORD.TEST.").unwrap());
        assert_ne!(first, second);
        std::thread::sleep(Duration::from_millis(2));
        assert_eq!(answer("old.test"), None);
        assert_eq!(answer("other.test"), None);
        assert_eq!(set_answers(&json!([null])), Ok(0.into()));
        assert_eq!(answer("discord.test"), None);
    }
}
