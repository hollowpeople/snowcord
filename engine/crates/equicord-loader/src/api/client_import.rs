// Reads which plugins another client had on, and turns the same ones on here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::settings_model::{self, Literal};
use crate::plugins::Plugin;

// Names a plugin had, or has in another client. The first name in the list with settings gives them.
const OLD_NAMES: [(&str, &[&str]); 32] = [
    ("AlwaysExpandRoles", &["ShowAllRoles"]),
    ("BetterActivities", &["MemberListActivities"]),
    ("BetterForwards", &["ForwardAnywhere"]),
    ("ClipsEnhancements", &["TimelessClips"]),
    ("CursorBuddy", &["Oneko", "oneko"]),
    ("CustomCommands", &["MessageTags"]),
    ("CustomStreamPreview", &["CustomStreamTopQ", "CustomStreamPreviewPlus"]),
    ("DiscordHardened", &["WebCordHardened"]),
    ("EditUsers", &["EditEverything"]),
    ("EquicordToolbox", &["VencordToolbox", "TestcordToolbox"]),
    ("ExpressionManager", &["ExpressionCloner", "EmoteCloner"]),
    ("FavoriteAnything", &["FavouriteAnything"]),
    ("FullSearchContext", &["SearchReply"]),
    ("GhostClient", &["DiscreetMode"]),
    ("GifProviderSwitcher", &["TenorGifSearch"]),
    ("HideMedia", &["HideAttachments"]),
    ("LimitlessScreenshare", &["LimitlessScreenshareBadges"]),
    ("MoreCommands", &["FriendCloud", "GifRoulette", "ImgToGif", "MoreKaomoji"]),
    ("MoreQuickReactions", &["BetterQuickReact"]),
    ("MusicControls", &["SpotifyControls"]),
    ("MusicRichPresence", &["LastFMRichPresence"]),
    ("RepeatMessages", &["RepeatMessage"]),
    ("ReplaceGoogleSearch", &["Search"]),
    (
        "RichPresence",
        &["AudioBookShelfRichPresence", "GensokyoRadioRPC", "JellyfinRichPresence", "StatsfmPresence", "TosuRPC"],
    ),
    ("SortFriends", &["SortFriendRequests"]),
    ("StreamerModeOn", &["StreamerModeOnStream"]),
    ("StreamProofEnhanched", &["StreamProof"]),
    ("TranslatePlus", &["Translate+"]),
    ("UserMessagesPronouns", &["PronounDB"]),
    ("VcNarrator", &["VcNarratorCustom"]),
    ("ViewRaw", &["ViewRawVariant"]),
    ("VoiceMessagesInBackground", &["AudioInBackground"]),
];

// Plugins that became a setting of another one.
const NOW_SETTINGS: [(&str, &str, &str); 7] = [
    ("NoAppsAllowed", "MoreUserTags", "noAppsAllowed"),
    ("AmITyping", "TypingTweaks", "amITyping"),
    ("NoBulletPoints", "EquiTweaks", "noBulletPoints"),
    ("NoModalAnimation", "EquiTweaks", "noModalAnimation"),
    ("GuildTagSettings", "EquiTweaks", "disableAdoptTagPrompt"),
    ("ShowAllBadges", "EquiTweaks", "showAllBadges"),
    ("GifPickerTyping", "EquiTweaks", "gifPickerTyping"),
];

// BetterDiscord's plugins are other people's code, so these do about the same and take no settings.
const BETTER_DISCORD: [(&str, &str); 16] = [
    ("AutoDNDOnGame", "AutoDNDWhilePlaying"),
    ("BetterVolume", "VolumeBooster"),
    ("CallTimeCounter", "CallTimer"),
    ("CharCounter", "CharacterCounter"),
    ("ChatFilter", "BlockKeywords"),
    ("CompleteTimestamps", "CustomTimestamps"),
    ("CustomStatusPresets", "StatusPresets"),
    ("DoNotTrack", "NoTrack"),
    ("GoogleTranslateOption", "Translate"),
    ("InvisibleTyping", "SilentTyping"),
    ("MessageLoggerV2", "MessageLogger"),
    ("RemoveBlockedUsers", "NoBlockedMessages"),
    ("RevealAllSpoilersOption", "RevealAllSpoilers"),
    ("ServerFolders", "BetterFolders"),
    ("ServerHider", "HideServers"),
    ("VoiceActivity", "UserVoiceShow"),
];

