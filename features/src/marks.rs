//! What is drawn under messages and beside names.

use command_core::{reading, secure};

use crate::{
    catalog::F,
    more,
    needs::PLACES,
    net,
    state::{self, Job, id, later, list, note, on, redraw, short, shown, text, with, word},
    sunbird::plugin::{
        entities::Message,
        host,
        json::Value,
        regex::{Pattern, PatternFlags},
        stores::{Cell, drawn_message, find_message, sql},
        ui::{self, Piece, Rendered},
    },
};

const MUTED: u32 = 0xFF94_9BA4;
const RED: u32 = 0xFFF2_3F43;
const GOLD: u32 = 0xFFFA_A61A;


fn piece(text: impl Into<String>, color: u32) -> Piece {
    Piece { text: text.into(), color: Some(color), icons: vec![] }
}

fn line(text: impl Into<String>) -> Option<Rendered> {
    Some(Rendered { pieces: vec![piece(text, MUTED)], tint: None })
}

fn beside(text: impl Into<String>, color: u32) -> Option<Rendered> {
    Some(Rendered { pieces: vec![piece(format!(" {}", text.into()), color)], tint: None })
}

/// Asks for `job` once per thing drawn, since a handler that draws can't wait.
fn ask(feature: F, id: u64, job: impl FnOnce() -> Job) {
    if with(|state| state.asked.insert((feature, id))) {
        later(job());
    }
}

/// A note made earlier for this message, or none while `job` makes it.
fn noted(feature: F, id: u64, job: impl FnOnce() -> Job) -> Option<Rendered> {
    match with(|state| state.notes.get(&(feature, id)).cloned()) {
        Some(note) => line(note?),
        None => {
            ask(feature, id, job);
            None
        }
    }
}

pub fn render(tag: u32, id: u64) -> Option<Rendered> {
    let feature = F::from(tag % 1000)?;
    if !on(feature) {
        return None;
    }
    let (known, of) = *PLACES.get((tag / 1000).checked_sub(1)? as usize)?;
    if known != feature { return None }
    match of {
        "author-name" | "member-name" => person(feature, id, of),
        "channel-end" | "channel-label" => channel(feature, id),
        _ => message(feature, id, &drawn_message(id)?),
    }
}

