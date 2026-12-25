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