// What the other clients list beside their plugins: parts of themselves, and fixes for the web page.
const INTERNAL: [&str; 18] = [
    "BlockPhoenix",
    "ConcatenatedComponentExtractor",
    "ConcatenatedModules",
    "DevCompanion",
    "DisableDeepLinks",
    "EquibopStreamFixes",
    "FixCdnImageReload",
    "FixDiscordCss",
    "FixInvalidDate",
    "FixVideoFilterAssets",
    "HoverPerformance",
    "PhilsPluginLibrary",
    "VesktopPatches",
    "WebContextMenus",
    "WebKeybinds",
    "WebPWA",
    "WebScreenShare",
    "WebScreenShareFixes",
];

// Listed here, but they do nothing in Phoenix (scripts/pluginlist.py says why).
const DO_NOTHING: [&str; 3] = ["F8Break", "NoDevtoolsWarning", "ReactErrorDecoder"];

/// The settings of each plugin in a file, with whether it was on under `enabled`.
type Saved = BTreeMap<String, Map<String, Value>>;

#[derive(Default)]
pub struct Plan {
    pub turn_on: Vec<&'static Plugin>,
    pub already: usize,
    pub left_off: Vec<&'static str>,
    pub missing: Vec<String>,
    settings: Map<String, Value>,
}

pub struct Client {
    pub name: String,
    pub path: PathBuf,
}

fn is_on(settings: &Map<String, Value>) -> bool {
    settings.get("enabled") == Some(&Value::Bool(true))
}