fn message(feature: F, id: u64, message: &Message) -> Option<Rendered> {
    let content = message.content().unwrap_or_default();
    match feature {
        #[cfg(plugin = "MoreUserTags")]
        F::MoreUserTags => {
            let json = message.json();
            let author = json.get("author")?;
            let user = state::id(&author, "id")?;
            if user == 1 { return None }
            let bot = author.get("bot").and_then(|v| v.boolean()).unwrap_or(false);
            with(|state| state.bots.insert(user, bot));
            let webhook = state::id(&json, "webhook_id").is_some() && bot
                && (state::flag(feature, "showWebhookTagFully") || state::id(&json, "type") != Some(0) || json.get("message_reference").is_none());
            user_tag(user, message.guild(), message.channel(), true, webhook)
        }
        #[cfg(plugin = "ShowBadgesInChat")]
        F::ShowBadgesInChat => {
            let author = message.json().get("author")?;
            let user = state::id(&author, "id")?;
            let mut badges = Vec::new();
            if state::flag(feature, "showDiscordProfile") {
                let flags = state::id(&author, "public_flags").or_else(|| state::id(&author, "flags")).or_else(|| with(|state| state.flags.get(&user).copied())).unwrap_or(0);
                let names = reading::badges(flags);
                if !names.is_empty() { badges.push((state::number(feature, "DiscordProfilePosition"), names.join(" · "))); }
            }
            if state::flag(feature, "showDiscordNitro") {
                let name = match state::id(&author, "premium_type").or_else(|| with(|state| state.premiums.get(&user).copied())).unwrap_or(0) { 1 => Some("Discord Nitro Classic"), 2 => Some("Discord Nitro"), 3 => Some("Discord Nitro Basic"), _ => None };
                if let Some(name) = name { badges.push((state::number(feature, "DiscordNitroPosition"), name.to_owned())); }
            }
            badges.sort_by(|a, b| a.0.total_cmp(&b.0));
            if badges.is_empty() { None } else { beside(badges.into_iter().map(|(_, label)| label).collect::<Vec<_>>().join(" · "), GOLD) }
        }
        #[cfg(plugin = "UserMessagesPronouns")]
        F::UserMessagesPronouns => {
            let json = message.json();
            let author = json.get("author")?;
            if state::id(&json, "type") == Some(24) || ["bot", "system"].iter().any(|key| author.get(key).and_then(|v| v.boolean()) == Some(true)) { return None }
            person(feature, state::id(&author, "id")?, "message-header")
        }
        #[cfg(plugin = "ToneIndicators")]
        F::ToneIndicators => {
            let tones: Vec<String> = reading::tones(&content).into_iter().map(|(tag, what)| format!("{tag}: {what}")).collect();
            if tones.is_empty() { None } else { line(tones.join(", ")) }
        }
        #[cfg(plugin = "UnitConverter")]
        F::UnitConverter => {
            let units: Vec<String> = reading::units(&content).into_iter().take(8).map(|(from, to)| format!("{from} is {to}")).collect();
            if units.is_empty() { None } else { line(units.join(", ")) }
        }
        #[cfg(plugin = "ImageLink")]
        F::ImageLink => {
            let embeds = list(&message.json(), "embeds");
            let mut links = Vec::new();
            for url in content.split_whitespace() {
                if !url.starts_with("https://") && !url.starts_with("http://") { return None }
                if !embeds.iter().any(|embed| {
                    matches!(word(embed, "type").as_deref(), Some("image" | "gifv")) && word(embed, "url").as_deref() == Some(url)
                }) { return None }
                links.push(url);
            }
            if links.is_empty() { None } else { line(links.join("\n")) }
        }
        #[cfg(plugin = "BetterGifAltText")]
        F::BetterGifAltText => {
            let json = message.json();
            let mut labels = Vec::new();
            for file in list(&json, "attachments") {
                if word(&file, "description").is_some_and(|alt| !alt.is_empty() && alt != "GIF") { continue }
                if let Some(name) = word(&file, "filename") {
                    let gif = word(&file, "content_type").map_or_else(|| name.to_lowercase().ends_with(".gif"), |kind| kind == "image/gif");
                    if gif { labels.extend(reading::gif_label(&name)); }
                }
            }
            for embed in list(&json, "embeds") {
                if let Some(url) = word(&embed, "url") {
                    if word(&embed, "type").as_deref() == Some("gifv") || url.split(['?', '#']).next()?.to_lowercase().ends_with(".gif") {
                        labels.extend(reading::gif_label(&url));
                    }
                }
            }
            if labels.is_empty() { None } else { line(labels.join("\n")) }
        }
        #[cfg(plugin = "ImageFilename")]
        F::ImageFilename => line(more::file_names(message)?),
        #[cfg(plugin = "BetterPollDetails")]
        F::BetterPollDetails => line(more::poll(message)?),
        #[cfg(plugin = "MessageColors")]
        F::MessageColors => {
            let colors = reading::colors(&content);
            let pieces: Vec<Piece> = colors.into_iter().flat_map(|(name, color)| [piece("⬤ ", 0xFF00_0000 | color), piece(format!("{name}  "), MUTED)]).collect();
            if pieces.is_empty() { None } else { Some(Rendered { pieces, tint: None }) }
        }
        #[cfg(plugin = "RichMagnetLinks")]
        F::RichMagnetLinks => {
            let names = reading::magnets(&content);
            if names.is_empty() { None } else { line(format!("🧲 {}", names.join(", "))) }
        }
        #[cfg(plugin = "MarkdownTables")]
        F::MarkdownTables => {
            let table = reading::table(&content)?;
            Some(Rendered { pieces: vec![Piece { text: format!("```\n{table}```"), color: None, icons: vec![] }], tint: None })
        }
        #[cfg(plugin = "DontRoundMyTimestamps")]
        F::DontRoundMyTimestamps => {
            let times = reading::relative_times(&content, host::now() / 1000);
            if times.is_empty() { None } else { line(times.join(" · ")) }
        }
        #[cfg(plugin = "ReplyTimestamp")]
        F::ReplyTimestamp => {
            let json = message.json();
            if json.get("message_reference").and_then(|reference| state::id(&reference, "type")).unwrap_or(0) != 0 { return None }
            let to = message.reply_to()?;
            let loaded = match json.entries().into_iter().find(|(key, _)| key == "referenced_message") {
                Some((_, loaded)) => loaded,
                None => drawn_message(to)?.json(),
            };
            if state::id(&loaded, "id") != Some(to) { return None }
            let at = word(&loaded, "timestamp").and_then(|at| command_core::text::epoch(&at))?;
            let ms = u64::try_from(at).ok()?.checked_mul(1000)?;
            line(format!("Replied message: {}", reading::timestamp(ms, state::offset())))
        }
        #[cfg(plugin = "ScamLinkDetector")]
        F::ScamLinkDetector => {
            let host = crate::live::scam(&content)?;
            Some(Rendered { pieces: vec![piece(format!("⚠ {host} is on the Discord AntiScam list. Don't open it."), RED)], tint: None })
        }
        #[cfg(plugin = "DiscordHardened")]
        F::DiscordHardened => Some(Rendered { pieces: vec![piece(crate::tabs::risky_files(message)?, RED)], tint: None }),
        #[cfg(any(plugin = "DecodeBase64", plugin = "VoiceMessageTranscriber"))]
        F::DecodeBase64 | F::VoiceMessageTranscriber => with(|state| state.notes.get(&(feature, id)).cloned())?.and_then(line),
        #[cfg(plugin = "Securecord")]
        F::Securecord => {
            if !secure::sealed(&content) {
                return None;
            }
            noted(feature, id, || Job::Open(id))
        }
        #[cfg(plugin = "MessageLinkEmbeds")]
        F::MessageLinkEmbeds => {
            with(|state| {
                if state.linked.get(&id) != Some(&content) {
                    if state.linked.len() > 2000 { state.linked.clear(); }
                    state.linked.insert(id, content.clone());
                    state.notes.remove(&(feature, id));
                    state.asked.remove(&(feature, id));
                }
            });
            if reading::message_links(&content).is_empty() {
                return None;
            }
            noted(feature, id, || Job::Linked(id))
        }
        #[cfg(plugin = "BetterInvites")]
        F::BetterInvites => {
            with(|state| {
                if state.linked.get(&id) != Some(&content) {
                    if state.linked.len() > 2000 { state.linked.clear(); }
                    state.linked.insert(id, content.clone());
                    state.notes.remove(&(feature, id));
                    state.asked.remove(&(feature, id));
                }
            });
            if reading::invites(&content).is_empty() {
                return None;
            }
            noted(feature, id, || Job::Invites(id))
        }
        #[cfg(plugin = "PinIcon")]
        F::PinIcon => {
            let pinned = with(|state| state.pins.get(&id).copied()).or_else(|| message.json().get("pinned").and_then(|pinned| pinned.boolean())) == Some(true);
            if pinned { beside("📌", GOLD) } else { None }
        }
        #[cfg(plugin = "UrlHighlighter")]
        F::UrlHighlighter => {
            let urls = reading::urls(&content);
            let hit = !urls.is_empty() && text(feature, "patterns").lines().filter(|line| !line.trim().is_empty()).any(|line| {
                Pattern::parse(line.trim(), PatternFlags::IGNORE_CASE).is_ok_and(|pattern| urls.iter().any(|url| !pattern.find(url).is_empty()))
            });
            let color = reading::hex(&text(feature, "tint")).unwrap_or(0xFA_A61A);
            if hit { Some(Rendered { pieces: vec![], tint: Some(0x3300_0000 | color) }) } else { None }
        }
        _ => None,
    }
}

