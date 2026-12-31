//! Illegalcord's NitroSniper, copyright (c) 2026 neo (engine/plugins/illegalcord/NitroSniper/LICENSE), in Rust. It redeems the
//! Nitro gift links that arrive in chat, one after the other.
//! Its CAPTCHA services are left out on purpose. A CAPTCHA is for the person at the computer.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::Duration;

use serde_json::{Value, json};

use crate::api::rest::{self, Response};
use crate::api::{gateway, settings_model, state};

const PRE_CHECK: &str = "plugins.NitroSniper.preCheckGiftCodes";
const IGNORE_OWN: &str = "plugins.NitroSniper.ignoreOwnGiftLinks";
const WEBHOOK_URL: &str = "plugins.NitroSniper.webhookUrl";
const UNKNOWN_GIFT_CODE: u64 = 10038;
const GIFT_REDEMPTION_EXHAUSTED: u64 = 50050;
const LARGEST_READ: u64 = 1024 * 1024;
/// Tells the plugin's TypeScript side which code is left for the user.
const CAPTCHA: &str = "equicord:nitro-sniper-captcha";

#[derive(Clone, Default)]
struct Claim {
    id: u64,
    code: String,
    /// What the webhook says about where it was found. Nighty's finds have none, as it sends its own.
    found: Option<Found>,
}

#[derive(Clone, Default)]
struct Found {
    account: Option<String>,
    account_id: Option<String>,
    author_id: Option<String>,
    author: Option<String>,
    author_avatar: Option<String>,
    channel_id: Option<String>,
    channel: Option<String>,
    guild_id: Option<String>,
    guild: Option<String>,
    message_id: Option<String>,
}

#[derive(Default)]
struct Sniper {
    /// Counts starts and stops, so that what an earlier run left behind can tell it is over.
    run: u64,
    listener: Option<u64>,
    started: i64,
    last_id: u64,
    queue: VecDeque<Claim>,
    seen: HashSet<String>,
    /// Whether a code that had to wait can still be redeemed.
    unavailable: HashMap<String, bool>,
}

static SNIPER: LazyLock<Mutex<Sniper>> = LazyLock::new(Mutex::default);

// Never held while a request is sent: its answer can come before `send` returns.
fn sniper() -> MutexGuard<'static, Sniper> {
    SNIPER.lock().unwrap_or_else(|err| err.into_inner())
}

fn log(message: &str) {
    crate::log(&format!("NitroSniper: {message}"));
}

