//! Features that are one page, one command or one change to a request.

use command_core::{allowed::{self, Overwrite}, proto, reading, text as words};

use crate::{
    catalog::F,
    live, net,
    menus::{Done, sure},
    pages::{self, Act, Item},
    state::{self, id, list, me, on, shown, text, with, word},
    sunbird::plugin::{discord_write::WriteMethod, entities::Message, host, json::Value, ui},
};

fn fetch_channel(path: &str) -> Option<u64> {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    if query.split('&').any(|pair| matches!(pair.split('=').next(), Some("before" | "after" | "around"))) {
        return None;
    }
    path.strip_prefix("/channels/")?.strip_suffix("/messages")?.parse().ok()
}

pub fn fetch_start(path: &str) {
    let Some(channel) = fetch_channel(path) else { return };
    let now = host::now();
    with(|state| {
        state.fetch_started.retain(|_, start| now.saturating_sub(*start) < 60_000);
        state.fetch_started.entry(channel).or_insert(now);
    });
}

pub fn fetch_end(path: &str, status: u16) {
    let Some(channel) = fetch_channel(path) else { return };
    let elapsed = with(|state| state.fetch_started.remove(&channel)).map(|start| host::now().saturating_sub(start));
    if let Some(ms) = elapsed.filter(|ms| *ms < 60_000 && (200..300).contains(&status)) {
        with(|state| {
            if state.fetch_times.len() >= 512 && !state.fetch_times.contains_key(&channel) {
                state.fetch_times.pop_first();
            }
            state.fetch_times.insert(channel, ms);
        });
        state::redraw(F::MessageFetchTimer, Some(channel));
    }
}

pub fn fetch_label(ms: u64) -> String {
    if state::flag(F::MessageFetchTimer, "showMs") {
        format!("{ms}ms")
    } else {
        format!("{}s", ms.saturating_add(500) / 1000)
    }
}

// Messages.

/// WhoReacted: everyone who left each reaction.
pub async fn reacted(channel: u64, at: u64, message: &Message) -> Done {
    let reactions = list(&message.json(), "reactions");
    let limit = state::number(F::WhoReacted, "reactionLimit").clamp(1.0, 10.0) as usize;
    if reactions.len() > limit { return Err(format!("This message exceeds your {limit}-reaction limit")) }
    let reactor_limit = state::number(F::WhoReacted, "reactorLimit").max(0.0) as u64;
    let mut items = vec![Item::Line("First 100 users per reaction type. Native avatar rows and read-only channel filtering are unavailable.".into())];
    for reaction in reactions {
        let Some(emoji) = reaction.get("emoji") else { continue };
        let name = word(&emoji, "name").unwrap_or_default();
        let key = id(&emoji, "id").map_or_else(|| name.clone(), |id| format!("{name}:{id}"));
        let details = reaction.get("count_details");
        let burst = details.as_ref().and_then(|details| id(details, "burst")).unwrap_or(0);
        let normal = details.as_ref().and_then(|details| id(details, "normal")).unwrap_or_else(|| id(&reaction, "count").unwrap_or(0).saturating_sub(burst));
        for (kind, count, label) in [(0, normal, "Regular"), (1, burst, "Super")] {
            if count == 0 { continue }
            items.push(Item::Heading(format!("{name}  {count} · {label}")));
            if reactor_limit != 0 && count > reactor_limit {
                items.push(Item::Line("Hidden by your reactor limit".into())); continue;
            }
            match net::read(&format!("/channels/{channel}/messages/{at}/reactions/{}?limit=100&type={kind}", words::encode(&key))).await {
                Ok(data) => {
                    for user in data.items() {
                        if let Some(name) = shown(&user) {
                            let buttons = id(&user, "id").map(|id| vec![("Copy ID", Act::Copy(id.to_string()))]).unwrap_or_default();
                            items.push(Item::Row(name, buttons));
                        }
                    }
                }
                Err(why) => items.push(Item::Line(format!("Users unavailable: {why}"))),
            }
            host::sleep(300).await;
        }
    }
    pages::open("Who Reacted", items);
    Ok(())
}

