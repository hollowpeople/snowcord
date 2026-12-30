//! Local presentation only. No account edits, message rewrites or network requests.
use command_core::name_changer::NameChanger;
use crate::{catalog::F, state, sunbird::plugin::ui::{self, Piece, Rendered}};

const FEATURE: F = F::NameChanger;

pub async fn load() {
    let me = state::me();
    if me == 0 { return }
    // Cache only our own guild ids with nicknames, never the text of other members.
    use crate::sunbird::plugin::stores::{sql, Cell};
    let query = format!("SELECT substr(k,1,20) FROM members WHERE substr(k,22)='{me:020}' AND coalesce(json_extract(CAST(v AS TEXT), '$.nick'),'') != ''");
    if let Ok(rows) = sql(query, vec![]).await {
        let guilds = rows.rows.iter().filter_map(|row| match row.first()? {
            Cell::Text(id) => id.parse::<u64>().ok(),
            _ => None,
        }).collect();
        state::with(|s| s.nicknames = guilds);
    }
}

pub fn render(user: u64, place: &str) -> Option<Rendered> {
    let me = state::me();
    if user == 0 || user != me { return None }
    let username = state::text(FEATURE, "username");
    let display = state::text(FEATURE, "displayName");
    let replace_nick = state::flag(FEATURE, "overrideNicknames");
    let settings = NameChanger::from_fields(&username, &display, replace_nick)?;
    let nick = ui::current_place().guild.is_some_and(|id| state::with(|s| s.nicknames.contains(&id)));
    let label = settings.label(nick);
    let username = (place == "member-name").then(|| settings.handle()).flatten();
    if label.is_none() && username.is_none() { return None }
    // The host keeps the original piece indices even if a nickname leaves slot 0 empty.
    let part = |value: Option<&str>| Piece { text: value.unwrap_or_default().to_owned(), icons: vec![], color: None };
    let mut pieces = vec![part(label)];
    if username.is_some() { pieces.push(part(username)); }
    Some(Rendered { pieces, tint: None })
}