fn owned(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

/// The codes in `discord.gift/`, `discord.com/gift/` and `discord.com/gifts/` links: 16 to 24 letters and digits.
fn gift_codes(content: &str) -> Vec<&str> {
    let (mut codes, mut read) = (Vec::new(), 0);
    for (at, _) in content.match_indices("discord.") {
        if at < read {
            continue;
        }
        let link = ["discord.gift/", "discord.com/gifts/", "discord.com/gift/"].into_iter().find(|link| content[at..].starts_with(link));
        let Some(link) = link else { continue };
        let start = at + link.len();
        let code = code_at(&content[start..]);
        if (16..=24).contains(&code.len()) {
            codes.push(code);
            read = start + code.len();
        }
    }
    codes
}

fn code_at(text: &str) -> &str {
    &text[..text.bytes().take_while(u8::is_ascii_alphanumeric).count()]
}

fn on_message(data: &str) {
    // Every message comes through here, so most are let go before they are parsed.
    if !data.contains("discord.") {
        return;
    }
    let Ok(message) = serde_json::from_str::<Value>(data) else { return };
    let codes = gift_codes(message["content"].as_str().unwrap_or_default());
    if codes.is_empty() {
        return;
    }
    let me = state::query("me", "", "");
    if settings_model::get_or(IGNORE_OWN, false) && message["author"]["id"] == me["id"] {
        return;
    }
    let sent = message["timestamp"].as_str().and_then(|time| time.parse::<jiff::Timestamp>().ok());
    if sent.is_some_and(|sent| sent.as_millisecond() < sniper().started) {
        return;
    }
    for code in codes {
        if !sniper().seen.contains(code) {
            enqueue(code, Some(found(&message, &me)));
        }
    }
}

fn found(message: &Value, me: &Value) -> Found {
    let author = &message["author"];
    let name = |user: &Value| owned(&user["global_name"]).or_else(|| owned(&user["username"]));
    let channel_id = message["channel_id"].as_str().unwrap_or_default();
    let channel = state::query("channel", channel_id, "");
    let guild_id = owned(&channel["guild_id"]).or_else(|| owned(&message["guild_id"]));
    let guild = guild_id.as_ref().map(|id| state::query("guild", id, ""));
    Found {
        account: name(me),
        account_id: owned(&me["id"]),
        author_id: owned(&author["id"]),
        author: name(author),
        author_avatar: avatar(author),
        channel_id: owned(&message["channel_id"]),
        channel: owned(&channel["name"]).filter(|name| !name.is_empty()),
        guild: guild.and_then(|guild| owned(&guild["name"])),
        guild_id,
        message_id: owned(&message["id"]),
    }
}

fn avatar(user: &Value) -> Option<String> {
    let id = user["id"].as_str()?;
    Some(match user["avatar"].as_str() {
        Some(hash) => format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size=128"),
        None => format!("https://cdn.discordapp.com/embed/avatars/{}.png", (id.parse::<u64>().ok()? >> 22) % 6),
    })
}

fn enqueue(code: &str, found: Option<Found>) {
    let mut sniper = sniper();
    if !sniper.seen.insert(code.to_owned()) {
        return;
    }
    sniper.last_id += 1;
    let id = sniper.last_id;
    sniper.queue.push_back(Claim { id, code: code.to_owned(), found });
    let (first, run) = (sniper.queue.len() == 1, sniper.run);
    drop(sniper);
    if first {
        redeem_next();
    } else if settings_model::get_or(PRE_CHECK, true) {
        look_up(code, run);
    }
}

/// Discord's web page looks up a gift when it draws the link, and the original reads what that found. Phoenix keeps it
/// to itself, so a code that has to wait is looked up here. Nothing waits for the answer.
fn look_up(code: &str, run: u64) {
    let request = json!({ "method": "GET", "path": format!("/entitlements/gift-codes/{code}?with_application=false&with_subscription_plan=true") });
    let code = code.to_owned();
    rest::send(&request.to_string(), move |result| {
        let Ok(response) = result else { return };
        let gone = is_gone(&response);
        let mut sniper = sniper();
        if sniper.run == run {
            sniper.unavailable.insert(code, gone);
        }
    });
}

fn is_gone(response: &Response) -> bool {
    let gift: Value = serde_json::from_str(&response.text).unwrap_or_default();
    if !(200..300).contains(&response.status) {
        return matches!(gift["code"].as_u64(), Some(UNKNOWN_GIFT_CODE | GIFT_REDEMPTION_EXHAUSTED));
    }
    let used_up = gift["uses"].as_u64().zip(gift["max_uses"].as_u64()).is_some_and(|(uses, most)| uses >= most);
    gift["redeemed"] == true || gift["revoked"] == true || used_up
}

fn redeem_next() {
    let pre_check = settings_model::get_or(PRE_CHECK, true);
    let mut sniper = sniper();
    while pre_check && sniper.queue.front().is_some_and(|claim| sniper.unavailable.get(&claim.code) == Some(&true)) {
        log("Skipped a gift already known to be unavailable.");
        sniper.queue.pop_front();
    }
    let Some(claim) = sniper.queue.front().cloned() else { return };
    drop(sniper);
    let request = json!({ "method": "POST", "path": format!("/entitlements/gift-codes/{}/redeem", claim.code), "body": {} });
    rest::send(&request.to_string(), move |result| redeemed(claim, result));
}

fn redeemed(claim: Claim, result: Result<Response, String>) {
    let mut sniper = sniper();
    // It was turned off in the meantime.
    if sniper.queue.front().is_none_or(|first| first.id != claim.id) {
        return;
    }
    sniper.queue.pop_front();
    drop(sniper);
    // The original logs the code too. A failed one can still be worth something, and people share their logs.
    let captcha = result.as_ref().is_ok_and(asks_captcha);
    let error = refusal(result);
    match &error {
        None => log("Successfully redeemed a code"),
        Some(_) if captcha => {
            log("A gift asked for a CAPTCHA, so it is left for you to redeem");
            crate::bridge::dispatch_event(CAPTCHA, json!({ "code": claim.code }));
        }
        Some(error) => log(&format!("Failed to redeem a code: {error}")),
    }
    redeem_next();
    notify(claim, error.is_none());
}

/// Whether Discord wants to see a person first. Phoenix's client reports its CAPTCHA errors as a 400 with nothing in it.
fn asks_captcha(response: &Response) -> bool {
    let body: Value = serde_json::from_str(&response.text).unwrap_or_default();
    response.status == 400 && (response.text.is_empty() || !body["captcha_key"].is_null() || !body["captcha_sitekey"].is_null())
}

/// Why Discord did not redeem a code, or nothing if it did.
fn refusal(result: Result<Response, String>) -> Option<String> {
    let detail = match result {
        Ok(response) if (200..300).contains(&response.status) => return None,
        Ok(response) => {
            let body: Value = serde_json::from_str(&response.text).unwrap_or_default();
            let message = body["message"].as_str().filter(|text| !text.is_empty()).map(|text| format!(": {text}"));
            format!("Discord returned status {}{}", response.status, message.unwrap_or_default())
        }
        Err(error) => return Some(error),
    };
    Some(if detail.ends_with(['.', '!', '?']) { detail } else { format!("{detail}.") })
}

fn notify(claim: Claim, claimed: bool) {
    let Claim { code, found: Some(found), .. } = claim else { return };
    let url = settings_model::value(WEBHOOK_URL).and_then(|url| owned(&url)).unwrap_or_default();
    if url.trim().is_empty() {
        return;
    }
    let request = json!({ "method": "GET", "path": format!("/entitlements/gift-codes/{code}?with_application=false&with_subscription_plan=true") });
    rest::send(&request.to_string(), move |result| {
        let gift = result.ok().filter(|response| (200..300).contains(&response.status));
        let gift: Value = gift.and_then(|response| serde_json::from_str(&response.text).ok()).unwrap_or_default();
        let kind = owned(&gift["subscription_plan"]["name"]).or_else(|| owned(&gift["store_listing"]["sku"]["name"]));
        send_webhook(&url, &payload(claim_embed(claimed, &code, &found, kind)), |sent| {
            if let Err(error) = sent {
                log(&format!("Failed to send NitroSniper webhook notification: {error}"));
            }
        });
    });
}

fn now() -> String {
    jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

fn payload(embed: Value) -> Value {
    json!({ "username": "NitroSniper", "embeds": [embed], "allowed_mentions": { "parse": [] } })
}

fn test_embed() -> Value {
    json!({
        "title": "NitroSniper Webhook Test",
        "color": 0x5865f2,
        "description": "Your NitroSniper webhook is configured correctly.",
        "timestamp": now(),
        "footer": { "text": "NitroSniper" },
    })
}

// Names go in as they are. The original means to escape their markdown, but its pattern matches no name anybody has.
fn claim_embed(claimed: bool, code: &str, found: &Found, kind: Option<String>) -> Value {
    let (title, color) = if claimed { ("Yay! Claimed a Nitro!", 0x43b581) } else { ("Failed to claim nitro", 0xf04747) };
    let field = |name: &str, value: String, inline: bool| json!({ "name": name, "value": value, "inline": inline });
    let person = |name: &str, id: &Option<String>| match id {
        Some(id) => format!("[{name}](https://discord.com/users/{id})"),
        None => name.to_owned(),
    };
    let account = person(found.account.as_deref().unwrap_or("Unknown account"), &found.account_id);
    let server = found.guild.as_ref().or(found.guild_id.as_ref()).map_or("Direct message", String::as_str);
    let channel = match (&found.channel, &found.channel_id) {
        (Some(name), _) if name.starts_with('#') => name.clone(),
        (Some(name), _) => format!("#{name}"),
        (None, Some(id)) => id.clone(),
        (None, None) => "Unknown channel".to_owned(),
    };
    let message = match (&found.channel_id, &found.message_id) {
        (Some(channel), Some(message)) => {
            let guild = found.guild_id.as_deref().unwrap_or("@me");
            format!("[Open original message](https://discord.com/channels/{guild}/{channel}/{message})")
        }
        _ => "Unavailable for Nighty alt detections.".to_owned(),
    };
    let mut fields = Vec::new();
    fields.extend(kind.filter(|kind| !kind.is_empty()).map(|kind| field("Gift Type:", kind, false)));
    fields.push(field("Detected account:", format!("{account}\nCurrent Discord client"), true));
    fields.push(field("Server:", server.to_owned(), true));
    fields.push(field("Channel:", channel, true));
    let sender = found.author.as_ref().or(found.author_id.as_ref()).filter(|name| !name.is_empty());
    fields.extend(sender.map(|name| field("Sender:", person(name, &found.author_id), false)));
    fields.push(field("Jump to message:", message, false));
    fields.push(field("Claim link:", format!("[Open Nitro gift](https://discord.gift/{code})"), false));
    let mut embed = json!({ "title": title, "color": color, "fields": fields, "timestamp": now(), "footer": { "text": "NitroSniper" } });
    if let Some(name) = found.author.as_ref().filter(|name| !name.is_empty()) {
        embed["author"] = json!({ "name": name });
        if let Some(icon) = &found.author_avatar {
            embed["author"]["icon_url"] = json!(icon);
        }
    }
    embed
}

/// The address to post to. What a webhook is told goes to Discord and nowhere else.
fn webhook_address(url: &str) -> Result<String, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("Webhook URL is empty.".into());
    }
    let url = url.split('#').next().unwrap_or_default();
    let uri = url.parse::<ureq::http::Uri>().map_err(|_| "Webhook URL is invalid.")?;
    let host = uri.authority().map(|host| host.as_str().to_ascii_lowercase()).unwrap_or_default();
    let discord = ["discord.com", "discordapp.com"].iter().any(|own| host == *own || host == format!("ptb.{own}") || host == format!("canary.{own}"));
    let path = uri.path().strip_prefix("/api/").unwrap_or_default();
    let path = path.strip_prefix('v').and_then(|rest| rest.split_once('/')).filter(|(version, _)| version.parse::<u8>().is_ok()).map_or(path, |(_, rest)| rest);
    if uri.scheme_str() != Some("https") || !discord || !path.starts_with("webhooks/") {
        return Err("Webhook URL must be a Discord webhook.".into());
    }
    let query = uri.query().unwrap_or_default().split('&').filter(|part| !part.is_empty() && part.split('=').next() != Some("wait"));
    let query: Vec<_> = query.chain(["wait=true"]).collect();
    Ok(format!("https://{host}{}?{}", uri.path(), query.join("&")))
}

