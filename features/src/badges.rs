//! Only use badge data already available in Discord. See the bundled artwork manifest.
use crate::{catalog::F, net, state::{flag, id, list, number, redraw, with, word},
    sunbird::plugin::{json::Value, ui::{Glyph, GlyphArt, Piece, Rendered}}};

const FEATURE: F = F::ShowBadgesInChat;
const PREMIUM: &str = "43aa87a32b12a410943ab55ccf290b34";
const FLAGS: &[(u32, &str)] = &[
    (0, "5e74e9b61934fc1f67c65515d1f7e60d"),
    (1, "3f9748e53446a137a052f3454e2de41e"),
    (18, "fee1624003e2fee35cb398e125dc479b"),
    (2, "bf01d1073931f921909045f3a39fd264"),
    (6, "8a88d63823d8a71cd5e390baa45efa02"),
    (7, "011940fd013da3f7fb926e4a1cd2e618"),
    (8, "3aa41de486fa12454c3761e8e223442e"),
    (3, "2717692c7dca7289b35297368a940dd0"),
    (14, "848f79194d4be5ff5f81505cbd0ce1e6"),
    (22, "6bdc42827a38498929a4920da12695d9"),
    (17, "6df5892e0f35b051f8b61eace34f4967"),
    (9, "7060786766c9c840eb3019e725d2b358"),
];

pub fn author(who: &Value, cached: bool) {
    let Some(user) = id(who, "id") else { return };
    let flags = id(who, "public_flags").or_else(|| id(who, "flags"));
    let premium = id(who, "premium_type");
    let changed = with(|s| {
        let mut changed = false;
        for (map, value) in [(&mut s.flags, flags), (&mut s.premiums, premium)] {
            if let Some(value) = value
                && (!cached || !map.contains_key(&user)) && map.insert(user, value) != Some(value)
            { changed = true; }
        }
        changed
    });
    if changed { redraw(FEATURE, Some(user)); }
}

pub async fn cached_user(user: u64) {
    let query = format!("SELECT json_object('id','{user}','public_flags',json_extract(CAST(v AS TEXT),'$.public_flags'),'premium_type',json_extract(CAST(v AS TEXT),'$.premium_type')) FROM users WHERE k IN ('{user:020}', '{user}')");
    if let Some(who) = net::column(&query, &[]).await.ok().and_then(|rows| Value::parse(rows.first()?)) {
        author(&who, true);
    }
}

pub fn profile(json: &Value) {
    let Some(who) = json.get("user") else { return };
    let Some(user) = id(&who, "id") else { return };
    author(&who, false);
    let badges = list(json, "badges").into_iter().filter_map(|b| {
        let hash = word(&b, "icon")?;
        if !matches!(hash.len(), 32 | 64) || !hash.bytes().all(|c| c.is_ascii_hexdigit()) { return None }
        Some((word(&b, "id")?, hash))
    }).collect();
    with(|s| {
        if let Some(premium) = id(json, "premium_type") { s.premiums.insert(user, premium); }
        s.profile_badges.insert(user, badges);
    });
    redraw(FEATURE, Some(user));
}

pub fn render(user: u64) -> Option<Rendered> {
    let (flags, premium, loaded) = with(|s| (s.flags.get(&user).copied().unwrap_or(0),
        s.premiums.get(&user).copied().unwrap_or(0), s.profile_badges.get(&user).cloned().unwrap_or_default()));
    let mut icons = Vec::new();
    let mut nitro = matches!(premium, 1..=3).then(|| PREMIUM.to_owned());
    for (name, hash) in loaded {
        if name.starts_with("premium_tenure_") {
            nitro = Some(hash);
        } else if name == "premium" || hash == PREMIUM || hash == "2ba85e8026a8614b640c2837bcdfe21b" {
            if nitro.as_deref().is_none_or(|h| h == PREMIUM) { nitro = Some(hash); }
        } else if !icons.contains(&hash) { icons.push(hash); }
    }
    for &(bit, hash) in FLAGS {
        if flags & (1 << bit) != 0 && !icons.iter().any(|h| h == hash) { icons.push(hash.to_owned()); }
    }
    if !flag(FEATURE, "showDiscordProfile") { icons.clear(); }
    if flag(FEATURE, "showDiscordNitro") && let Some(hash) = nitro {
        let first = number(FEATURE, "DiscordNitroPosition") < number(FEATURE, "DiscordProfilePosition");
        icons.insert(if first { 0 } else { icons.len() }, hash);
    }
    if icons.is_empty() { return None }
    let pieces = icons.chunks(8).map(|group| Piece {
        text: String::new(), color: None,
        icons: group.iter().map(|hash| Glyph {
            art: GlyphArt::Svg("<svg/>".into()), color: None,
            uri: Some(format!("https://cdn.discordapp.com/badge-icons/{hash}.png")),
        }).collect(),
    }).collect();
    Some(Rendered { pieces, tint: None })
}
