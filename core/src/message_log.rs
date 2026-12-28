//! Bounded session-only text history. Never reads disk or fetches message history.

use std::collections::VecDeque;

pub const LIMIT: usize = 200;
pub const TEXT_LIMIT: usize = 4000;

#[derive(Clone, Debug)]
pub struct Message {
    pub id: u64,
    pub channel: u64,
    pub guild: Option<u64>,
    pub author: u64,
    pub bot: bool,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub message: Message,
    pub after: Option<String>,
    pub at: u64,
}

#[derive(Default)]
pub struct Log {
    owner: u64,
    seen: VecDeque<Message>,
    pub entries: VecDeque<Entry>,
}

#[derive(Default)]
pub struct Ignore {
    pub bots: bool,
    pub myself: bool,
    pub my_edits: bool,
    pub users: Vec<u64>,
    pub channels: Vec<u64>,
    pub guilds: Vec<u64>,
}

fn bounded(text: &str) -> String { text.chars().take(TEXT_LIMIT).collect() }

impl Ignore {
    pub fn excludes(&self, message: &Message, owner: u64, edit: bool) -> bool {
        (self.bots && message.bot) || ((self.myself || (edit && self.my_edits)) && message.author == owner)
            || self.users.contains(&message.author) || self.channels.contains(&message.channel)
            || message.guild.is_some_and(|guild| self.guilds.contains(&guild))
    }
}

impl Log {
    pub fn account(&mut self, owner: u64) {
        if self.owner != owner || owner == 0 { self.clear(); self.owner = owner; }
    }

    pub fn clear(&mut self) { self.seen.clear(); self.entries.clear(); }

    pub fn forget(&mut self, channel: u64, id: u64) {
        self.seen.retain(|m| (m.channel, m.id) != (channel, id));
        self.entries.retain(|e| (e.message.channel, e.message.id) != (channel, id));
    }

    pub fn observe(&mut self, mut message: Message, ignore: &Ignore) {
        if self.owner == 0 || ignore.excludes(&message, self.owner, false) { return; }
        // A replayed create must not silently overwrite the version observed before an edit.
        if self.seen.iter().any(|m| (m.channel, m.id) == (message.channel, message.id)) { return; }
        message.text = bounded(&message.text);
        self.seen.push_back(message);
        while self.seen.len() > LIMIT { self.seen.pop_front(); }
    }

    pub fn can_keep(&self, channel: u64, id: u64, ignore: &Ignore) -> bool {
        self.seen.iter().any(|message| (message.channel, message.id) == (channel, id) && !ignore.excludes(message, self.owner, false))
    }

    pub fn change(&mut self, channel: u64, id: u64, after: Option<&str>, at: u64, enabled: bool, ignore: &Ignore) {
        let Some(index) = self.seen.iter().position(|m| (m.channel, m.id) == (channel, id)) else { return; };
        let before = self.seen[index].clone();
        let after = after.map(bounded);
        let changed = after.as_ref().is_none_or(|text| *text != before.text);
        if changed && enabled && !ignore.excludes(&before, self.owner, after.is_some()) {
            self.entries.push_back(Entry { message: before, after: after.clone(), at });
            while self.entries.len() > LIMIT { self.entries.pop_front(); }
        }
        // Advance the snapshot even if edit logging is off, so deletion logs show the latest text.
        match after {
            Some(text) => self.seen[index].text = text,
            None => { self.seen.remove(index); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn message(id: u64) -> Message { Message { id, channel: 10, guild: Some(20), author: 2, bot: false, text: "original".into() } }
    fn log() -> Log { let mut log=Log::default();log.account(1);log }
    #[test]
    fn edits_deletes_duplicates_and_uncached_messages() {
        let mut log=log();let ignore=Ignore::default();
        log.observe(message(3),&ignore);
        log.change(10,3,Some("edited"),1,true,&ignore);
        log.change(10,3,Some("edited"),2,true,&ignore);
        log.change(10,3,None,3,true,&ignore);
        log.change(10,99,None,3,true,&ignore);
        assert_eq!(log.entries.len(),2);
        assert_eq!(log.entries[0].message.text,"original");
        assert_eq!(log.entries[0].after.as_deref(),Some("edited"));
        assert_eq!(log.entries[1].message.text,"edited");
        assert!(log.entries[1].after.is_none());
    }
    #[test]
    fn filters_and_disabled_edits_do_not_leak_old_versions() {
        let mut log=log();let mut ignore=Ignore::default();ignore.bots=true;
        let mut bot=message(4);bot.bot=true;log.observe(bot,&ignore);assert!(log.seen.is_empty());
        log.observe(message(3),&ignore);log.change(10,3,Some("latest"),1,false,&ignore);
        log.change(10,3,None,2,true,&ignore);assert_eq!(log.entries[0].message.text,"latest");
        for filter in [Ignore{users:vec![2],..Default::default()},Ignore{channels:vec![10],..Default::default()},Ignore{guilds:vec![20],..Default::default()}] {
            log.clear();log.observe(message(3),&filter);assert!(log.seen.is_empty());
        }
        let mut own=message(5);own.author=1;ignore.my_edits=true;log.observe(own,&ignore);
        log.change(10,5,Some("new own"),1,true,&ignore);assert!(log.entries.is_empty());
        log.change(10,5,None,2,true,&ignore);assert_eq!(log.entries.len(),1);
    }
    #[test]
    fn bounds_unicode_and_account_changes_clear_everything() {
        let mut log=log();let ignore=Ignore::default();
        for id in 0..LIMIT as u64+10 { let mut item=message(id);item.text="❄".repeat(TEXT_LIMIT+50);log.observe(item,&ignore);log.change(10,id,Some("new"),id,true,&ignore); }
        assert_eq!(log.seen.len(),LIMIT);assert_eq!(log.entries.len(),LIMIT);
        assert_eq!(log.entries.back().unwrap().message.text.chars().count(),TEXT_LIMIT);
        log.account(9);assert!(log.seen.is_empty() && log.entries.is_empty());
        log.observe(message(1),&ignore);log.forget(10,1);assert!(log.seen.is_empty());
        log.account(0);log.observe(message(1),&ignore);assert!(log.seen.is_empty());
    }
}