fn send_webhook(url: &str, payload: &Value, done: impl FnOnce(Result<(), String>) + Send + 'static) {
    let address = match webhook_address(url) {
        Ok(address) => address,
        Err(error) => return done(Err(error)),
    };
    rest::external(&json!({ "method": "POST", "path": address, "body": payload }), move |result| {
        done(match result {
            Ok(response) if (200..300).contains(&response.status) => Ok(()),
            Ok(response) => Err(webhook_error(&response.status.to_string(), &response.text)),
            Err(error) => Err(webhook_error("-1", &error)),
        });
    });
}

fn webhook_error(status: &str, data: &str) -> String {
    let failed = format!("Webhook request failed with status {status}");
    if data.is_empty() {
        return format!("{failed}.");
    }
    let Some(body) = serde_json::from_str::<Value>(data).ok().filter(|body| !body.is_null()) else {
        return format!("{failed}: {data}");
    };
    let errors = Some(&body["errors"]).filter(|errors| !errors.is_null()).map(Value::to_string);
    let detail: Vec<_> = owned(&body["message"]).into_iter().chain(errors).filter(|part| !part.is_empty()).collect();
    if detail.is_empty() { format!("{failed}.") } else { format!("{failed}: {}", detail.join(" ")) }
}

// ---- Nighty, a separate program that writes the gifts its own accounts see into a file

