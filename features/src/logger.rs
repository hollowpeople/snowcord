//! MessageLogger behavior adapted from Vencord/Illegalcord (GPL-3.0-or-later).
//! Copyright (c) 2024 Vendicated and contributors.

use std::{collections::VecDeque, fmt::Write};

use command_core::message_log::{LIMIT, Ignore, Log, Message};
use crate::{
    catalog::F,
    state::{self, Verdict, flag, id, ids, me, redraw, with},
    sunbird::plugin::{
        gateway::Payload, host, json::Value, rewrite::{self, Destination}, stores::drawn_message,
        ui::{self, Piece, Rendered},
    },
};

const LOGGER: F = F::MessageLogger;
const RED: u32 = 0xfff2_3f43;

#[derive(Default)]
pub struct Inline {
    owner: u64,
    log: Log,
    kept: VecDeque<(u64, u64, Option<u64>)>,
}

fn ignore() -> Ignore {
    Ignore {
        bots: flag(LOGGER, "ignoreBots"),
        myself: flag(LOGGER, "ignoreSelf"),
        my_edits: flag(LOGGER, "ignoreSelfEdits"),
        users: ids(LOGGER, "ignoreUsers"),
        channels: ids(LOGGER, "ignoreChannels"),
        guilds: ids(LOGGER, "ignoreGuilds"),
    }
}

// The destination API can read an unambiguous account without a source event only
// when one account is active. Never retain a row from a parallel account's store.
fn destination() -> Option<Destination> {
    let owner = me();
    let target = rewrite::destination_for(None).filter(|target| target.front == owner && owner != 0);
    with(|s| {
        let inline = &mut s.message_log;
        if inline.owner != owner {
            *inline = Inline { owner, ..Inline::default() };
        }
        inline.log.account(owner);
    });
    target
}