#[cfg(plugin = "MoreUserTags")]
fn user_tag(user: u64, guild: Option<u64>, channel: Option<u64>, chat: bool, webhook: bool) -> Option<Rendered> {
    let feature = F::MoreUserTags;
    if state::flag(feature, "dontShowForBots") && with(|state| state.bots.get(&user).copied()).unwrap_or(false) { return None }
    let settings = Value::parse(&text(feature, "tagSettings"))?;
    let visible = |index: usize| settings.get(command_core::tags::TAGS[index].0)
        .and_then(|v| v.get(if chat { "showInChat" } else { "showInNotChat" })).and_then(|v| v.boolean()).unwrap_or(true);
    let label = |index: usize| {
        let (key, default, _) = command_core::tags::TAGS[index];
        let label = settings.get(key).and_then(|v| word(&v, "text")).unwrap_or_else(|| default.to_owned());
        beside(short(&label, 40), MUTED)
    };
    if webhook && visible(0) { return label(0) }
    let (guild, channel) = (guild?, channel?);
    let owner = with(|state| state.guilds.get(&guild).map(|g| g.owner));
    if owner == Some(user) { return visible(1).then(|| label(1)).flatten() }
    let missing_member = owner.is_none() || !with(|state| state.member_roles.contains_key(&(guild, user)));
    let missing_channel = !with(|state| state.tag_channels.contains_key(&channel));
    if missing_member { ask(feature, guild ^ user.rotate_left(32), || Job::Member { guild, user }); }
    if missing_channel { ask(feature, channel, || Job::TagChannel(channel)); }
    if missing_member || missing_channel { return None }
    let permissions = with(|state| {
        let (server, overwrites) = state.tag_channels.get(&channel)?.as_ref()?;
        if *server != guild { return None }
        let roles = state.guilds.get(&guild)?.roles.iter().map(|(id, role)| (*id, role.permissions)).collect::<Vec<_>>();
        Some(command_core::allowed::permissions(guild, user, state.member_roles.get(&(guild, user))?, &roles, overwrites))
    })?;
    command_core::tags::choose(false, false, permissions, visible).and_then(label)
}