fn nighty_log() -> Option<PathBuf> {
    // The tests stay out of the real one.
    let data = if cfg!(test) { crate::home() } else { PathBuf::from(std::env::var_os("APPDATA")?) };
    Some(data.join("Nighty Selfbot").join("data").join("scripts").join("logs").join("nitro_sniper.log"))
}

struct Tail {
    path: PathBuf,
    offset: u64,
    pending: String,
}

impl Tail {
    /// Starts at the end: what was found earlier is old.
    fn open(path: PathBuf) -> std::io::Result<Tail> {
        let offset = std::fs::File::open(&path)?.metadata()?.len();
        Ok(Tail { path, offset, pending: String::new() })
    }

    fn codes(&mut self) -> Vec<String> {
        self.read().unwrap_or_else(|_| {
            self.offset = 0;
            self.pending.clear();
            Vec::new()
        })
    }

    fn read(&mut self) -> std::io::Result<Vec<String>> {
        let mut file = std::fs::File::open(&self.path)?;
        let size = file.metadata()?.len();
        if size < self.offset {
            self.offset = 0;
            self.pending.clear();
        }
        if size == self.offset {
            return Ok(Vec::new());
        }
        let from = self.offset.max(size.saturating_sub(LARGEST_READ));
        if from > self.offset {
            self.pending.clear();
        }
        let mut data = Vec::new();
        file.seek(SeekFrom::Start(from))?;
        file.take(size - from).read_to_end(&mut data)?;
        self.offset = size;
        self.pending.push_str(&String::from_utf8_lossy(&data));
        let Some((lines, rest)) = self.pending.rsplit_once('\n') else { return Ok(Vec::new()) };
        let codes = lines.split('\n').filter_map(|line| nighty_code(line.strip_suffix('\r').unwrap_or(line))).map(str::to_owned).collect();
        self.pending = rest.to_owned();
        Ok(codes)
    }
}

/// The code in `[GIFT DETECTED] Account: … | Code: … | Server: … | Channel: … | Author: …`. The parts may hold a `|` too.
fn nighty_code(line: &str) -> Option<&str> {
    // JavaScript counts in UTF-16 units, and its `.` stops at the end of a line.
    let fits = |text: &str, most: usize| !text.is_empty() && !text.contains(['\n', '\r', '\u{2028}', '\u{2029}']) && text.encode_utf16().count() <= most;
    let parts = |text: &'static str, most: usize| move |line| split_at_each(line, text).filter(move |(part, _)| fits(part, most));
    let space = |c: char| c == '\u{feff}' || c.is_whitespace() && c != '\u{85}';
    let author = |text: &str| {
        let name = text.trim_end_matches(space);
        if name.is_empty() { text.chars().next().is_some_and(|first| fits(first.encode_utf8(&mut [0; 4]), 1)) } else { fits(name, 100) }
    };
    split_at_each(line, "[GIFT DETECTED] Account: ").map(|(_, rest)| rest).flat_map(parts(" | Code: ", 100)).find_map(|(_, rest)| {
        let code = code_at(rest);
        let rest = rest[code.len()..].strip_prefix(" | Server: ").filter(|_| (16..=24).contains(&code.len()))?;
        parts(" | Channel: ", 500)(rest).flat_map(|(_, rest)| parts(" | Author: ", 200)(rest)).any(|(_, rest)| author(rest)).then_some(code)
    })
}