/// ImageFilename: the names of a message's pictures.
pub fn file_names(message: &Message) -> Option<String> {
    let full = state::flag(F::ImageFilename, "showFullUrl");
    let mut names = Vec::new();
    let mut add = |title: Option<String>| { if let Some(title) = title && !names.contains(&title) { names.push(title); } };
    for file in list(&message.json(), "attachments") {
        let title = word(&file, "url").and_then(|url| command_core::files::image_title(&url, full));
        let title = title.or_else(|| {
            if word(&file, "content_type").is_some_and(|kind| kind.starts_with("image/")) { word(&file, "filename") } else { None }
        });
        add(title);
    }
    for embed in list(&message.json(), "embeds") {
        if word(&embed, "type").is_some_and(|kind| kind == "image" || kind == "gifv") {
            add(word(&embed, "url").and_then(|url| command_core::files::image_title(&url, full)));
        }
        for field in ["image", "thumbnail"] {
            add(embed.get(field).and_then(|image| word(&image, "url")).and_then(|url| command_core::files::image_title(&url, full)));
        }
    }
    if names.is_empty() { None } else { Some(names.join(", ")) }
}

/// BetterPollDetails: each answer's loaded votes and share. An absent tally is unknown, not zero.
pub fn poll(message: &Message) -> Option<String> {
    let poll = message.json().get("poll")?;
    let answers = list(&poll, "answers");
    if answers.is_empty() { return None }
    let Some(results) = poll.get("results") else { return Some("Poll results are not loaded yet".into()) };
    let counts = list(&results, "answer_counts");
    let votes = |answer: u64| counts.iter().find(|count| id(count, "id") == Some(answer)).and_then(|count| id(count, "count")).unwrap_or(0);
    let all: u128 = answers.iter().filter_map(|answer| id(answer, "answer_id")).map(|answer| u128::from(votes(answer))).sum();
    let lines: Vec<String> = answers.iter().filter_map(|answer| {
        let count = votes(id(answer, "answer_id")?);
        let name = answer.get("poll_media").and_then(|media| word(&media, "text").or_else(|| media.get("emoji").and_then(|emoji| word(&emoji, "name")))).unwrap_or_else(|| "?".to_owned());
        Some(format!("{name}: {count} ({}%)", reading::vote_share(count, all)))
    }).collect();
    if lines.is_empty() { None } else { Some(format!("{} · {all} votes", lines.join(", "))) }
}

// Servers and channels.

/// FastDeleteChannels.
pub async fn delete_channel(channel: u64) -> Done {
    let name = state::channel(channel).await.0;
    if !sure("Delete Channel", &format!("Delete {name} and everything in it? This can't be undone."), "Delete").await {
        return Ok(());
    }
    net::write(WriteMethod::Delete, format!("/channels/{channel}"), None).await?;
    ui::toast(&format!("Deleted {name}"));
    Ok(())
}

fn bits(value: &Value, key: &str) -> u64 {
    // Discord writes permissions as text.
    id(value, key).unwrap_or(0)
}

fn overwrites(channel: &Value) -> Vec<Overwrite> {
    list(channel, "permission_overwrites").iter().filter_map(|over| Some(Overwrite { id: id(over, "id")?, allow: bits(over, "allow"), deny: bits(over, "deny") })).collect()
}