fn plain(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

// A settings.json or backup of Vencord and what is built on it, the flat settings.json of Equicord-2 and Snowcord, or
// BetterDiscord's plugins.json.
fn saved(json: &Value) -> Option<Saved> {
    let root = json.get("settings").unwrap_or(json).as_object()?;
    let mut flat = BTreeMap::new();
    if let Some(plugins) = root.get("plugins").and_then(Value::as_object) {
        for (name, settings) in plugins.iter().filter(|(name, _)| !name.contains('.')) {
            for (key, value) in settings.as_object().into_iter().flatten() {
                flat.insert(format!("plugins.{name}.{key}"), value.clone());
            }
        }
    } else if root.keys().any(|key| key.starts_with("plugins.") && key.ends_with(".enabled")) {
        flat.extend(root.iter().map(|(key, value)| (key.clone(), value.clone())));
    } else if !root.is_empty() && root.values().all(Value::is_boolean) {
        for (name, on) in root.iter().filter(|(name, _)| !name.contains('.')) {
            let name = BETTER_DISCORD.iter().find(|(old, _)| old == name).map_or(name.as_str(), |(_, new)| *new);
            flat.insert(format!("plugins.{name}.enabled"), on.clone());
        }
    } else {
        return None;
    }
    settings_model::merge_old_plugins(&mut flat);
    let mut saved = Saved::new();
    for (key, value) in settings_model::renamed(flat) {
        if let Some((name, key)) = key.strip_prefix("plugins.").and_then(|key| key.split_once('.')) {
            saved.entry(name.to_owned()).or_default().insert(key.to_owned(), value);
        }
    }
    // merge_old_plugins put these into BetterYouTubeEmbeds.
    saved.retain(|name, _| !matches!(name.as_str(), "FixYoutubeEmbeds" | "YoutubeAdblock"));
    rename(&mut saved);
    Some(saved)
}

fn rename(saved: &mut Saved) {
    for (new, old_names) in OLD_NAMES {
        let old: Vec<_> = old_names.iter().filter_map(|old| saved.remove(*old)).collect();
        if old.is_empty() || saved.contains_key(new) {
            continue;
        }
        let on = old.iter().any(is_on);
        let mut settings = old.into_iter().next().unwrap_or_default();
        settings.insert("enabled".to_owned(), on.into());
        saved.insert(new.to_owned(), settings);
    }
    for (old, new, setting) in NOW_SETTINGS {
        if saved.remove(old).is_some_and(|settings| is_on(&settings)) {
            let settings = saved.entry(new.to_owned()).or_default();
            settings.insert("enabled".to_owned(), true.into());
            settings.insert(setting.to_owned(), true.into());
        }
    }
}

/// What an import of `json` would do, or `None` when it isn't a client's plugin list. `one_by_one` stay off.
pub fn plan(json: &Value, plugins: &[&'static Plugin], one_by_one: &[&str]) -> Option<Plan> {
    let saved = saved(json)?;
    let mut plan = Plan::default();
    let mut seen = BTreeSet::new();
    for (name, settings) in saved.iter().filter(|(_, settings)| is_on(settings)) {
        if INTERNAL.contains(&name.as_str()) || name.starts_with("WebRichPresence") {
            continue;
        }
        // Clients spell some names their own way, such as petpet.
        let found = plugins.iter().find(|plugin| plugin.name == name).or_else(|| {
            plugins
                .iter()
                .find(|plugin| plain(plugin.name) == plain(name) && !saved.contains_key(plugin.name))
        });
        let Some(&plugin) = found.filter(|plugin| !DO_NOTHING.contains(&plugin.name)) else {
            if !name.ends_with("API") {
                plan.missing.push(name.clone());
            }
            continue;
        };
        if plugin.required || !seen.insert(plugin.name) {
            continue;
        }
        if plugin.enabled() {
            plan.already += 1;
        } else if one_by_one.contains(&plugin.name) {
            plan.left_off.push(plugin.name);
        } else {
            plan.turn_on.push(plugin);
            plan.settings.insert(plugin.name.to_owned(), Value::Object(settings.clone()));
        }
    }
    Some(plan)
}

impl Plan {
    /// Saves everything in one write, and only then tells the plugins.
    pub fn apply(&self) -> std::io::Result<()> {
        let keys = |enabled: bool| {
            self.settings.iter().flat_map(move |(name, settings)| {
                settings
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter(move |(key, _)| (*key == "enabled") == enabled)
                    .map(move |(key, _)| (format!("plugins.{name}.{key}"), Literal::Custom("null")))
            })
        };
        // A plugin starts with its settings, so they come first.
        settings_model::import(&json!({ "plugins": self.settings }), keys(false).chain(keys(true))).map(|_| ())
    }
}

/// Where clients keep their settings: a folder for each client in one of these.
pub fn roots() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        [var("APPDATA"), var("LOCALAPPDATA")].into_iter().flatten().collect()
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support")).into_iter().collect()
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config"))).into_iter().collect()
    }
}

fn shown_name(folder: &str) -> String {
    match folder {
        // Illegalcord keeps its settings in Equicord's folder.
        "Equicord" => "Equicord or Illegalcord".to_owned(),
        "vesktop" => "Vesktop".to_owned(),
        "equibop" => "Equibop".to_owned(),
        _ => folder.to_owned(),
    }
}

