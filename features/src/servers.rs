//! Local presentation of server data. These changes never write to Discord's API.

use crate::{
    menus::Done,
    net,
    pages::{self, Act, Item},
    state::{id, list, word},
    sunbird::plugin::{discord::Response, entities::Body, json::Value},
};

// discord-api-types ChannelFlags.IsGuildResourceChannel is 1 << 7.
// https://discord.js.org/docs/packages/discord.js/main/ChannelFlags:Enum
fn resource(channel: &Value) -> bool {
    let Some(flags) = id(channel, "flags") else { return false };
    if flags & 128 == 0 { return false }
    channel.set("flags", &(flags & !128).to_string())
}

fn guild_resources(guild: &Value) -> bool {
    let mut changed = false;
    for channel in list(guild, "channels") {
        changed |= resource(&channel);
    }
    changed
}

pub fn resources_event(event: &str, data: &Value) {
    match event {
        "READY" => { for guild in list(data, "guilds") { guild_resources(&guild); } }
        "GUILD_CREATE" => { guild_resources(data); }
        "CHANNEL_CREATE" | "CHANNEL_UPDATE" => { resource(data); }
        _ => {}
    }
}

pub fn resources_response(path: &str, status: u16, body: &Body) -> Option<Response> {
    if !(200..300).contains(&status) { return None }
    let path = path.split('?').next()?;
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    let array = match parts.as_slice() {
        ["guilds", guild, "channels"] if guild.parse::<u64>().is_ok() => true,
        ["channels", channel] if channel.parse::<u64>().is_ok() => false,
        _ => return None,
    };
    let data = body.json()?;
    let changed = if array {
        let mut changed = false;
        for channel in data.items() { changed |= resource(&channel); }
        changed
    } else {
        resource(&data)
    };
    changed.then(|| Response { status, body: data.to_text() })
}

pub async fn overrides(channel: u64) -> Done {
    let data = net::read(&format!("/channels/{channel}")).await?;
    let guild = id(&data, "guild_id").ok_or("This channel isn't in a server")?;
    let roles = net::read(&format!("/guilds/{guild}/roles")).await?;
    let mut rows = vec![Item::Line("Explicit overrides only. Role permissions and administrator access also affect the final result.".into())];
    let entries = list(&data, "permission_overwrites");
    if entries.is_empty() { rows.push(Item::Line("This channel has no permission overrides".into())); }
    for entry in entries {
        let Some(target) = id(&entry, "id") else { continue };
        let name = match id(&entry, "type") {
            Some(0) => roles.items().iter().find(|role| id(role, "id") == Some(target))
                .and_then(|role| word(role, "name")).unwrap_or_else(|| format!("Role {target}")),
            Some(1) => format!("Member {target}"),
            _ => format!("Target {target}"),
        };
        rows.push(Item::Row(name, vec![("Copy ID", Act::Copy(target.to_string()))]));
        for (field, label) in [("allow", "Allow"), ("deny", "Deny")] {
            let bits = id(&entry, field).ok_or("A permission override couldn't be read")?;
            rows.push(Item::Line(format!("{label}: {}", command_core::allowed::permission_names(bits).join(", "))));
        }
    }
    pages::open("Advanced Permission Overrides", rows);
    Ok(())
}

/// Relationship lists use only members already cached in this guild.
#[cfg(plugin = "ServerInfo")]
pub async fn people(guild: u64) -> Result<Vec<Item>, String> {
    use std::collections::{HashSet, HashMap};
    let query = format!("SELECT substr(k, 22) AS member_id FROM members WHERE k LIKE '{guild:020}:%' LIMIT 10000");
    let members: HashSet<u64> = net::column(&query, &[]).await?.iter().filter_map(|id| id.parse().ok()).collect();
    let relations = net::column("SELECT CAST(v AS TEXT) AS relationship FROM relationships", &[]).await?;
    let mut groups: HashMap<u64, Vec<(u64, String, String)>> = HashMap::new();
    let mut seen = HashSet::new();
    for value in relations {
        let Some(value) = Value::parse(&value) else { continue };
        let Some(user) = id(&value, "id").or_else(|| value.get("user").and_then(|user| id(&user, "id"))) else { continue };
        let kind = id(&value, "type").unwrap_or(0);
        if !matches!(kind, 1 | 2 | 5) || !members.contains(&user) || !seen.insert((kind, user)) { continue }
        let query = format!("SELECT CAST(v AS TEXT) FROM users WHERE k IN ('{user:020}', '{user}')");
        let person = net::column(&query, &[]).await.ok().and_then(|rows| Value::parse(rows.first()?));
        let username = person.as_ref().and_then(|person| word(person, "username")).unwrap_or_else(|| user.to_string());
        let display = person.as_ref().and_then(|person| crate::state::shown(person)).unwrap_or_else(|| username.clone());
        groups.entry(kind).or_default().push((user, username, display));
    }
    let sort = crate::state::text(crate::catalog::F::ServerInfo, "sorting");
    let mut items = vec![Item::Line("Friends, blocked and ignored users below are among locally loaded members only. Mutual-user tabs and profile popouts are unavailable.".into())];
    for (kind, label) in [(1, "Friends"), (2, "Blocked Users"), (5, "Ignored Users")] {
        let mut users = groups.remove(&kind).unwrap_or_default();
        if sort != "none" { users.sort_by_key(|(_, username, display)| if sort == "username" { username.to_lowercase() } else { display.to_lowercase() }); }
        items.push(Item::Heading(format!("{label} · {} loaded", users.len())));
        for (user, _, display) in users.into_iter().take(300) {
            items.push(Item::Row(display, vec![("Copy ID", Act::Copy(user.to_string()))]));
        }
    }
    Ok(items)
}
