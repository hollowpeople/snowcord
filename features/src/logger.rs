//! MessageLogger behavior adapted from Vencord/Illegalcord (GPL-3.0-or-later).
//! Copyright (c) 2024 Vendicated and contributors. Phoenix session-log UI by Snowcord contributors.

use command_core::message_log::{Ignore, Message};
use crate::{catalog::F, pages::{self, Act, Item}, state::{self, flag, id, ids, me, short, with}, sunbird::plugin::{gateway::Payload, host, ui}};

fn ignore() -> Ignore {
    Ignore { bots: flag(F::MessageLogger,"ignoreBots"), myself: flag(F::MessageLogger,"ignoreSelf"), my_edits: flag(F::MessageLogger,"ignoreSelfEdits"),
        users: ids(F::MessageLogger,"ignoreUsers"), channels: ids(F::MessageLogger,"ignoreChannels"), guilds: ids(F::MessageLogger,"ignoreGuilds") }
}

pub fn clear() { with(|s| s.message_log.clear()); }

pub fn event(payload: &Payload) {
    let owner=me();
    with(|s| s.message_log.account(owner));
    let place=ui::current_place();
    let Some(channel)=payload.channel().filter(|channel| Some(*channel)==place.channel) else {return;};
    if owner==0 {return;}
    let json=payload.json();
    // Ephemeral/system payloads and attachments are never retained.
    if id(&json,"flags").unwrap_or(0) & 64 != 0 { return; }
    let ignore=ignore();
    let (edits,deletes)=(flag(F::MessageLogger,"logEdits"),flag(F::MessageLogger,"logDeletes"));
    match payload.event().as_str() {
        "MESSAGE_CREATE" => {
            let (Some(message_id),Some(author),Some(text))=(payload.id(),json.get("author").and_then(|a| id(&a,"id")),payload.content()) else {return;};
            if id(&json,"type").unwrap_or(0) != 0 {return;}
            let bot=json.get("author").and_then(|a|a.get("bot")).and_then(|v|v.boolean()).unwrap_or(false);
            with(|s|s.message_log.observe(Message{id:message_id,channel,guild:place.guild,author,bot,text},&ignore));
        }
        "MESSAGE_UPDATE" => {
            // Embed-only updates carry no content and must not be interpreted as deletions/edits.
            if let (Some(id),Some(text))=(payload.id(),payload.content()) {
                with(|s|s.message_log.change(channel,id,Some(&text),host::now(),edits,&ignore));
            }
        }
        "MESSAGE_DELETE" => if let Some(id)=payload.id() {
            with(|s|s.message_log.change(channel,id,None,host::now(),deletes,&ignore));
        },
        "MESSAGE_DELETE_BULK" => {
            let ids=state::list(&json,"ids");
            for value in ids.iter().take(1000) {
                if let Some(id)=value.unsigned() {
                    with(|s|s.message_log.change(channel,id,None,host::now(),deletes,&ignore));
                }
            }
        }
        _=>{}
    }
}

pub fn show(page: usize) {
    with(|s|s.message_log.account(me()));
    let entries=with(|s|s.message_log.entries.iter().rev().cloned().collect::<Vec<_>>());
    let page=page.min(entries.len().saturating_sub(1)/20);
    let mut items=vec![Item::Line("Session-only text history for messages observed in the open channel while enabled. No recovery of earlier messages, attachments or inline restoration.".into())];
    items.push(Item::Line("Inline restoration is not implemented: this port uses a separate log page, without native chat-store/rendering integration. Attachments are not retained because there is no attachment cache or download handling.".into()));
    items.push(Item::Row(format!("{} logged changes - page {}",entries.len(),page+1),vec![("Clear Message Log",Act::ClearMessageLogs)]));
    if entries.is_empty() {items.push(Item::Line("No edited or deleted messages have been observed yet.".into()));}
    for entry in entries.iter().skip(page*20).take(20) {
        let kind=if entry.after.is_some(){"Edited"}else{"Deleted"};
        items.push(Item::Heading(format!("{kind} - user {} - channel {} - {} ms",entry.message.author,entry.message.channel,entry.at)));
        items.push(Item::Line(format!("Before: {}",short(&entry.message.text,500))));
        if let Some(after)=&entry.after {items.push(Item::Line(format!("After: {}",short(after,500))));}
        let copy=format!("{kind} message {} in channel {}\nBefore: {}{}",entry.message.id,entry.message.channel,entry.message.text,
            entry.after.as_ref().map(|text|format!("\nAfter: {text}")).unwrap_or_default());
        items.push(Item::Row("Local history only".into(),vec![("Copy",Act::Copy(copy))]));
    }
    let mut buttons=vec![];
    if page>0 {buttons.push(("Previous",false,Act::MessageLogs(page-1)));}
    if (page+1)*20<entries.len() {buttons.push(("Next",false,Act::MessageLogs(page+1)));}
    if !buttons.is_empty(){items.push(Item::Buttons(buttons));}
    pages::open("Message Logger",items);
}
