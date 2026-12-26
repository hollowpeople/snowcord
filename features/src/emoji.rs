//! Refreshes current-server emoji IDs outside the native autocomplete builder.
use crate::{catalog::F, net, state::{self, id, with}, sunbird::plugin::ui};

pub async fn refresh(force: bool) {
    let mode = state::text(F::NoServerEmojis, "shownEmojis");
    let place = ui::current_place();
    let key = (mode.clone(), place.channel, place.guild);
    if !force && with(|state| state.emoji_place.as_ref() == Some(&key)) { return }
    let old = with(|state| { state.emoji_place = Some(key.clone()); state.emoji_filter.take() });
    drop(old);
    if mode == "all" { return }
    // Restrict custom results while a server's IDs are loading, including channel changes.
    match ui::filter_emoji_completions(None, &[]) {
        Ok(filter) => with(|state| state.emoji_filter = Some(Box::new(filter))),
        Err(why) => { state::warn(&format!("Emoji filtering is unavailable in this client: {why:?}")); return }
    }
    if mode != "currentServer" { return }
    let Some(guild) = place.guild else { return };
    let result = net::read(&format!("/guilds/{guild}/emojis")).await;
    if with(|state| state.emoji_place.as_ref() != Some(&key)) || state::text(F::NoServerEmojis, "shownEmojis") != mode { return }
    let Ok(data) = result else { state::warn("Server emojis could not be loaded; showing Unicode only"); return };
    let ids: Vec<_> = data.items().iter().filter_map(|emoji| id(emoji, "id")).filter(|id| *id != 0).take(10000).collect();
    match ui::filter_emoji_completions(place.channel, &ids) {
        Ok(filter) => { let old = with(|state| state.emoji_filter.replace(Box::new(filter))); drop(old); }
        Err(why) => state::warn(&format!("Server emoji filtering is unavailable: {why:?}")),
    }
}