/// ShowHiddenChannels: the channels of `guild` that are listed but closed to you.
pub async fn hidden(guild: u64) -> Done {
    let me = me();
    let server = net::read(&format!("/guilds/{guild}")).await?;
    if id(&server, "owner_id") == Some(me) {
        return Err("It's your server, so nothing is hidden from you".to_owned());
    }
    let mine = net::column(&format!("SELECT CAST(v AS TEXT) FROM members WHERE k = '{guild:020}:{me:020}'"), &[]).await?;
    let mine = mine.first().and_then(|row| Value::parse(row)).ok_or("Discord hasn't loaded your roles there yet. Open the server first")?;
    let mine: Vec<u64> = list(&mine, "roles").iter().filter_map(Value::unsigned).collect();
    let listed = net::read(&format!("/guilds/{guild}/roles")).await?.items();
    let roles: Vec<(u64, u64)> = listed.iter().filter_map(|role| Some((id(role, "id")?, bits(role, "permissions")))).collect();
    let mut channels = net::read(&format!("/guilds/{guild}/channels")).await?.items();
    channels.retain(|channel| id(channel, "type") != Some(4) && !allowed::sees(guild, me, &mine, &roles, &overwrites(channel)));
    channels.sort_by_key(|channel| id(channel, "position").unwrap_or(0));
    if channels.is_empty() {
        return Err("No channel there is hidden from you".to_owned());
    }
    let mut items = vec![Item::Line("You can't read these. Discord only tells their names, topics and who may enter.".to_owned())];
    for channel in &channels {
        let sign = match id(channel, "type") { Some(2 | 13) => "🔊", _ => "#" };
        let open = allowed::lets_in(&overwrites(channel));
        let named: Vec<String> = listed.iter().filter(|role| id(role, "id").is_some_and(|id| open.contains(&id))).filter_map(|role| word(role, "name")).collect();
        let topic = word(channel, "topic").filter(|topic| !topic.is_empty()).map(|topic| format!(": {}", state::short(&topic, 200))).unwrap_or_default();
        let active = id(channel, "last_message_id").map(|last| format!(", last used {} ago", reading::lasting(host::now().saturating_sub(reading::made(last)) / 1000))).unwrap_or_default();
        items.push(Item::Heading(format!("{sign}{}", word(channel, "name").unwrap_or_default())));
        items.push(Item::Line(format!("{} people or roles let in{}{active}{topic}", open.len(), if named.is_empty() { String::new() } else { format!(" ({})", named.join(", ")) })));
    }
    pages::open("Hidden Channels", items);
    Ok(())
}

/// The parts of `from` named by `keys`, as JSON, leaving out what isn't set.
fn same(from: &Value, keys: &[&str]) -> Vec<String> {
    keys.iter().filter_map(|key| from.get(key).map(|value| (key, value.to_text()))).filter(|(_, text)| text != "null").map(|(key, text)| format!("\"{key}\":{text}")).collect()
}

/// ServerCloner: a new server of your own with the roles, channels and permissions of `guild`.
pub async fn clone_server(guild: u64) -> Done {
    let server = net::read(&format!("/guilds/{guild}")).await?;
    let name = word(&server, "name").unwrap_or_default();
    let mut roles = net::read(&format!("/guilds/{guild}/roles")).await?.items();
    // Roles of bots can't be made, and everyone's has to come first.
    roles.retain(|role| role.get("managed").and_then(|managed| managed.boolean()) != Some(true));
    roles.sort_by_key(|role| (id(role, "id") != Some(guild), id(role, "position").unwrap_or(0)));
    let mut channels = net::read(&format!("/guilds/{guild}/channels")).await?.items();
    channels.sort_by_key(|channel| (id(channel, "type") != Some(4), id(channel, "position").unwrap_or(0)));
    if !sure("Copy Server", &format!("This makes a new server called {name} with {} roles and {} channels. Members, messages, emojis and bots aren't copied.", roles.len() - 1, channels.len()), "Copy").await {
        return Ok(());
    }
    let known: Vec<u64> = roles.iter().filter_map(|role| id(role, "id")).collect();
    let made: Vec<String> = roles.iter().map(|role| format!("{{{}}}", same(role, &["id", "name", "color", "hoist", "mentionable", "permissions"]).join(","))).collect();
    let rooms: Vec<String> = channels.iter().filter_map(|channel| {
        // A new server has no community, so its special channels become plain ones.
        let kind = match id(channel, "type")? { 0 | 5 | 15 | 16 => 0, 2 | 13 => 2, 4 => 4, _ => return None };
        let mut parts = same(channel, &["id", "name", "topic", "nsfw", "bitrate", "user_limit", "rate_limit_per_user", "parent_id", "position"]);
        parts.push(format!("\"type\":{kind}"));
        let rules: Vec<String> = list(channel, "permission_overwrites").iter().filter(|over| id(over, "id").is_some_and(|id| known.contains(&id))).map(Value::to_text).collect();
        parts.push(format!("\"permission_overwrites\":[{}]", rules.join(",")));
        Some(format!("{{{}}}", parts.join(",")))
    }).collect();
    let mut parts = same(&server, &["verification_level", "default_message_notifications", "explicit_content_filter", "system_channel_id", "afk_channel_id", "afk_timeout"]);
    parts.push(format!("\"name\":{}", state::quoted(&name)));
    if let Some(hash) = word(&server, "icon")
        && let Ok(icon) = net::download(&format!("https://cdn.discordapp.com/icons/{guild}/{hash}.png?size=512")).await
    {
        parts.push(format!("\"icon\":\"data:image/png;base64,{}\"", reading::base64(&icon)));
    }
    parts.push(format!("\"roles\":[{}],\"channels\":[{}]", made.join(","), rooms.join(",")));
    net::write(WriteMethod::Post, "/guilds".to_owned(), Some(format!("{{{}}}", parts.join(",")))).await?;
    ui::toast(&format!("Made a copy of {name}"));
    Ok(())
}