#[cfg(plugin = "MoreUserTags")]
pub async fn tag_channel(channel: u64) {
    let data = net::read(&format!("/channels/{channel}")).await.ok().as_ref().and_then(tag_data);
    with(|state| {
        if state.tag_channels.len() > 2000 { state.tag_channels.clear(); }
        state.tag_channels.insert(channel, data);
    });
    redraw(F::MoreUserTags, None);
}

#[cfg(plugin = "MoreUserTags")]
pub fn tag_data(json: &Value) -> Option<(u64, Vec<command_core::allowed::Overwrite>)> {
    let guild = state::id(json, "guild_id")?;
    let overwrites = list(json, "permission_overwrites").iter().filter_map(|over| Some(command_core::allowed::Overwrite {
        id: state::id(over, "id")?, allow: state::id(over, "allow").unwrap_or(0), deny: state::id(over, "deny").unwrap_or(0),
    })).collect();
    Some((guild, overwrites))
}

fn person(feature: F, user: u64, place: &str) -> Option<Rendered> {
    let guild = ui::current_place().guild;
    match feature {
        #[cfg(plugin = "MoreUserTags")]
        F::MoreUserTags => user_tag(user, guild, ui::current_place().channel, false, false),
        #[cfg(plugin = "ShowSongName")]
        F::ShowSongName => beside(format!("♫ {}", with(|state| state.songs.get(&user).cloned())?), MUTED),
        #[cfg(plugin = "ShowRolesInChat")]
        F::ShowRolesInChat => {
            let guild = guild?;
            if !state::flag(feature, "showBots") && with(|state| state.bots.get(&user).copied()).unwrap_or(false) { return None }
            let excluded = excluded_roles();
            let role = with(|state| {
                let roles = &state.guilds.get(&guild)?.roles;
                Some(state.member_roles.get(&(guild, user))?.iter().filter(|role| !excluded.contains(role)).filter_map(|role| roles.get(role)).max_by_key(|role| role.place).cloned())
            });
            match role {
                Some(role) => role.and_then(|role| beside(role.name, if !state::flag(feature, "useRoleColor") || role.color == 0 { MUTED } else { 0xFF00_0000 | role.color })),
                None => {
                    ask(feature, guild ^ user.rotate_left(32), || Job::Member { guild, user });
                    None
                }
            }
        }
        #[cfg(plugin = "UserMessagesPronouns")]
        F::UserMessagesPronouns => {
            if user == state::me() && !state::flag(feature, "showSelf") { return None }
            let pronouns = with(|state| {
                guild.and_then(|guild| state.guild_pronouns.get(&(guild, user)))
                    .or_else(|| state.pronouns.get(&user)).cloned()
            })?;
            let shown = if text(feature, "pronounsFormat") == "LOWERCASE" { pronouns.to_lowercase() } else { pronouns };
            beside(shown, MUTED)
        }
        #[cfg(plugin = "CustomUserColors")]
        F::CustomUserColors => {
            if place == "member-name" && (guild.is_some() || !state::flag(feature, "dmList"))
                || place == "author-name" && guild.is_some() && !state::flag(feature, "colorInServers") { return None }
            let color = with(|state| reading::hex(state.user_colors.get(&user)?))?;
            beside("●", 0xFF00_0000 | color)
        }
        #[cfg(plugin = "IrcColors")]
        F::IrcColors => {
            // Spread by the golden angle, light enough for dark themes and dark enough for light.
            let hue = (user.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) % 360;
            beside("●", 0xFF00_0000 | from_hue(hue as f64))
        }
        #[cfg(plugin = "Timezones")]
        F::Timezones => {
            let zone = with(|state| state.zones.get(&user).cloned())?;
            beside(format!("🕒 {}", reading::clock(host::now(), reading::zone(&zone)?)), MUTED)
        }
        #[cfg(plugin = "FriendshipRanks")]
        F::FriendshipRanks => {
            let tie = with(|state| state.ties.get(&user).copied()).filter(|tie| tie.kind == 1 && tie.since > 0)?;
            let days = u64::try_from((state::seconds() - tie.since) / 86400).ok()?;
            let (sign, name) = reading::rank(days);
            beside(format!("{sign} {name}"), MUTED)
        }
        #[cfg(plugin = "ForceOwnerCrown")]
        F::ForceOwnerCrown => {
            let guild = guild?;
            match with(|state| state.guilds.get(&guild).map(|guild| guild.owner)) {
                Some(owner) if owner == user => beside("👑", GOLD),
                Some(_) => None,
                None => {
                    ask(feature, guild, || Job::Guild(guild));
                    None
                }
            }
        }
        #[cfg(plugin = "Streaks")]
        F::Streaks => {
            let today = state::today();
            let days = with(|state| {
                let (theirs, mine) = state.days.get(&user)?;
                let both: Vec<u32> = theirs.iter().filter(|day| mine.contains(day)).copied().collect();
                Some(reading::streak(&both, today))
            })?;
            if days < 2 { None } else { beside(format!("🔥 {days}"), GOLD) }
        }
        #[cfg(plugin = "Ghosted")]
        F::Ghosted => {
            let ghosted = guild.is_none() && with(|state| state.peeks.get(&user).is_some_and(|last| !last.starts_with("You: ")));
            if ghosted { beside("👻", MUTED) } else { None }
        }
        #[cfg(plugin = "MessagePeek")]
        F::MessagePeek => {
            // Only the list of direct messages, not a server's members.
            if guild.is_some() {
                return None;
            }
            beside(with(|state| state.peeks.get(&user).cloned())?, MUTED)
        }
        #[cfg(plugin = "TypingFriends")]
        F::TypingFriends => {
            let typing = with(|state| state.typing.get(&user).is_some_and(|until| *until > host::now()));
            if typing { beside("✎ typing", GOLD) } else { None }
        }
        _ => None,
    }
}