fn split_at_each<'a>(text: &'a str, between: &'static str) -> impl Iterator<Item = (&'a str, &'a str)> {
    text.match_indices(between).map(move |(at, _)| (&text[..at], &text[at + between.len()..]))
}

fn listen_for_nighty(run: u64) {
    let Some(path) = nighty_log() else { return log("Nighty's data folder could not be found.") };
    let Ok(mut tail) = Tail::open(path) else { return log("Nighty's Nitro Sniper log could not be opened.") };
    loop {
        std::thread::sleep(Duration::from_millis(100));
        if sniper().run != run {
            return;
        }
        for code in tail.codes() {
            enqueue(&code, None);
        }
    }
}

// ---- On and off

fn reset(listener: Option<u64>) -> u64 {
    let mut sniper = sniper();
    let old = std::mem::take(&mut *sniper);
    sniper.run = old.run + 1;
    sniper.last_id = old.last_id;
    sniper.started = jiff::Timestamp::now().as_millisecond();
    sniper.listener = listener;
    let run = sniper.run;
    drop(sniper);
    if let Some(listener) = old.listener {
        gateway::remove(listener);
    }
    run
}

fn start(_: &Value) -> Result<Value, String> {
    let run = reset(Some(gateway::after(gateway::Owner::new(), "MESSAGE_CREATE", |_, data| on_message(data))));
    std::thread::Builder::new().name("equicord-nitro-sniper".into()).spawn(move || listen_for_nighty(run)).map_err(|err| err.to_string())?;
    Ok(true.into())
}

fn stop(_: &Value) -> Result<Value, String> {
    reset(None);
    Ok(true.into())
}

/// `nitroSniperTestWebhook(url)`: a job that ends once the webhook has answered.
fn test_webhook(args: &Value) -> Result<Value, String> {
    let url = args[0].as_str().unwrap_or_default().to_owned();
    super::illegalcord::spawn(move || {
        let (answer, answered) = std::sync::mpsc::channel();
        send_webhook(&url, &payload(test_embed()), move |sent| drop(answer.send(sent)));
        answered.recv().map_err(|_| "Failed to send test webhook.".to_owned())??;
        Ok(true.into())
    })
}