/// FolderNotificationSettings: mutes or unmutes every server in a folder.
pub async fn mute_folder(name: &str, muted: bool) -> Result<String, String> {
    let settings = live::settings().await.ok_or("Your settings can't be read")?;
    let guilds = proto::folder_guilds(&settings, name);
    if guilds.is_empty() {
        let names: Vec<String> = proto::folders(&settings).into_iter().map(|(_, name)| name).filter(|name| !name.is_empty()).collect();
        return Err(format!("There is no folder called that. You have: {}", names.join(", ")));
    }
    let each: Vec<String> = guilds.iter().map(|guild| format!("\"{guild}\":{{\"muted\":{muted}}}")).collect();
    net::write(WriteMethod::Patch, "/users/@me/guilds/settings".to_owned(), Some(format!("{{\"guilds\":{{{}}}}}", each.join(",")))).await?;
    Ok(format!("{} {} servers.", if muted { "Muted" } else { "Unmuted" }, guilds.len()))
}

// People.

/// BetterMutualServers.
pub async fn shared(user: u64) -> Done {
    let profile = net::read(&format!("/users/{user}/profile?with_mutual_guilds=true&with_mutual_friends=false")).await?;
    let mut items = Vec::new();
    for guild in list(&profile, "mutual_guilds").iter().filter_map(|guild| Some((id(guild, "id")?, word(guild, "nick")))) {
        let (guild, nick) = guild;
        let member = net::column(&format!("SELECT CAST(v AS TEXT) FROM members WHERE k = '{guild:020}:{user:020}'"), &[]).await?;
        let member = member.first().and_then(|row| Value::parse(row));
        let member = match member { Some(member) => Some(member), None => net::read(&format!("/guilds/{guild}/members/{user}")).await.ok() };
        let role_ids = member.as_ref().map(|member| list(member, "roles")).unwrap_or_default();
        let roles = member.as_ref().map(|member| list(member, "roles").len()).filter(|count| *count > 0).map(|count| format!(", {count} roles")).unwrap_or_default();
        let joined = member.as_ref().and_then(|member| words::epoch(&word(&member, "joined_at")?)).and_then(|at| u64::try_from(state::seconds() - at).ok()).map(|ago| format!(", joined {} ago", reading::lasting(ago))).unwrap_or_default();
        let nick = nick.map(|nick| format!(" as {nick}")).unwrap_or_default();
        items.push(Item::Row(format!("{}{nick}{roles}{joined}", state::guild_name(guild).await), vec![("Open", Act::Open(format!("discord://-/channels/{guild}")))]));
        if member.is_none() {
            items.push(Item::Line("Member details are unavailable".into()));
        } else if !role_ids.is_empty() {
            match net::read(&format!("/guilds/{guild}/roles")).await {
                Ok(roles) => {
                    let mut roles = roles.items();
                    roles.sort_by_key(|role| std::cmp::Reverse(id(role, "position").unwrap_or(0)));
                    let names: Vec<String> = roles.iter().filter(|role| id(role, "id").is_some_and(|id| id != guild && role_ids.iter().any(|known| known.unsigned().or_else(|| known.text()?.parse().ok()) == Some(id)))).filter_map(|role| word(role, "name")).collect();
                    items.push(Item::Line(if names.is_empty() { "Role names are unavailable".into() } else { format!("Roles: {}", names.join(", ")) }));
                }
                Err(_) => items.push(Item::Line("Role names are unavailable".into())),
            }
        }
    }
    if items.is_empty() {
        return Err("You share no servers".to_owned());
    }
    pages::open("Shared Servers", items);
    Ok(())
}

