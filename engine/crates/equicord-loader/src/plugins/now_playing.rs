//! Converted from Illegalcord's IllegalcordDynamicIsland/native.ts: the local adapter the WebNowPlaying browser
//! extension reports SoundCloud playback to, and the Windows media buttons for the Spotify app.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

const PORT: u16 = 8975;
const MOST_PLAYERS: usize = 4;
const MOST_PAYLOAD: usize = 16_384;
pub const EVENT: &str = "equicord:web-now-playing";

#[derive(Clone, Default)]
struct Player {
    name: String,
    title: String,
    artist: String,
    cover: String,
    playing: bool,
    stopped: bool,
}

struct Client {
    id: u64,
    stream: TcpStream,
    player: Player,
}

#[derive(Default)]
struct Adapter {
    /// Names of the plugins using the adapter. It closes with the last one.
    consumers: Vec<String>,
    run: u64,
    clients: Vec<Client>,
    published: Value,
}

static ADAPTER: Mutex<Option<Adapter>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn with<R>(use_adapter: impl FnOnce(&mut Adapter) -> R) -> R {
    use_adapter(ADAPTER.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Adapter::default))
}

impl Adapter {
    fn selected(&self) -> Option<&Client> {
        let active = || {
            self.clients
                .iter()
                .filter(|c| c.player.name == "SoundCloud" && !c.player.title.is_empty() && !c.player.stopped)
        };
        active().find(|c| c.player.playing).or_else(|| active().next())
    }

    fn state(&self) -> Value {
        self.selected().map_or(Value::Null, |Client { player, .. }| {
            json!({ "title": player.title, "artist": player.artist, "cover": player.cover, "playing": player.playing })
        })
    }
}

fn publish(error: Option<&str>) {
    let changed = with(|adapter| {
        let state = json!({ "track": adapter.state(), "error": error });
        (state != adapter.published).then(|| {
            adapter.published = state.clone();
            state
        })
    });
    if let Some(state) = changed {
        crate::bridge::dispatch_event(EVENT, state);
    }
}

fn clip(value: &str, most: usize) -> String {
    value.chars().take(most).collect()
}

fn cover(value: &str) -> String {
    let host = value.strip_prefix("https://").and_then(|rest| rest.split(['/', '?', '#']).next());
    let known = host
        .and_then(|host| host.strip_prefix('i')?.strip_suffix(".sndcdn.com"))
        .is_some_and(|digit| digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit());
    if known && value.len() <= 2048 { value.to_owned() } else { String::new() }
}

/// Whether the message changed the player.
fn update_player(player: &mut Player, message: &str) -> bool {
    let Some((key, value)) = message.split_once(' ') else {
        return false;
    };
    match key {
        "PLAYER_NAME" => player.name = clip(value, 128),
        "TITLE" => player.title = clip(value, 512),
        "ARTIST" => player.artist = clip(value, 512),
        "STATE" => {
            player.playing = value == "PLAYING";
            player.stopped = value != "PLAYING" && value != "PAUSED";
        }
        "COVER_URL" => player.cover = cover(value),
        _ => return false,
    }
    true
}

fn allowed_origin(origin: &str) -> bool {
    origin == "chrome-extension://jfakgfcdgpghbbefmdfjkbdlibjgnbli"
        || origin.strip_prefix("moz-extension://").is_some_and(|id| {
            id.len() == 36 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b) || b == b'-')
        })
}

/// SHA-1, which the WebSocket handshake asks for.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut state = [0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend((data.len() as u64 * 8).to_be_bytes());
    for block in message.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (word, bytes) in w.iter_mut().zip(block.chunks_exact(4)) {
            *word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..20 => ((b & c) | (!b & d), 0x5a82_7999),
                20..40 => (b ^ c ^ d, 0x6ed9_eba1),
                40..60 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6u32),
            };
            let next = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, next);
        }
        for (total, value) in state.iter_mut().zip([a, b, c, d, e]) {
            *total = total.wrapping_add(value);
        }
    }
    let mut out = [0; 20];
    for (bytes, word) in out.chunks_exact_mut(4).zip(state) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn accept_key(key: &str) -> String {
    use base64::Engine;

    base64::engine::general_purpose::STANDARD
        .encode(sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes()))
}

fn handshake(stream: &mut TcpStream) -> Option<()> {
    let mut request = Vec::new();
    let mut byte = [0];
    while !request.ends_with(b"\r\n\r\n") {
        if request.len() > 8192 || stream.read(&mut byte).ok()? == 0 {
            return None;
        }
        request.push(byte[0]);
    }
    let request = String::from_utf8(request).ok()?;
    let header = |name: &str| {
        request
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.trim())
    };
    if !header("Origin").is_some_and(allowed_origin) {
        _ = stream.write_all(b"HTTP/1.1 401 Unauthorized\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
        return None;
    }
    let accept = accept_key(header("Sec-WebSocket-Key")?);
    let reply = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    stream.write_all(reply.as_bytes()).ok()
}