fn from_hue(hue: f64) -> u32 {
    let part = |shift: f64| {
        let at = (hue / 60.0 + shift) % 6.0;
        let rise = (2.0 - (at - 3.0).abs()).clamp(0.0, 1.0);
        (rise.mul_add(150.0, 80.0)) as u32
    };
    part(3.0) << 16 | part(1.0) << 8 | part(5.0)
}

fn channel(feature: F, channel: u64) -> Option<Rendered> {
    match feature {
        #[cfg(plugin = "CleanChannelName")]
        F::CleanChannelName => {
            if state::ids(feature, "ignoredChannels").contains(&channel) { return None }
            noted(feature, channel, || Job::ChannelLabel(channel))
        }
        #[cfg(plugin = "MessageFetchTimer")]
        F::MessageFetchTimer => {
            if !state::flag(feature, "showIcon") { return None }
            let ms = with(|state| state.fetch_times.get(&channel).copied())?;
            if !state::flag(feature, "showMs") && ms < 500 { return None }
            let color = reading::hex(&text(feature, "iconColor")).unwrap_or(0x00d166);
            beside(crate::more::fetch_label(ms), 0xFF00_0000 | color)
        }
        #[cfg(plugin = "UnreadCountBadge")]
        F::UnreadCountBadge => {
            let count = with(|state| state.unread.get(&channel).copied()).filter(|count| *count > 0)?;
            beside(if count > 99 { "99+".to_owned() } else { count.to_string() }, RED)
        }
        #[cfg(plugin = "ChannelBadges")]
        F::ChannelBadges => {
            let kind = with(|state| state.kinds.get(&channel).copied())?;
            let name = match kind.0 {
                0 => "Text",
                2 => "Voice",
                5 => "News",
                13 => "Stage",
                14 => "Directory",
                15 => "Forum",
                16 => "Media",
                _ => return None,
            };
            beside(if kind.1 { format!("{name} · NSFW") } else { name.to_owned() }, MUTED)
        }
        _ => None,
    }
}