/// The people with one of `kinds` of tie to you, newest first.
async fn tied(kinds: &[u64]) -> Vec<(u64, u64, i64, String)> {
    let rows = net::column("SELECT CAST(v AS TEXT) FROM relationships", &[]).await.unwrap_or_default();
    let mut all = Vec::new();
    for tie in rows.iter().filter_map(|row| Value::parse(row)) {
        let (Some(user), Some(kind)) = (id(&tie, "id"), id(&tie, "type")) else { continue };
        if kinds.contains(&kind) {
            let since = word(&tie, "since").and_then(|since| words::epoch(&since)).unwrap_or(0);
            all.push((user, kind, since, state::user_name(user).await));
        }
    }
    all.sort_by_key(|(_, _, since, _)| std::cmp::Reverse(*since));
    all
}

/// SortFriends: friend requests by date.
pub async fn requests() {
    let mut items = Vec::new();
    for (user, kind, since, name) in tied(&[3, 4]).await {
        let ago = if state::flag(F::SortFriends, "showDates") && since > 0 {
            format!(", added {}", reading::timestamp((since as u64).saturating_mul(1000), state::offset()))
        } else { String::new() };
        items.push(Item::Row(format!("{} {name}{ago}", if kind == 3 { "From" } else { "To" }), vec![("Copy Mention", Act::Copy(format!("<@{user}>")))]));
    }
    if items.is_empty() {
        items.push(Item::Line("There are no friend requests.".to_owned()));
    }
    pages::open("Friend Requests", items);
}

/// ImplicitRelationships.
pub async fn implicit() {
    let mut items = vec![Item::Line("People you talk to who aren't your friends, as Discord counts them.".to_owned())];
    items.extend(tied(&[5]).await.into_iter().map(|(user, _, _, name)| Item::Row(name, vec![("Copy Mention", Act::Copy(format!("<@{user}>")))])));
    pages::open("Implicit Relationships", items);
}

/// BetterBlockedUsers.
pub async fn blocked(search: &str) {
    let search = search.trim();
    let mut all = Vec::new();
    for (user, _, _, name) in tied(&[2]).await {
        let query = format!("SELECT CAST(v AS TEXT) FROM users WHERE k IN ('{user:020}', '{user}')");
        let person = net::column(&query, &[]).await.ok().and_then(|rows| Value::parse(rows.first()?));
        let username = person.as_ref().and_then(|person| word(person, "username")).unwrap_or_default();
        if reading::blocked_match(search, user, &username, &name) { all.push((user, name)); }
    }
    let mut items = vec![Item::Line(format!("{} blocked", all.len())), Item::Type { initial: search.into(), hint: "Search users...", act: Act::BlockedSearch }];
    items.extend(all.into_iter().map(|(user, name)| Item::Row(name.clone(), vec![("Unblock", Act::Unblock(user)), ("Copy Name", Act::Copy(name)), ("Copy ID", Act::Copy(user.to_string()))])));
    pages::open("Blocked People", items);
}

pub async fn unblock(user: u64) -> Done {
    let name = state::user_name(user).await;
    if !sure("Unblock", &format!("Unblock {name}?"), "Unblock").await {
        return Ok(());
    }
    net::write(WriteMethod::Delete, format!("/users/@me/relationships/{user}"), None).await?;
    ui::toast(&format!("Unblocked {name}"));
    Ok(())
}

// Your own profile.

const USER: &[&str] = &["global_name"];
const PROFILE: &[&str] = &["bio", "pronouns", "accent_color", "theme_colors"];

/// ProfileSets: keeps your name, bio, pronouns and colors as they are now.
pub async fn save_profile(name: &str) -> Result<String, String> {
    let me = me();
    let profile = net::read(&format!("/users/{me}/profile?with_mutual_guilds=false&with_mutual_friends=false")).await?;
    let user = profile.get("user").map(|user| same(&user, USER)).unwrap_or_default();
    let rest = profile.get("user_profile").map(|profile| same(&profile, PROFILE)).unwrap_or_default();
    let mut all = sets();
    all.retain(|(known, _)| *known != name.to_lowercase());
    all.push((name.to_lowercase(), format!("{{\"user\":{{{}}},\"profile\":{{{}}}}}", user.join(","), rest.join(","))));
    state::keep("profile_sets", &packed(&all));
    Ok(format!("Kept your name, bio, pronouns and colors. /profile-use {name} brings them back."))
}