fn frame(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0x80 | opcode];
    if payload.len() < 126 {
        out.push(payload.len() as u8);
    } else {
        out.push(126);
        out.extend((payload.len() as u16).to_be_bytes());
    }
    out.extend(payload);
    out
}

/// One client frame as whether it is final, its opcode and its unmasked payload.
fn read_frame(stream: &mut impl Read) -> Option<(bool, u8, Vec<u8>)> {
    let mut head = [0; 2];
    stream.read_exact(&mut head).ok()?;
    let length = match head[1] & 0x7f {
        126 => {
            let mut bytes = [0; 2];
            stream.read_exact(&mut bytes).ok()?;
            usize::from(u16::from_be_bytes(bytes))
        }
        127 => return None,
        length => usize::from(length),
    };
    // Every frame from a client is masked.
    if length > MOST_PAYLOAD || head[1] & 0x80 == 0 || head[0] & 0x70 != 0 {
        return None;
    }
    let mut mask = [0; 4];
    stream.read_exact(&mut mask).ok()?;
    let mut payload = vec![0; length];
    stream.read_exact(&mut payload).ok()?;
    for (byte, key) in payload.iter_mut().zip(mask.iter().cycle()) {
        *byte ^= key;
    }
    Some((head[0] & 0x80 != 0, head[0] & 0x0f, payload))
}

fn serve(run: u64, mut stream: TcpStream) {
    _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    if handshake(&mut stream).is_none() {
        return;
    }
    _ = stream.set_read_timeout(None);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let Ok(writer) = stream.try_clone() else { return };
    let player = Player { stopped: true, ..Player::default() };
    let joined = with(|adapter| {
        let room = adapter.run == run && adapter.clients.len() < MOST_PLAYERS;
        if room {
            adapter.clients.push(Client { id, stream: writer, player });
        }
        room
    });
    if !joined {
        _ = stream.write_all(&frame(8, &1008u16.to_be_bytes()));
        return;
    }
    _ = stream.write_all(&frame(1, b"ADAPTER_VERSION 1.0.0;WNPLIB_REVISION 2"));
    let mut message = Vec::new();
    while let Some((last, opcode, payload)) = read_frame(&mut stream) {
        match opcode {
            0 | 1 if message.len() + payload.len() <= MOST_PAYLOAD => {
                message.extend(payload);
                if !last {
                    continue;
                }
                let text = String::from_utf8(std::mem::take(&mut message));
                let changed = text.is_ok_and(|text| {
                    with(|adapter| {
                        let client = adapter.clients.iter_mut().find(|client| client.id == id);
                        client.is_some_and(|client| update_player(&mut client.player, &text))
                    })
                });
                if changed {
                    publish(None);
                }
            }
            9 => _ = stream.write_all(&frame(10, &payload)),
            10 => {}
            _ => break,
        }
    }
    _ = stream.shutdown(Shutdown::Both);
    with(|adapter| adapter.clients.retain(|client| client.id != id));
    publish(None);
}