// What takes its time.

#[cfg(plugin = "MessageLinkEmbeds")]
pub fn clear_linked() {
    with(|state| {
        state.notes.retain(|(feature, _), _| *feature != F::MessageLinkEmbeds);
        state.asked.retain(|(feature, _)| *feature != F::MessageLinkEmbeds);
        state.linked.clear();
        state.linked_generation = state.linked_generation.wrapping_add(1);
    });
    redraw(F::MessageLinkEmbeds, None);
}

pub async fn linked(id: u64) {
    let generation = with(|state| state.linked_generation);
    let Some(source) = find_message(id).await else { return };
    let content = source.content().unwrap_or_default();
    let author = source.json().get("author").and_then(|author| state::id(&author, "id")).unwrap_or(0);
    let ids = state::ids(F::MessageLinkEmbeds, "idList");
    let whitelist = text(F::MessageLinkEmbeds, "listMode") == "whitelist";
    let mut lines = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut tried = 0;
    for (guild, channel, target) in reading::message_links(&content) {
        if target == id || !seen.insert((channel, target)) { continue }
        let listed = [guild, channel, author].iter().any(|id| *id != 0 && ids.contains(id));
        if listed != whitelist { continue }
        if tried == 5 { break }
        tried += 1;
        let found = match find_message(target).await.filter(|message| state::id(&message.json(), "channel_id") == Some(channel)) {
            Some(message) => Some(message.json()),
            None => match net::read(&format!("/channels/{channel}/messages?limit=1&around={target}")).await {
                Ok(list) => list.items().into_iter().find(|message| state::id(message, "id") == Some(target) && state::id(message, "channel_id") == Some(channel)),
                Err(_) => None,
            },
        };
        let Some(found) = found else { continue };
        let name = found.get("author").and_then(|author| shown(&author)).unwrap_or_else(|| "Someone".to_owned());
        let files = list(&found, "attachments").len();
        let embeds = list(&found, "embeds").len();
        let text = word(&found, "content").unwrap_or_default();
        let files = if files > 0 { format!(" 📎 {files}") } else { String::new() };
        let embeds = if embeds > 0 { format!(" [{embeds} embeds]") } else { String::new() };
        lines.push(format!("↪ {name} in {}: {}{files}{embeds}", state::channel(channel).await.0, short(&text, 300)));
        if lines.len() == 5 { break }
    }
    // A settings change or message edit can arrive while a request is pending.
    if with(|state| state.linked_generation == generation && state.linked.get(&id) == Some(&content)) && state::ids(F::MessageLinkEmbeds, "idList") == ids && (text(F::MessageLinkEmbeds, "listMode") == "whitelist") == whitelist {
        note(F::MessageLinkEmbeds, id, (!lines.is_empty()).then(|| lines.join("\n")));
    }
}