pub fn sets() -> Vec<(String, String)> {
    state::kept("profile_sets").map(|kept| kept.entries()).unwrap_or_default().into_iter().map(|(name, set)| (name, set.to_text())).collect()
}

pub fn packed(sets: &[(String, String)]) -> String {
    let all: Vec<String> = sets.iter().map(|(name, set)| format!("{}:{set}", state::quoted(name))).collect();
    format!("{{{}}}", all.join(","))
}

/// Adds the profiles in `text`, as `packed` writes them, with only what a profile has.
pub fn import_sets(text: &str) -> Result<usize, String> {
    let new = Value::parse(text).ok_or("That isn't an exported profile list")?.entries();
    let mut all = sets();
    let mut count = 0;
    for (name, set) in new {
        let part = |key: &str, fields: &[&str]| set.get(key).map(|part| same(&part, fields)).unwrap_or_default().join(",");
        let (user, profile) = (part("user", USER), part("profile", PROFILE));
        if user.is_empty() && profile.is_empty() {
            continue;
        }
        let name = name.to_lowercase();
        all.retain(|(known, _)| *known != name);
        all.push((name, format!("{{\"user\":{{{user}}},\"profile\":{{{profile}}}}}")));
        count += 1;
    }
    if count == 0 {
        return Err("There are no profiles in that".to_owned());
    }
    state::keep("profile_sets", &packed(&all));
    Ok(count)
}

pub async fn use_profile(name: &str) -> Result<String, String> {
    let all = sets();
    let Some((_, set)) = all.iter().find(|(known, _)| *known == name.to_lowercase()) else {
        return Err(format!("There is no such profile. You have: {}", all.into_iter().map(|(name, _)| name).collect::<Vec<_>>().join(", ")));
    };
    let set = Value::parse(set).ok_or("That profile can't be read")?;
    for (key, path) in [("user", "/users/@me"), ("profile", "/users/@me/profile")] {
        let Some(part) = set.get(key).map(|part| part.to_text()).filter(|part| part != "{}") else { continue };
        net::write(WriteMethod::Patch, path.to_owned(), Some(part)).await?;
    }
    Ok("Your profile is changed.".to_owned())
}

// Requests.

/// InviteDefaults: a new invite's limits, unless you picked others.
pub fn invite(json: &Value) -> bool {
    let mut edited = false;
    // What Discord sends when nothing was picked: a week, with no limit on uses.
    if matches!(id(json, "max_age"), None | Some(604_800)) {
        let hours = state::number(F::InviteDefaults, "hours").clamp(0.0, 168.0);
        edited |= json.set("max_age", &format!("{}", (hours * 3600.0) as u64));
    }
    if matches!(id(json, "max_uses"), None | Some(0)) {
        edited |= json.set("max_uses", &format!("{}", state::number(F::InviteDefaults, "uses").clamp(0.0, 100.0) as u64));
    }
    if state::flag(F::InviteDefaults, "temporary") {
        edited |= json.set("temporary", "true");
    }
    edited
}

/// CustomStreamPreview: loads the picture ahead, since a request can't wait for it.
pub async fn load_preview() {
    let link = text(F::CustomStreamPreview, "image");
    let picture = if is!(CustomStreamPreview) && !link.trim().is_empty() {
        match net::download(link.trim()).await {
            Ok(bytes) if bytes.len() > 300_000 => {
                ui::toast("Custom Stream Preview's picture is over 300 KB");
                None
            }
            Ok(bytes) => {
                let kind = if bytes.starts_with(b"\x89PNG") { "png" } else { "jpeg" };
                Some(format!("data:image/{kind};base64,{}", reading::base64(&bytes)))
            }
            Err(why) => {
                ui::toast(&format!("Custom Stream Preview's picture can't be loaded: {why}"));
                None
            }
        }
    } else {
        None
    };
    with(|state| state.preview = picture);
}