fn listen(run: u64) {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", PORT)) else {
        publish(Some(
            "Could not start WebNowPlaying on port 8975. Close any other adapter using this port, then toggle SoundCloud off and on.",
        ));
        return;
    };
    _ = listener.set_nonblocking(true);
    while with(|adapter| adapter.run == run) {
        match listener.accept() {
            Ok((stream, _)) => {
                _ = stream.set_nonblocking(false);
                _ = std::thread::Builder::new()
                    .name("equicord-now-playing-client".into())
                    .spawn(move || serve(run, stream));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// `webNowPlaying(enabled, consumer)`: opens or closes the adapter and returns what is playing.
pub fn configure(args: &Value) -> Result<Value, String> {
    let (Some(enabled), Some(consumer @ ("island" | "rpc"))) = (args[0].as_bool(), args[1].as_str()) else {
        return Err("Invalid SoundCloud setting.".into());
    };
    let start = with(|adapter| {
        let running = !adapter.consumers.is_empty();
        adapter.consumers.retain(|name| name != consumer);
        if enabled {
            adapter.consumers.push(consumer.to_owned());
        }
        if adapter.consumers.is_empty() {
            adapter.run = 0;
            for client in adapter.clients.drain(..) {
                _ = client.stream.shutdown(Shutdown::Both);
            }
            adapter.published = Value::Null;
        } else if !running {
            adapter.run = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            return Some(adapter.run);
        }
        None
    });
    if let Some(run) = start {
        std::thread::Builder::new()
            .name("equicord-now-playing".into())
            .spawn(move || listen(run))
            .map_err(|err| err.to_string())?;
    }
    Ok(with(|adapter| adapter.state()))
}

/// `controlWebNowPlaying(action)`: false once the player is gone.
pub fn control(args: &Value) -> Result<Value, String> {
    let command: &[u8] = match args[0].as_str() {
        Some("play") => b"TRY_SET_STATE PLAYING",
        Some("pause") => b"TRY_SET_STATE PAUSED",
        Some("previous") => b"TRY_SKIP_PREVIOUS",
        Some("next") => b"TRY_SKIP_NEXT",
        _ => return Ok(false.into()),
    };
    Ok(with(|adapter| {
        adapter
            .selected()
            .is_some_and(|client| (&client.stream).write_all(&frame(1, command)).is_ok())
    })
    .into())
}

/// `controlSpotify(action)`: sends a media command to the Spotify app's own window, and to nothing else.
#[cfg(windows)]
pub fn control_spotify(args: &Value) -> Result<Value, String> {
    use std::ffi::c_void;

    const WM_APPCOMMAND: u32 = 0x0319;
    const QUERY_LIMITED: u32 = 0x1000;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(callback: extern "system" fn(*mut c_void, isize) -> i32, data: isize) -> i32;
        fn GetWindowThreadProcessId(window: *mut c_void, process: *mut u32) -> u32;
        fn GetWindowTextLengthW(window: *mut c_void) -> i32;
        fn PostMessageW(window: *mut c_void, message: u32, wparam: usize, lparam: isize) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, process: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(process: *mut c_void, flags: u32, name: *mut u16, size: *mut u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    extern "system" fn find(window: *mut c_void, data: isize) -> i32 {
        // SAFETY: EnumWindows hands a live window, and data is the pointer passed below.
        unsafe {
            if GetWindowTextLengthW(window) == 0 {
                return 1;
            }
            let mut id = 0;
            GetWindowThreadProcessId(window, &mut id);
            let process = OpenProcess(QUERY_LIMITED, 0, id);
            if process.is_null() {
                return 1;
            }
            let mut name = [0u16; 1024];
            let mut size = name.len() as u32;
            let named = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut size) != 0;
            CloseHandle(process);
            let path = String::from_utf16_lossy(&name[..size as usize]).to_ascii_lowercase();
            if named && path.ends_with("\\spotify.exe") {
                *(data as *mut *mut c_void) = window;
                return 0;
            }
            1
        }
    }

    let command: isize = match args[0].as_str() {
        Some("next") => 11,
        Some("previous") => 12,
        Some("playpause") => 14,
        _ => return Err("Unknown Spotify action.".into()),
    };
    let mut window: *mut c_void = std::ptr::null_mut();
    // SAFETY: the callback only writes the found window through this pointer during the call.
    unsafe {
        EnumWindows(find, &mut window as *mut _ as isize);
        Ok((!window.is_null() && PostMessageW(window, WM_APPCOMMAND, window as usize, command << 16) != 0).into())
    }
}

#[cfg(not(windows))]
pub fn control_spotify(_args: &Value) -> Result<Value, String> {
    Ok(false.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_the_handshake_from_the_websocket_specification() {
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    #[test]
    fn only_the_extension_may_connect_and_only_soundcloud_covers_load() {
        assert!(allowed_origin("chrome-extension://jfakgfcdgpghbbefmdfjkbdlibjgnbli"));
        assert!(allowed_origin("moz-extension://01234567-89ab-cdef-0123-456789abcdef"));
        assert!(!allowed_origin("https://example.org"));
        assert!(!allowed_origin("moz-extension://../"));
        assert_eq!(cover("https://i1.sndcdn.com/a.jpg"), "https://i1.sndcdn.com/a.jpg");
        for bad in ["http://i1.sndcdn.com/a", "https://i1.sndcdn.com.example.org/a", "https://u@i1.sndcdn.com/a"] {
            assert_eq!(cover(bad), "");
        }
    }

    #[test]
    fn reads_a_masked_frame_and_follows_a_player() {
        let mut bytes = vec![0x81, 0x85, 1, 2, 3, 4];
        bytes.extend(b"hello".iter().zip([1u8, 2, 3, 4, 1]).map(|(b, k)| b ^ k));
        assert_eq!(read_frame(&mut bytes.as_slice()), Some((true, 1, b"hello".to_vec())));
        assert_eq!(read_frame(&mut [0x81u8, 0x01, b'a'].as_slice()), None);
        let mut player = Player { stopped: true, ..Player::default() };
        for message in ["PLAYER_NAME SoundCloud", "TITLE A song", "STATE PLAYING"] {
            assert!(update_player(&mut player, message));
        }
        assert!(!update_player(&mut player, "VOLUME 3") && player.playing && !player.stopped);
        assert_eq!(player.title, "A song");
    }
}