pub async fn invites(id: u64) {
    let content = find_message(id).await.and_then(|message| message.content()).unwrap_or_default();
    let mut lines = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for code in reading::invites(&content).into_iter().filter(|code| seen.insert(*code)).take(3) {
        let invite = match net::read(&format!("/invites/{code}?with_counts=true&with_expiration=true")).await {
            Ok(invite) => invite,
            Err(why) => { lines.push(format!("{code}: invite details unavailable ({why})")); continue }
        };
        let name = invite.get("guild").and_then(|guild| word(&guild, "name")).unwrap_or_else(|| "A group".to_owned());
        let count = |key: &str| state::id(&invite, key).map(|count| count.to_string()).unwrap_or_else(|| "unknown".into());
        let expiration = invite.entries().into_iter().find(|(key, _)| key == "expires_at").map(|(_, value)| value.text());
        let ends = match expiration {
            Some(Some(iso)) => match command_core::text::epoch(&iso) {
                Some(at) if at <= state::seconds() => "expired".into(),
                Some(at) => format!("expires {} (in {})", iso, reading::lasting((at - state::seconds()) as u64)),
                None => "expiration unavailable".into(),
            },
            Some(None) => "never ends".into(),
            None => "expiration unavailable".into(),
        };
        let made = invite.get("guild").and_then(|guild| state::id(&guild, "id")).map(|guild| format!(", made {} ago", reading::lasting(host::now().saturating_sub(reading::made(guild)) / 1000))).unwrap_or_default();
        let by = invite.get("inviter").and_then(|by| shown(&by)).map(|by| format!(", from {by}")).unwrap_or_default();
        lines.push(format!("{name}: {} members, {} online{made}{by}, {ends}", count("approximate_member_count"), count("approximate_presence_count")));
    }
    if with(|state| state.linked.get(&id) == Some(&content)) {
        note(F::BetterInvites, id, (!lines.is_empty()).then(|| lines.join("\n")));
    }
}

/// A server's owner and roles, for a server that was loaded before the plugin.
pub async fn guild(guild: u64) {
    let query = format!("SELECT CAST(v AS TEXT) FROM guilds WHERE k IN ('{guild:020}', '{guild}')");
    if let Some(json) = net::column(&query, &[]).await.ok().and_then(|rows| Value::parse(rows.first()?)) {
        json.set("id", &format!("\"{guild}\""));
        crate::live::guild(&json);
    }
    if with(|state| state.guilds.get(&guild).is_none_or(|guild| guild.owner == 0))
        && let Ok(json) = net::read(&format!("/guilds/{guild}")).await
    { crate::live::guild(&json); }
    if with(|state| state.guilds.get(&guild).is_none_or(|guild| guild.roles.is_empty()))
        && let Ok(roles) = net::read(&format!("/guilds/{guild}/roles")).await
    {
        let roles = roles.items().iter().filter_map(crate::live::role).collect();
        with(|state| state.guilds.entry(guild).or_default().roles = roles);
    }
    redraw(F::ForceOwnerCrown, None);
    redraw(F::ShowRolesInChat, None);
}

pub fn excluded_roles() -> Vec<u64> {
    text(F::ShowRolesInChat, "excludedRoles").split([',', '\n', ' ']).filter_map(|role| role.trim().parse().ok()).collect()
}

pub async fn member(server: u64, user: u64) {
    if !with(|state| state.bots.contains_key(&user)) {
        let query = format!("SELECT CAST(json_extract(CAST(v AS TEXT), '$.bot') AS TEXT) FROM users WHERE k IN ('{user:020}', '{user}')");
        if let Ok(rows) = net::column(&query, &[]).await {
            let bot = rows.first().is_some_and(|value| value == "1" || value == "true");
            with(|state| state.bots.insert(user, bot));
        }
    }
    if with(|state| state.guilds.get(&server).is_none_or(|guild| guild.roles.is_empty())) {
        guild(server).await;
    }
    let query = format!("SELECT CAST(v AS TEXT) FROM members WHERE k = '{server:020}:{user:020}'");
    let Some(json) = net::column(&query, &[]).await.ok().and_then(|rows| Value::parse(rows.first()?)) else { return };
    let roles = list(&json, "roles").iter().filter_map(Value::unsigned).collect();
    with(|state| state.member_roles.insert((server, user), roles));
    redraw(F::ShowRolesInChat, Some(user));
    redraw(F::MoreUserTags, None);
}