/// The files in `roots` that may be a client's plugin list, without `own`, this client's folder.
pub fn clients(roots: &[PathBuf], own: &Path) -> Vec<Client> {
    let mut clients = Vec::new();
    for folder in roots.iter().filter_map(|root| std::fs::read_dir(root).ok()).flatten().flatten() {
        let (dir, name) = (folder.path(), folder.file_name().to_string_lossy().into_owned());
        if dir == own {
            continue;
        }
        let mut add = |name: String, path: PathBuf| {
            if path.is_file() {
                clients.push(Client { name, path });
            }
        };
        if name == "BetterDiscord" {
            for (channel, shown) in [("stable", "BetterDiscord"), ("ptb", "BetterDiscord PTB"), ("canary", "BetterDiscord Canary")] {
                add(shown.to_owned(), dir.join("data").join(channel).join("plugins.json"));
            }
        } else {
            add(shown_name(&name), dir.join("settings").join("settings.json"));
        }
    }
    clients.sort_by_key(|client| client.name.to_lowercase());
    clients
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::settings_model::tests::Home;

    const fn plugin(name: &'static str) -> Plugin {
        Plugin { name, ..Plugin::DEFAULT }
    }

    static PLUGINS: [Plugin; 14] = [
        plugin("NoTrack"),
        plugin("PetPet"),
        plugin("Translate"),
        plugin("TranslatePlus"),
        plugin("MessageLogger"),
        plugin("SnowcordMessageLogger"),
        plugin("CustomCommands"),
        plugin("EquiTweaks"),
        plugin("DiscordLock"),
        plugin("F8Break"),
        plugin("HisakosOptimizations"),
        plugin("SilentTyping"),
        plugin("BetterYouTubeEmbeds"),
        Plugin { name: "Settings", required: true, ..Plugin::DEFAULT },
    ];

    fn planned(json: Value) -> Plan {
        plan(&json, &PLUGINS.iter().collect::<Vec<_>>(), &["DiscordLock"]).unwrap()
    }

    fn names(plan: &Plan) -> Vec<&str> {
        plan.turn_on.iter().map(|plugin| plugin.name).collect()
    }

    #[test]
    fn plugins_that_were_on_come_with_their_settings() {
        let _home = Home::new("client-import");
        settings_model::set("plugins.CustomCommands.enabled", true);
        settings_model::put("plugins.CustomCommands.mine", json!("kept"));
        let plan = planned(json!({
            "useQuickCss": false,
            "plugins": {
                "NoTrack": { "enabled": true, "disableAnalytics": false },
                "CustomCommands": { "enabled": true, "mine": "theirs" },
                "Translate": { "enabled": false, "target": "de" },
                "DiscordLock": { "enabled": true },
                "Settings": { "enabled": true },
                "CommandsAPI": { "enabled": true },
                "WebKeybinds": { "enabled": true },
                "F8Break": { "enabled": true },
                "Stalker": { "enabled": true },
            },
        }));
        assert_eq!(names(&plan), ["NoTrack"]);
        assert_eq!(plan.already, 1);
        assert_eq!(plan.left_off, ["DiscordLock"]);
        assert_eq!(plan.missing, ["F8Break", "Stalker"]);
        plan.apply().unwrap();
        assert_eq!(settings_model::value("plugins.NoTrack.enabled"), Some(json!(true)));
        assert_eq!(settings_model::value("plugins.NoTrack.disableAnalytics"), Some(json!(false)));
        assert_eq!(settings_model::value("plugins.CustomCommands.mine"), Some(json!("kept")));
        for key in ["plugins.Translate.enabled", "plugins.Translate.target", "plugins.DiscordLock.enabled", "useQuickCss"] {
            assert_eq!(settings_model::value(key), None, "{key}");
        }
    }

    #[test]
    fn old_and_other_names_find_their_plugin() {
        let _home = Home::new("client-import-names");
        let plan = planned(json!({ "settings": { "plugins": {
            "Translate+": { "enabled": true },
            "petpet": { "enabled": true },
            "Hisako's Optimizations": { "enabled": true },
            "MessageTags": { "enabled": true, "tagsList": { "a": 1 } },
            "IllegalMessageLogger": { "enabled": true },
            "MessageLoggerEnhanced": { "enabled": true, "ignoreUsers": "1,2" },
            "MessageLogger": { "enabled": false },
            "YoutubeAdblock": { "enabled": true },
            "ShowAllBadges": { "enabled": true },
        } } }));
        assert_eq!(
            names(&plan),
            [
                "BetterYouTubeEmbeds",
                "CustomCommands",
                "EquiTweaks",
                "HisakosOptimizations",
                "MessageLogger",
                "SnowcordMessageLogger",
                "TranslatePlus",
                "PetPet",
            ]
        );
        assert!(plan.missing.is_empty(), "{:?}", plan.missing);
        assert_eq!(plan.settings["CustomCommands"]["tagsList"], json!({ "a": 1 }));
        assert_eq!(plan.settings["MessageLogger"]["saveMessages"], true);
        assert_eq!(plan.settings["MessageLogger"]["blacklistedIds"], "1,2");
        assert_eq!(plan.settings["EquiTweaks"]["showAllBadges"], true);
    }

    #[test]
    fn a_new_name_in_the_file_wins_over_its_old_one() {
        let _home = Home::new("client-import-stale");
        let plan = planned(json!({ "plugins": {
            "MessageTags": { "enabled": true },
            "CustomCommands": { "enabled": false },
            "petpet": { "enabled": true },
            "PetPet": { "enabled": false },
        } }));
        assert!(plan.turn_on.is_empty());
    }

    #[test]
    fn flat_settings_and_better_discord_are_read_too() {
        let _home = Home::new("client-import-flat");
        let flat = planned(json!({ "autoUpdate": true, "plugins.Translate.enabled": true, "plugins.Translate.target": "de" }));
        assert_eq!(names(&flat), ["Translate"]);
        assert_eq!(flat.settings["Translate"]["target"], "de");
        let other = planned(json!({ "InvisibleTyping": true, "Translate": false, "ZeresPluginLibrary": true }));
        assert_eq!(names(&other), ["SilentTyping"]);
        assert_eq!(other.missing, ["ZeresPluginLibrary"]);
        for json in [json!([]), json!({}), json!({ "window": { "x": 1 } }), json!("text"), json!({ "settings": 1 })] {
            assert!(plan(&json, &[], &[]).is_none(), "{json}");
        }
    }

    #[test]
    fn clients_are_found_by_their_files() {
        let home = Home::new("client-import-scan");
        for file in [
            "Vencord/settings/settings.json",
            "Equicord/settings/settings.json",
            "vesktop/settings/settings.json",
            "Nightcord/settings/settings.json",
            "Snowcord/settings/settings.json",
            "BetterDiscord/data/stable/plugins.json",
            "Other/settings.json",
        ] {
            let path = home.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "{}").unwrap();
        }
        let found = clients(&[home.to_path_buf(), home.join("nothing")], &home.join("Snowcord"));
        let names: Vec<_> = found.iter().map(|client| client.name.as_str()).collect();
        assert_eq!(names, ["BetterDiscord", "Equicord or Illegalcord", "Nightcord", "Vencord", "Vesktop"]);
    }

    #[test]
    fn every_new_name_is_a_plugin_here() {
        let bundled = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/plugins")).unwrap();
        let mut known: BTreeSet<String> = bundled
            .flatten()
            .filter_map(|file| std::fs::read_to_string(file.path()).ok())
            .filter_map(|text| Some(text.lines().find_map(|line| line.strip_prefix("// @name "))?.to_owned()))
            .collect();
        known.extend(["EquicordToolbox", "NoTrack"].map(str::to_owned));
        let new = OLD_NAMES.iter().map(|(new, _)| *new);
        let new = new.chain(NOW_SETTINGS.iter().map(|(_, new, _)| *new)).chain(BETTER_DISCORD.iter().map(|(_, new)| *new));
        for name in new.chain(DO_NOTHING) {
            assert!(known.contains(name), "{name}");
        }
        for (_, old) in OLD_NAMES {
            assert!(old.iter().all(|old| !known.contains(*old)), "{old:?}");
        }
    }
}