// This replays a local delete through the native handler without a server request.
fn remove(target: Destination, (channel, message, guild): (u64, u64, Option<u64>)) {
    let mut json = format!(r#"{{"id":"{message}","channel_id":"{channel}""#);
    if let Some(guild) = guild {
        let _ = write!(json, r#","guild_id":"{guild}""#);
    }
    json.push('}');
    if rewrite::enqueue_for(target, "MESSAGE_DELETE", &json).is_err() {
        state::warn("Message Logger couldn't remove a retained row. Reload the channel to refresh it.");
    }
}

pub fn clear() {
    let target = destination();
    let kept = with(|s| {
        s.message_log.log.clear();
        std::mem::take(&mut s.message_log.kept)
    });
    if let Some(target) = target {
        for row in kept {
            remove(target, row);
        }
    }
    redraw(LOGGER, None);
}

fn observe(json: &Value, message: u64, channel: u64, guild: Option<u64>) {
    if id(json, "flags").unwrap_or(0) & 64 != 0 || !matches!(id(json, "type").unwrap_or(0), 0 | 19) {
        return;
    }
    let Some(author) = json.get("author") else { return };
    let Some(author_id) = id(&author, "id") else { return };
    let bot = author.get("bot").and_then(|value| value.boolean()).unwrap_or(false);
    let text = json.get("content").and_then(|value| value.text()).unwrap_or_default();
    let ignore = ignore();
    with(|s| s.message_log.log.observe(Message { id: message, channel, guild, author: author_id, bot, text }, &ignore));
}

pub fn event(payload: &Payload) {
    let place = ui::current_place();
    let Some(channel) = payload.channel().filter(|channel| Some(*channel) == place.channel) else { return };
    let Some(message) = payload.id() else { return };
    if destination().is_none() {
        return;
    }
    match payload.event().as_str() {
        "MESSAGE_CREATE" => observe(&payload.json(), message, channel, place.guild),
        "MESSAGE_UPDATE" => {
            if let Some(text) = payload.content() {
                let ignore = ignore();
                let enabled = flag(LOGGER, "logEdits");
                let now = host::now();
                with(|s| s.message_log.log.change(channel, message, Some(&text), now, enabled, &ignore));
                if enabled {
                    redraw(LOGGER, Some(message));
                }
            }
        }
        _ => {}
    }
}

pub fn rewrite(payload: &Payload) -> Verdict {
    let place = ui::current_place();
    let Some(channel) = payload.channel().filter(|channel| Some(*channel) == place.channel) else { return Verdict::Keep };
    let Some(target) = destination() else { return Verdict::Keep };
    if !flag(LOGGER, "logDeletes") || with(|s| s.marks.is_empty()) {
        return Verdict::Keep;
    }

    let ignore = ignore();
    let keep = |message| {
        with(|s| s.message_log.kept.iter().any(|row| (row.0, row.1) == (channel, message))
            || s.message_log.log.can_keep(channel, message, &ignore))
    };
    let (retained, verdict) = match payload.event().as_str() {
        "MESSAGE_DELETE" => {
            let Some(message) = payload.id().filter(|&message| keep(message)) else { return Verdict::Keep };
            (vec![message], Verdict::Drop)
        }
        "MESSAGE_DELETE_BULK" => {
            let json = payload.json();
            let ids = state::list(&json, "ids");
            // Discord bulk deletes have at most 100 IDs. Leave malformed events alone.
            if ids.len() > 100 {
                return Verdict::Keep;
            }
            let mut retained = Vec::new();
            let mut remaining = Vec::new();
            for value in ids {
                let Some(message) = value.unsigned() else { return Verdict::Keep };
                if keep(message) {
                    retained.push(message);
                } else {
                    remaining.push(value.to_text());
                }
            }
            if retained.is_empty() {
                return Verdict::Keep;
            }
            if remaining.is_empty() {
                (retained, Verdict::Drop)
            } else {
                if !json.set("ids", &format!("[{}]", remaining.join(","))) {
                    return Verdict::Keep;
                }
                (retained, Verdict::Keep)
            }
        }
        _ => return Verdict::Keep,
    };

    for message in retained {
        let evicted = with(|s| {
            let inline = &mut s.message_log;
            if inline.kept.iter().any(|row| (row.0, row.1) == (channel, message)) {
                return None;
            }
            inline.log.change(channel, message, None, 0, false, &ignore);
            inline.kept.push_back((channel, message, place.guild));
            if inline.kept.len() <= LIMIT {
                return None;
            }
            let row = inline.kept.pop_front()?;
            inline.log.forget(row.0, row.1);
            Some(row)
        });
        if let Some(row) = evicted {
            remove(target, row);
            redraw(LOGGER, Some(row.1));
        }
        redraw(LOGGER, Some(message));
    }
    verdict
}

pub fn render(place: &str, message: u64) -> Option<Rendered> {
    let channel = ui::current_place().channel?;
    destination()?;
    let deleted = with(|s| s.message_log.kept.iter().any(|row| (row.0, row.1) == (channel, message)));
    match place {
        "message-content" if deleted => Some(Rendered {
            tint: Some(RED),
            pieces: vec![Piece { text: "Deleted".into(), color: Some(RED), icons: vec![] }],
        }),
        "message-row" if deleted => Some(Rendered { tint: Some(0x24f2_3f43), pieces: vec![] }),
        "message-edits" if flag(LOGGER, "logEdits") => {
            let mut pieces = with(|s| s.message_log.log.entries.iter().rev()
                .filter(|entry| (entry.message.channel, entry.message.id) == (channel, message) && entry.after.is_some())
                .take(4)
                .map(|entry| Piece { text: entry.message.text.clone(), color: None, icons: vec![] })
                .collect::<Vec<_>>());
            pieces.reverse();
            (!pieces.is_empty()).then_some(Rendered { tint: None, pieces })
        }
        "message-content" => {
            // Catch rows already in chat when the plugin was enabled or history is opened.
            if let Some(row) = drawn_message(message) {
                let json = row.json();
                if id(&json, "channel_id") == Some(channel) {
                    observe(&json, message, channel, ui::current_place().guild);
                }
            }
            None
        }
        _ => None,
    }
}