pub fn register() {
    use super::natives::register;

    register("nitroSniperStart", start);
    register("nitroSniperStop", stop);
    register("nitroSniperTestWebhook", test_webhook);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use super::*;
    use crate::api::settings_model::tests::Home;

    const HOOK: &str = "https://discord.com/api/webhooks/1/made-up";
    const CODES: [&str; 4] = ["AAAAAAAAAAAAAAAA", "BBBBBBBBBBBBBBBB", "CCCCCCCCCCCCCCCC", "DDDDDDDDDDDDDDDD"];

    type Asked = Arc<Mutex<Vec<Value>>>;
    /// A redeem that is answered later, as Discord does.
    type Held = Arc<Mutex<Vec<Claim>>>;

    fn answer(status: u16, body: Value) -> Result<Response, String> {
        Ok(Response { status, headers: BTreeMap::new(), text: body.to_string(), bytes: Vec::new() })
    }

    /// A Discord that answers with `reply` and never gets a real request, with the plugin started.
    struct Rig {
        asked: Asked,
        _home: Home,
    }

    impl Rig {
        fn new(mut reply: impl FnMut(&str, &str) -> Result<Response, String> + Send + 'static) -> Rig {
            let home = Home::new("nitro-sniper");
            settings_model::tests::swap_store(&mut BTreeMap::new());
            state::reset();
            state::ingest("READY", r#"{"user":{"id":"100000000000000001","username":"me","global_name":"Me"},"guilds":[{"id":"200000000000000001","name":"Server","channels":[{"id":"300000000000000001","type":0,"name":"general"}]}],"private_channels":[{"id":"300000000000000003","type":1,"recipient_ids":["100000000000000002"]}]}"#);
            let asked = Asked::default();
            let list = asked.clone();
            rest::set_test_mock(Some(move |request: &Value| {
                list.lock().unwrap().push(request.clone());
                reply(request["method"].as_str().unwrap(), request["path"].as_str().unwrap())
            }));
            start(&Value::Null).unwrap();
            Rig { asked, _home: home }
        }

        fn paths(&self) -> Vec<String> {
            self.asked.lock().unwrap().iter().map(|request| format!("{} {}", request["method"].as_str().unwrap(), request["path"].as_str().unwrap())).collect()
        }

        fn posted(&self) -> Vec<Value> {
            self.asked.lock().unwrap().iter().filter(|request| request["path"].as_str().unwrap().starts_with("https:")).cloned().collect()
        }
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            stop(&Value::Null).unwrap();
            rest::clear_test_mock();
            state::reset();
            settings_model::tests::swap_store(&mut BTreeMap::new());
        }
    }

    fn message(content: &str) -> Value {
        json!({
            "id": "400000000000000001", "channel_id": "300000000000000001", "guild_id": "200000000000000001", "content": content,
            "timestamp": "2999-01-01T00:00:00.000000+00:00", "author": { "id": "100000000000000002", "username": "ann", "global_name": "Ann", "avatar": "abc" },
        })
    }

    /// Through the gateway, as Phoenix hands it over.
    fn receive(message: &Value) {
        let frame = json!({ "op": 0, "s": 1, "t": "MESSAGE_CREATE", "d": message }).to_string();
        gateway::inbound(frame.as_bytes()).expect("nobody listens").finish();
    }

    fn redeem(code: &str) -> String {
        format!("POST /entitlements/gift-codes/{code}/redeem")
    }

    /// Puts codes in line as if the first one's answer were still on its way.
    fn line_up(codes: &[&str]) -> Held {
        let mut sniper = sniper();
        for code in codes {
            sniper.last_id += 1;
            let claim = Claim { id: sniper.last_id, code: (*code).to_owned(), found: None };
            sniper.seen.insert(claim.code.clone());
            sniper.queue.push_back(claim);
        }
        Arc::new(Mutex::new(sniper.queue.iter().cloned().collect()))
    }

    #[test]
    fn only_gift_links_are_codes() {
        let (short, least, most, long) = ("a".repeat(15), "b".repeat(16), "c".repeat(24), "d".repeat(25));
        for (text, wanted) in [
            (format!("discord.gift/{least}"), vec![least.as_str()]),
            (format!("https://discord.com/gifts/{most}!"), vec![&most]),
            (format!("<https://discord.com/gift/{most}>"), vec![&most]),
            (format!("discord.gift/{short} discord.gift/{long}"), vec![]),
            (format!("Discord.gift/{least} discordapp.com/gifts/{least} discord.gift/ {least} discord.gg/{least}"), vec![]),
            (format!("discord.gift/{least}\ndiscord.gift/{most}?x discord.gift/{least}"), vec![&least, &most, &least]),
            // The code takes the start of the next link with it.
            (format!("discord.gift/{least}discord.gift/{most}"), vec!["bbbbbbbbbbbbbbbbdiscord"]),
            (format!("discord.gift/{least}\u{e9}"), vec![&least]),
        ] {
            assert_eq!(gift_codes(&text), wanted, "{text}");
        }
    }

    #[test]
    fn a_link_is_redeemed_once() {
        let rig = Rig::new(|_, _| answer(200, json!({})));
        receive(&message(&format!("discord.gift/{0} discord.gift/{1} discord.gift/{0}", CODES[0], CODES[1])));
        receive(&message(&format!("again: discord.com/gifts/{}", CODES[1])));
        receive(&message("nothing here, not even on discord.com"));
        assert_eq!(rig.paths(), [redeem(CODES[0]), redeem(CODES[1])]);
        assert_eq!(rig.asked.lock().unwrap()[0]["body"], json!({}));
    }

    #[test]
    fn old_messages_and_own_ones_if_wanted_are_left_alone() {
        let rig = Rig::new(|_, _| answer(200, json!({})));
        let mut old = message(&format!("discord.gift/{}", CODES[0]));
        old["timestamp"] = json!("2020-01-01T00:00:00.000000+00:00");
        receive(&old);
        assert!(rig.paths().is_empty());
        let mut own = message(&format!("discord.gift/{}", CODES[1]));
        own["author"]["id"] = json!("100000000000000001");
        settings_model::set(IGNORE_OWN, true);
        receive(&own);
        assert!(rig.paths().is_empty());
        // By default they are redeemed too, as in the original.
        settings_model::remove(IGNORE_OWN);
        receive(&own);
        assert_eq!(rig.paths(), [redeem(CODES[1])]);
    }

    #[test]
    fn nothing_is_redeemed_once_it_is_off() {
        let rig = Rig::new(|_, _| answer(200, json!({})));
        let waiting = line_up(&CODES[..2]);
        stop(&Value::Null).unwrap();
        // The answer to a claim from before says nothing about the line it left.
        redeemed(waiting.lock().unwrap()[0].clone(), answer(200, json!({})));
        let frame = json!({ "op": 0, "s": 1, "t": "MESSAGE_CREATE", "d": message(&format!("discord.gift/{}", CODES[2])) }).to_string();
        if let Some(dispatch) = gateway::inbound(frame.as_bytes()) {
            dispatch.finish();
        }
        assert!(rig.paths().is_empty(), "{:?}", rig.paths());
    }

    #[test]
    fn a_waiting_code_that_is_gone_is_skipped() {
        for (pre_check, wanted) in [(true, vec![redeem(CODES[3])]), (false, CODES[1..].iter().map(|code| redeem(code)).collect())] {
            let rig = Rig::new(|method, path| match method {
                "GET" if path.contains(CODES[1]) => answer(404, json!({ "code": 10038, "message": "Unknown Gift Code" })),
                "GET" if path.contains(CODES[2]) => answer(200, json!({ "uses": 1, "max_uses": 1, "redeemed": false })),
                "GET" => answer(200, json!({ "uses": 0, "max_uses": 1, "redeemed": false })),
                _ => answer(200, json!({})),
            });
            settings_model::set(PRE_CHECK, pre_check);
            let first = line_up(&CODES[..1]).lock().unwrap()[0].clone();
            receive(&message(&CODES[1..].iter().map(|code| format!("discord.gift/{code} ")).collect::<String>()));
            let looked_up = rig.paths();
            assert!(looked_up.iter().all(|path| path.starts_with("GET ")) && looked_up.len() == if pre_check { 3 } else { 0 }, "{looked_up:?}");
            redeemed(first, answer(400, json!({})));
            assert_eq!(rig.paths()[looked_up.len()..], wanted);
        }
    }

    #[test]
    fn a_captcha_is_never_answered_and_the_next_code_goes_on() {
        let captcha = json!({ "captcha_key": ["captcha-required"], "captcha_sitekey": "made-up", "captcha_service": "hcaptcha" });
        let rig = Rig::new(move |_, path| if path.contains(CODES[0]) { answer(400, captcha.clone()) } else { answer(200, json!({})) });
        receive(&message(&format!("discord.gift/{} discord.gift/{}", CODES[0], CODES[1])));
        receive(&message(&format!("discord.gift/{}", CODES[0])));
        // One try, with nothing about a CAPTCHA in it, and no second one.
        assert_eq!(rig.paths(), [redeem(CODES[0]), redeem(CODES[1])]);
        assert!(rig.asked.lock().unwrap().iter().all(|request| request["body"] == json!({}) && request["headers"].is_null()));
        assert!(!asks_captcha(&answer(400, json!({ "message": "Unknown Gift Code" })).unwrap()));
        let bare = Response { status: 400, headers: BTreeMap::new(), text: String::new(), bytes: Vec::new() };
        assert!(asks_captcha(&bare));
    }

    #[test]
    fn the_webhook_hears_what_the_original_told_it() {
        let rig = Rig::new(|method, path| match (method, path) {
            ("GET", _) => answer(200, json!({ "subscription_plan": { "name": "Nitro Monthly" }, "store_listing": { "sku": { "name": "Nitro" } } })),
            ("POST", path) if path.contains(CODES[1]) => answer(400, json!({ "message": "This gift has been redeemed already.", "code": 50050 })),
            _ => answer(200, json!({})),
        });
        settings_model::put(WEBHOOK_URL, json!(format!(" {HOOK}?thread_id=5&wait=false ")));
        receive(&message(&format!("discord.gift/{}", CODES[0])));
        let mut direct = message(&format!("discord.gift/{}", CODES[1]));
        direct["channel_id"] = json!("300000000000000003");
        direct["author"] = json!({ "id": "100000000000000002", "username": "ann" });
        direct.as_object_mut().unwrap().remove("guild_id");
        receive(&direct);
        let look_up = |code: &str| format!("GET /entitlements/gift-codes/{code}?with_application=false&with_subscription_plan=true");
        let post = format!("POST {HOOK}?thread_id=5&wait=true");
        assert_eq!(rig.paths(), [redeem(CODES[0]), look_up(CODES[0]), post.clone(), redeem(CODES[1]), look_up(CODES[1]), post]);
        let mut posted: Vec<Value> = rig.posted().iter().map(|request| request["body"].clone()).collect();
        for body in &mut posted {
            let time = body["embeds"][0].as_object_mut().unwrap().remove("timestamp").unwrap();
            let time = time.as_str().unwrap();
            assert!(time.len() == 24 && time.ends_with('Z') && time.parse::<jiff::Timestamp>().is_ok(), "{time}");
        }
        let account = "[Me](https://discord.com/users/100000000000000001)\nCurrent Discord client";
        assert_eq!(posted[0], json!({
            "username": "NitroSniper", "allowed_mentions": { "parse": [] },
            "embeds": [{
                "title": "Yay! Claimed a Nitro!", "color": 0x43b581, "footer": { "text": "NitroSniper" },
                "author": { "name": "Ann", "icon_url": "https://cdn.discordapp.com/avatars/100000000000000002/abc.png?size=128" },
                "fields": [
                    { "name": "Gift Type:", "value": "Nitro Monthly", "inline": false },
                    { "name": "Detected account:", "value": account, "inline": true },
                    { "name": "Server:", "value": "Server", "inline": true },
                    { "name": "Channel:", "value": "#general", "inline": true },
                    { "name": "Sender:", "value": "[Ann](https://discord.com/users/100000000000000002)", "inline": false },
                    { "name": "Jump to message:", "value": "[Open original message](https://discord.com/channels/200000000000000001/300000000000000001/400000000000000001)", "inline": false },
                    { "name": "Claim link:", "value": "[Open Nitro gift](https://discord.gift/AAAAAAAAAAAAAAAA)", "inline": false },
                ],
            }],
        }));
        let failed = &posted[1]["embeds"][0];
        assert_eq!((&failed["title"], &failed["color"]), (&json!("Failed to claim nitro"), &json!(0xf04747)));
        assert_eq!(failed["author"], json!({ "name": "ann", "icon_url": "https://cdn.discordapp.com/embed/avatars/0.png" }));
        assert_eq!(failed["fields"][2]["value"], "Direct message");
        assert_eq!(failed["fields"][3]["value"], "300000000000000003");
        assert_eq!(failed["fields"][5]["value"], "[Open original message](https://discord.com/channels/@me/300000000000000003/400000000000000001)");
    }

    #[test]
    fn only_discord_gets_the_webhook() {
        for good in [HOOK, "https://ptb.discord.com/api/v10/webhooks/1/x", "https://discordapp.com/api/webhooks/1/x#y"] {
            assert!(webhook_address(good).unwrap().ends_with("?wait=true"), "{good}");
        }
        for bad in ["http://discord.com/api/webhooks/1/x", "https://discord.com.example.com/api/webhooks/1/x", "https://a@discord.com/api/webhooks/1/x", "https://example.com/api/webhooks/1/x", "https://discord.com/api/users/@me"] {
            assert_eq!(webhook_address(bad).unwrap_err(), "Webhook URL must be a Discord webhook.", "{bad}");
        }
        assert_eq!(webhook_address("  ").unwrap_err(), "Webhook URL is empty.");
        assert_eq!(webhook_address("not a link").unwrap_err(), "Webhook URL is invalid.");
    }

    #[test]
    fn errors_read_as_in_the_original() {
        for (status, body, wanted) in [
            (400, json!({ "message": "Unknown Gift Code" }), "Discord returned status 400: Unknown Gift Code."),
            (429, json!({ "message": "Slow down!" }), "Discord returned status 429: Slow down!"),
            (500, json!(null), "Discord returned status 500."),
        ] {
            assert_eq!(refusal(answer(status, body)).unwrap(), wanted);
        }
        assert!(refusal(answer(204, json!(null))).is_none());
        for (data, wanted) in [
            ("", "Webhook request failed with status 404."),
            ("{}", "Webhook request failed with status 404."),
            ("gone", "Webhook request failed with status 404: gone"),
            (r#"{"message":"Unknown Webhook","code":10015}"#, "Webhook request failed with status 404: Unknown Webhook"),
            (r#"{"message":"Bad","errors":{"embeds":["0"]}}"#, r#"Webhook request failed with status 404: Bad {"embeds":["0"]}"#),
        ] {
            assert_eq!(webhook_error("404", data), wanted);
        }
    }

    #[test]
    fn nighty_lines_are_read_as_they_are_written() {
        let line = |code: &str| format!("12:00 [GIFT DETECTED] Account: Ann | Code: {code} | Server: a | b | Channel: general | Author: Ben  ");
        assert_eq!(nighty_code(&line(CODES[0])), Some(CODES[0]));
        assert_eq!(nighty_code(&line("short")), None);
        assert_eq!(nighty_code(&line(&"x".repeat(25))), None);
        assert_eq!(nighty_code(&format!("[GIFT DETECTED] Account: {} | Code: {} | Server: a | Channel: b | Author: c", "n".repeat(101), CODES[0])), None);
        let home = Home::new("nitro-sniper-nighty");
        std::fs::create_dir_all(&*home).unwrap();
        let path = home.join("nitro_sniper.log");
        let write = |text: &str| {
            use std::io::Write;
            std::fs::OpenOptions::new().append(true).create(true).open(&path).unwrap().write_all(text.as_bytes()).unwrap();
        };
        write(&format!("{}\n", line(CODES[0])));
        let mut tail = Tail::open(path.clone()).unwrap();
        assert!(tail.codes().is_empty(), "what is older than the start is old");
        let (half, rest) = (line(CODES[1]), format!("{}\n", line(CODES[2])));
        write(&half[..40]);
        assert!(tail.codes().is_empty());
        write(&format!("{}\r\n{rest}", &half[40..]));
        assert_eq!(tail.codes(), [CODES[1], CODES[2]]);
        // A new, shorter file is read from its start.
        std::fs::write(&path, format!("{}\n", line(CODES[3]))).unwrap();
        assert_eq!(tail.codes(), [CODES[3]]);
    }

    #[test]
    fn nightys_finds_are_redeemed_without_a_webhook() {
        let rig = Rig::new(|_, _| answer(200, json!({})));
        settings_model::put(WEBHOOK_URL, json!(HOOK));
        enqueue(CODES[0], None);
        assert_eq!(rig.paths(), [redeem(CODES[0])]);
    }
}