/// What kind each channel is.
pub async fn kinds() {
    let query = "SELECT substr(k, -20), json_extract(CAST(v AS TEXT), '$.type'), json_extract(CAST(v AS TEXT), '$.nsfw') FROM channels \
                 WHERE json_extract(CAST(v AS TEXT), '$.type') NOT IN (1, 3, 4) LIMIT 10000";
    let Ok(rows) = sql(query.to_owned(), vec![]).await else { return };
    with(|state| {
        for row in rows.rows {
            if let [Cell::Text(id), Cell::Integer(kind), nsfw] = &row[..]
                && let Ok(id) = id.parse()
            {
                state.kinds.insert(id, (*kind, matches!(nsfw, Cell::Integer(1))));
            }
        }
    });
    redraw(F::ChannelBadges, None);
}

/// Keeps only badge metadata from profiles Discord already requested.
#[cfg(plugin = "ShowBadgesInChat")]
pub fn badge_profile(json: &Value) {
    let Some(who) = json.get("user") else { return };
    let Some(user) = id(&who, "id") else { return };
    with(|state| {
        if let Some(flags) = id(&who, "public_flags").or_else(|| id(&who, "flags")) { state.flags.insert(user, flags); }
        if let Some(premium) = id(json, "premium_type").or_else(|| id(&who, "premium_type")) { state.premiums.insert(user, premium); }
    });
    redraw(F::ShowBadgesInChat, None);
}

/// Keeps the pronouns of a profile Discord just loaded.
pub fn profile(json: &Value, guild: Option<u64>) {
    let Some(who) = json.get("user") else { return };
    let Some(user) = id(&who, "id") else { return };
    if ["bot", "system"].iter().any(|key| who.get(key).and_then(|value| value.boolean()) == Some(true)) {
        return;
    }
    let pronouns = |profile: &Value| word(profile, "pronouns").map(|value| value.trim().replace(['\r', '\n'], ""))
        .filter(|value| !value.is_empty()).map(|value| command_core::text::clip(&value, 40));
    let mut global_changed = false;
    if let Some((_, profile)) = json.entries().into_iter().find(|(key, _)| key == "user_profile") {
        let next = pronouns(&profile);
        let old = with(|state| match &next {
            Some(value) => state.pronouns.insert(user, value.clone()),
            None => state.pronouns.remove(&user),
        });
        global_changed = old != next;
    }
    let guild_changed = guild.is_some_and(|guild| {
        let Some((_, profile)) = json.entries().into_iter().find(|(key, _)| key == "guild_member_profile") else { return false };
        let next = pronouns(&profile);
        let old = with(|state| match &next {
            Some(value) => state.guild_pronouns.insert((guild, user), value.clone()),
            None => state.guild_pronouns.remove(&(guild, user)),
        });
        old != next
    });
    if global_changed {
        keep_words("global-pronouns", &with(|state| state.pronouns.clone()));
    }
    if global_changed || guild_changed {
        redraw(F::UserMessagesPronouns, None);
    }
}

pub fn keep_words(key: &str, all: &std::collections::HashMap<u64, String>) {
    let all: Vec<String> = all.iter().map(|(id, word)| format!("\"{id}\":{}", state::quoted(word))).collect();
    state::keep(key, &format!("{{{}}}", all.join(",")));
}

pub fn kept_words(key: &str) -> std::collections::HashMap<u64, String> {
    let kept = state::kept(key).map(|kept| kept.entries()).unwrap_or_default();
    kept.into_iter().filter_map(|(id, word)| Some((id.parse().ok()?, word.text()?))).collect()
}
