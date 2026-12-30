//! Every feature, named after the Illegalcord plugin it stands in for, with its options.

pub enum Kind {
    Text(&'static str),
    Lines(&'static str),
    Secret,
    Number(f64),
    Switch(bool),
    Color(&'static str),
    Pick(&'static [(&'static str, &'static str)]),
}

pub struct Opt {
    pub key: &'static str,
    pub title: &'static str,
    pub kind: Kind,
}

pub struct Feature {
    pub id: F,
    pub key: &'static str,
    pub group: &'static str,
    pub about: &'static str,
    pub options: &'static [Opt],
}

const STEAM: &[(&str, &str)] = &[("online", "Online"), ("away", "Away"), ("invisible", "Invisible"), ("", "Leave it")];

const fn text(key: &'static str, title: &'static str, default: &'static str) -> Opt {
    Opt { key, title, kind: Kind::Text(default) }
}
const fn lines(key: &'static str, title: &'static str, default: &'static str) -> Opt {
    Opt { key, title, kind: Kind::Lines(default) }
}
const fn secret(key: &'static str, title: &'static str) -> Opt {
    Opt { key, title, kind: Kind::Secret }
}
const fn number(key: &'static str, title: &'static str, default: f64) -> Opt {
    Opt { key, title, kind: Kind::Number(default) }
}
const fn switch(key: &'static str, title: &'static str, default: bool) -> Opt {
    Opt { key, title, kind: Kind::Switch(default) }
}
const fn color(key: &'static str, title: &'static str, default: &'static str) -> Opt {
    Opt { key, title, kind: Kind::Color(default) }
}
const fn pick(key: &'static str, title: &'static str, options: &'static [(&'static str, &'static str)]) -> Opt {
    Opt { key, title, kind: Kind::Pick(options) }
}

const STATUSES: &[(&str, &str)] = &[("dnd", "Do Not Disturb"), ("idle", "Idle"), ("online", "Online"), ("invisible", "Invisible")];
const PEOPLE: &str = "People, by id";

macro_rules! features {
    ($($group:literal { $($name:ident $about:literal [$($option:expr),* $(,)?])* })*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u32)]
        pub enum F { $($($name,)*)* }

        pub const LIST: &[Feature] = &[$($(Feature {
            id: F::$name, key: stringify!($name), group: $group, about: $about, options: &[$($option),*],
        },)*)*];
    };
}

features! {
    "What you send" {
        BetterPlusReacts "+:emoji: reacts to the last message, ++:emoji: to the one before it, and so on" []
        SedEnhanced "s/find/replace/flags edits your last message. Flags: g all, i any case, r regular expression" [switch("regex", "Regular expressions unless r is given", false)]
        BetterTimeMention "@time 24m, @time -2 hours, @time 3pm and @time UTC 02:45 become timestamps" []
        UniversalMention "@ and a user id becomes a mention, whoever it is" []
        AtSomeone "@someone mentions a random person who talked in the channel" []
        OpSec "Corrects spelling and punctuation as you send" [
            switch("english", "English", true), switch("italian", "Italian", true), switch("slang", "Spell out slang", false),
            switch("capitals", "Capitalize sentences", true), switch("periods", "End lines with a period", false), lines("custom", "Your own, one word=replacement per line", "")]
        PolishWording "Fixes the grammar of what you send" [
            switch("apostrophes", "Add missing apostrophes", true), switch("expand", "Expand contractions", false), switch("capitals", "Capitalize sentences", false),
            switch("periods", "End lines with a period", false), text("skip", "Words never capitalized", "")]
        WriteUpperCase "Capitalizes sentence starts except configured prefixes" [text("skip", "Strings not to capitalize (comma separated)", "http, https, ok")]
        Ingtoninator "Ends a random word of your message in ington" []
        TalkInReverse "Sends your messages backwards" []
        EmbeddedURLs "Sends TikTok, X and Instagram links as ones that show their video or post" []
        NormalizeMessageLinks "Copies canonical message links from a message menu; also normalizes sent links" []
        Unindent "Removes shared code-block indentation on sends and edits; native rendering is unchanged" []
        ZeroWidthSanitizer "Removes upstream invisible characters, including emoji joiners, on sends and edits" [switch("sanitizeOutgoing", "Sanitize outgoing messages", true), switch("sanitizeEdits", "Sanitize edited messages", true), switch("showToastOnDetection", "Notify when invisible characters are removed", true), switch("verboseLogs", "Log detection counts without message contents", false)]
        MessageBurst "Joins messages sent right after each other into one, while nobody else talks" [number("seconds", "Within seconds", 3.0), switch("space", "Join with a space, not a new line", false)]
        SplitLargeMessages "Sends a message over the limit in parts" [number("limit", "Characters per part", 2000.0), number("delay", "Seconds between parts", 1.0)]
        StickerPaste "A picked sticker waits and goes out with your next message" []
        FixFileExtensions "Renames uploads to an ending Discord can show" []
        FavoriteEmojiFirst "Exact emoji aliases come before prefix aliases and native matches. Native favorite-store sorting and alias menus are unavailable" [lines("aliases", "One name=what to insert per line", "")]
        Securecord "Locks what you send with a password you share, readable by Securecord users in Illegalcord" [
            secret("password", "Shared password, 12 characters or more"), switch("sending", "Lock what I send", false)]
        ScheduledMessages "/schedule sends a message later, while Discord is running. /scheduled lists and cancels them" []
    }
    "Message menu" {
        RepeatMessages "Repeat in the message menu sends the same message again" []
        HideMessages "Takes a message out of your view until Discord restarts" []
        SilentDelete "Replaces your message before deleting it, so message loggers keep nothing" [text("placeholder", "Replace with", "** **")]
        SilentEdit "Sends your message anew instead of editing it, so it has no edited mark" []
        SendTrail "/trail lists what you sent since Discord started, to delete the ones you tick" []
        FindReply "Go to First Reply in the message menu jumps to the first answer to a message" []
        CopyEmojiMarkdown "Copies a message's custom emoji as text, from the message menu" []
        DecodeBase64 "Decode Base64 in the message menu shows the text under the message" []
        Quoter "Turns a message into a picture of the quote, to save or send" [switch("gray", "Black and white", true)]
        ExportMessages "Saves a message, or the last ones of the channel, to a file" []
        ExpressionManager "Clone Emoji To in the message menu adds an emoji to one of your servers" []
        DownloadAllAttachments "Saves media attachments to a folder, with unique filenames. Folder output replaces upstream ZIP output" [switch("downloadAllFileTypes", "Also download non-media attachments", false)]
        CopyFileContents "Choose a text attachment to copy, up to 1 MiB. Uses the message menu instead of preview buttons" []
        ZipPreview "Lists what is in an attached ZIP file without saving it" []
        BypassPinPrompt "Pins and unpins messages without asking you first" []
        GreetStickerPicker "Greets a new member with any of Discord's wave stickers" []
        RevealAllSpoilers "Reveals all spoilers in a message at once" []
        ShowMessageEmbeds "Shows previews for a message's links when it has none" []
        SongLink "Opens a music link on song.link, for every other music service" []
        ReplaceGoogleSearch "Searches the web for a message's text, with the search engine you choose" [pick("engine", "With", &[
            ("https://duckduckgo.com/?q=", "DuckDuckGo"), ("https://www.google.com/search?q=", "Google"), ("https://www.bing.com/search?q=", "Bing"),
            ("https://search.brave.com/search?q=", "Brave"), ("https://yandex.com/search/?text=", "Yandex")])]
        SecureBookmarks "Bookmark a message. /bookmarks opens the list, locked with a password you choose there" []
        WhoReacted "Lists up to 100 users for regular and super reactions, from the message menu. No inline avatars or read-only filtering" [number("reactionLimit", "Maximum reaction kinds on a message (1–10)", 8.0), number("reactorLimit", "Maximum users for a reaction (0 means no limit)", 0.0)]
        ReactionTimestamps "Lists reaction times observed since this plugin started, from the message menu. No native popout labels" []
        Husk "A button that reacts with one emoji" [text("emoji", "Emoji, or name:id for a custom one", "husk:1026532993923293184")]
        QuickReply "Ctrl+Up replies to an earlier message, Ctrl+Down to a later one, and Ctrl+Shift+Up edits your last" []
    }
    "Under and beside messages" {
        MessageLinkEmbeds "Text previews below message links, with an ID allow/block list. Rich embeds and background styling are unavailable" [pick("listMode", "Use the ID list as", &[("blacklist", "Blacklist"), ("whitelist", "Whitelist")]), lines("idList", "Server, channel or linking author IDs, separated by commas", "")]
        BetterInvites "Shows invite counts, inviter and expiration below messages. No profile buttons or server preview" []
        ToneIndicators "Explains tags like /srs and /j" []
        UnitConverter "Shows metric for imperial units and the other way around" []
        ImageFilename "Shows image filenames or URLs below messages, including GIF embeds. No hover tooltip" [switch("showFullUrl", "Show the full image URL (always on for GIF hosts)", false)]
        BetterPollDetails "Shows loaded poll counts and percentages below messages. Does not change voting controls" []
        MessageColors "A swatch for colors like #FF0042" []
        MarkdownTables "Lines up Markdown tables" []
        RichMagnetLinks "Names magnet links" []
        ReplyTimestamp "Shows the absolute timestamp of loaded replied-to messages below replies. No native preview styling" []
        ScamLinkDetector "Warns about links on the Discord AntiScam list" [switch("toast", "Also show a popup", true)]
        UrlHighlighter "Tints messages with links that match" [lines("patterns", "Regular expressions, one per line", ""), color("tint", "Tint", "#faa61a")]
        PinIcon "Marks pinned messages" []
        ShowBadgesInChat "Shows small Discord badge icons beside chat names. Some badges appear after opening a profile" [switch("showDiscordProfile", "Show Discord profile badges", true), switch("showDiscordNitro", "Show Nitro badges", true), number("DiscordProfilePosition", "Profile badge order", 6.0), number("DiscordNitroPosition", "Nitro badge order", 7.0)]
        ShowRolesInChat "Shows an author's highest visible role beside their name. Hide roles from the server menu" [switch("showBots", "Show roles on bots", false), switch("useRoleColor", "Use the role's color", true), text("excludedRoles", "Role IDs to hide, separated by commas", "")]
        UserMessagesPronouns "Shows pronouns beside names after Discord has loaded the person's profile" [pick("pronounsFormat", "Pronoun format", &[("LOWERCASE", "Lowercase"), ("CAPITALIZED", "Capitalized")]), switch("showSelf", "Show your own pronouns", true)]
        IrcColors "Puts a dot in each person's own color beside their name" []
        Timezones "Shows people's local time beside their name. Set it from their menu" []
        FriendshipRanks "Removed from Snowcord" []
        ForceOwnerCrown "Puts a crown on the server's owner, in servers of any size" []
        Streaks "Counts the days in a row you and a friend both wrote" []
    }
    "What you see" {
        ClientSideBlock "Hide Messages in a person's menu removes what they write from your view" [text("ids", PEOPLE, "")]
        WhitelistedEmojis "Shows only the custom emojis you allow, others as their name" [text("allowed", "Names or ids", "")]
        StickerBlocker "Hides stickers you block from the message menu" [text("ids", "Blocked stickers, by id", "")]
        ContentWarning "Puts messages with words you choose behind a spoiler" [text("words", "Words, with commas between", "")]
        ILoveSpam "Never hides messages from likely spammers" []
        Ghosted "A ghost in your DM list by people you haven't answered" []
        MessagePeek "Shows the last message beside each person in your DM list" []
        UnreadCountBadge "Shows how many unread messages a channel has" []
        ChannelBadges "Marks what kind each channel is" []
        TypingFriends "Marks friends typing to you or in your servers" []
        CustomFolderIcons "Your own pictures on server folders" [lines("icons", "One folder name=https://picture per line", "")]
        ChannelTabs "Buttons above the chat for channels you pin from their menu" [text("ids", "Pinned channels, by id", "")]
    }
    "Notifications" {
        MessageNotifier "Popup when chosen people write anywhere. Toggle it in a person's menu" [text("ids", PEOPLE, "")]
        BypassStatus "Notifies you of chosen people, channels and servers even in Do Not Disturb" [text("ids", "Ids", "")]
        ToastNotifications "Popups for direct messages and mentions" [switch("dms", "Direct messages", true), switch("mentions", "Mentions", true)]
        RelationshipNotifier "Tells you when a friend removes you, or a server or group does" []
        ReplyPingControl "Decides whether replies ping you" [switch("always", "Always ping me", false), text("allow", "Always from, by id", ""), text("deny", "Never from, by id", "")]
        SilenceUsers "Chosen people can't ping you" [text("ids", PEOPLE, "")]
        OnePingPerDM "Only the first unread message of a DM makes a sound" []
        AutoJumpToMessage "Opens the channel of a message from chosen people" [text("ids", PEOPLE, "")]
        HopOn "Opens a link when a message in the open channel matches" [text("pattern", "Regular expression", "hop on (?:fortnite|fn)"), text("url", "Link", "https://www.fortnite.com")]
    }
    "Voice" {
        VoiceJoinMessages "Tells you when friends join a voice channel" [text("only", "Only these people, by id", "")]
        VcNarrator "Popups when people join, leave or move in your voice channel" []
        ScreenShareAlert "Tells you when someone in your channel shares their screen or turns on a camera" [switch("camera", "Cameras too", true)]
        VoiceChannelLog "Keeps a log of your voice channel. /voicelog opens it" []
        VoiceStats "Counts how long you've spent in calls with each person. See it in their menu" []
        WaitForSlot "Tells you when a full voice channel has room. Turn it on in the channel's menu" []
        InstantScreenshare "Shares your first screen as soon as you join a voice channel" [switch("sound", "Share sound", false)]
        SilentGroupCall "Calls start without ringing anyone" []
        VoiceChatUtilities "Mute, unmute or disconnect everyone in a voice channel you moderate" []
        CustomStreamPreview "Shows a picture of yours as your stream's preview" [text("image", "Link to a picture under 300 KB", "")]
        WhosWatching "Popup when someone starts watching your stream" []
        VoiceServerInfo "Names the voice server you connect to" []
    }
    "Status" {
        StatusCycler "Goes through custom statuses you write" [lines("phrases", "One per line, an emoji first if you like", ""), number("minutes", "Minutes each", 10.0), switch("random", "In random order", false)]
        StatusWhileActive "Sets a status while you are in voice" [pick("status", "Status", STATUSES)]
        AutoDNDWhilePlaying "Sets a status while a game runs" [pick("status", "Status", STATUSES)]
        StatusPresets "/status-save keeps your custom status under a name, and /status-use brings it back" []
        CustomStatusTimeouts "/status-for sets a custom status for any number of minutes" []
        ProfileSets "/profile-save keeps your name, bio, pronouns and colors, and /profile-use brings them back" []
        ClanSwitcher "Goes through the server tags you list, a new one every so often" [text("ids", "Servers, by id", ""), number("minutes", "Minutes each", 30.0)]
        IgnoreActivities "Keeps chosen games and apps off your status" [text("names", "Names, with commas between", "")]
        RPCEditor "Renames activities on your status" [lines("rules", "One old name=new name per line", "")]
        CustomRPC "Shows an activity of your own" [
            text("name", "Name", "Phoenix"), text("details", "First line", ""), text("state", "Second line", ""), text("app", "Application id", ""), text("image", "Its image's key", ""),
            pick("type", "Kind", &[("0", "Playing"), ("2", "Listening to"), ("3", "Watching"), ("5", "Competing in")])]
    }
    "People and servers" {
        CopyUserMention "Copies a person's mention from their menu" []
        CopyProfileColors "Copies the two colors of a person's profile from their menu" []
        CopyStatusUrls "Copies the link in a person's status from their menu" []
        LastActive "Go to Last Message in a menu jumps to a person's last message here, or your own in a channel" []
        ShowConnections "Linked accounts and public GitHub organizations from the user menu. Native profile icons, spacing and modal placement are unavailable" [switch("showGithubOrgs", "Show public GitHub organizations", true)]
        BetterMutualServers "Shared servers with role names and join dates from the user menu. Native profile rows and role colors are unavailable" []
        BetterBlockedUsers "/blocked searches blocked users by username, display name or exact ID. Native settings, profile prompts and message grouping stay unchanged" []
        SortFriends "/friend-requests lists incoming and outgoing requests newest first. Native friend rows stay unchanged" [switch("showDates", "Show dates on friend requests", false)]
        ImplicitRelationships "/implicit-friends lists people Discord counts as close to you" []
        MutualGroupDMs "Shared group chats, member counts and open actions from the user menu. Native profile tabs and avatars are unavailable" []
        GitHubRepos "Lists the GitHub repositories of people who linked their account" []
        CancelFriendRequest "Takes back a friend request from the person's menu" []
        IRememberYou "/people lists everyone who wrote to you directly" []
        JumpTo "Go to Start in a channel's menu jumps to its first message" []
        FastDeleteChannels "Puts Delete Channel right in the channel's menu" []
        ShowHiddenChannels "Lists the names and topics of channels closed to you, in a server's menu" []
        ServerCloner "Copy Server in a server's menu makes a new server with the same roles and channels" []
        InviteDefaults "Sets your own limits for new invites, when you leave Discord's as they are" [
            number("hours", "Hours until it ends, 0 for never", 0.0), number("uses", "Uses, 0 for no limit", 0.0), switch("temporary", "Members leave when they go offline", false)]
        FolderNotificationSettings "/folder-mute mutes or unmutes a folder's servers" []
        DuplicateCategory "Copies a category with its channels and permissions" []
        ServerInfo "Server details and locally loaded friends, blocked and ignored users. Native mutual-user tabs and profile popouts are unavailable" [pick("sorting", "Sort people by", &[("displayname", "Display Name"), ("username", "Username"), ("none", "Do not sort")])]
        BoostCounts "Lists who boosts a server and how often" []
        InRole "/inrole or the server menu lists up to 300 locally loaded members of a role" []
        GuildPickerDumper "Saves all of a server's emojis and stickers to a folder" []
        PauseInvitesForever "Pauses a server's invites until you resume them" []
    }
    "Look" {
        ClientTheme "Colors all of Discord from one color" [color("color", "Color", "#313338")]
        ThemeLibrary "/themes opens Equicord's theme library, whose colors apply here" [text("chosen", "Applied theme's number", "")]
        QuickThemeSwitcher "Ctrl+Shift+Y goes through the themes in your themes folder" []
        FontLoader "Uses fonts installed on your computer" [text("main", "Text", ""), text("mono", "Code", "")]
    }
    "Settings tabs" {
        DiscordHardened "Hides embeds you don't trust, warns about risky files and logs what it stopped, through its plugin settings panel" [
            switch("files", "Warn about files that can run a program", true), switch("embeds", "Hide embeds of sites that aren't listed below", false),
            switch("gifs", "Hide GIF embeds", false), switch("videos", "Hide video embeds", false),
            lines("domains", "Allowed sites, one per line", "discord.com\ndiscord.gg\nyoutube.com\nyoutu.be\ngithub.com\ntenor.com\ngiphy.com\nspotify.com\ntwitch.tv\nreddit.com\nx.com\nwikipedia.org")]
        OSINTToolkit "Looks up invites, server widgets, accounts, domains and Discord's status, through its plugin settings panel" []
        MutualScanner "Removed from Snowcord" []
        PresenceLab "A sandbox for made-up sessions and notes that stay on your computer, through its plugin settings panel" [
            number("entry", "Seconds before a session starts", 5.0), number("jitter", "Give or take seconds", 3.0), number("dwell", "Minutes a session lasts", 10.0)]
    }
    "Sounds and windows" {
        StreamProofEnhanched "Keeps Discord's window out of screenshots, recordings and shared screens. Needs Snowcord" []
        Title "Puts your own words in Discord's window title. Needs Snowcord" [text("title", "Title", "Snowcord")]
        RamOptimizer "Gives memory back to Windows while Discord is in the background. Needs Snowcord" [number("seconds", "Seconds in the background first", 30.0)]
        KeyboardSounds "Plays a click for each key you press in Discord. Needs Snowcord" [number("volume", "Volume, 0 to 100", 35.0)]
        Moyai "Plays a boom when someone sends 🗿. Needs Snowcord" [number("volume", "Volume, 0 to 100", 50.0), switch("everywhere", "In every channel, not only the open one", false)]
        Animalese "Reads new messages out in blips, like the game's villagers. Needs Snowcord" [number("volume", "Volume, 0 to 100", 35.0), switch("everywhere", "In every channel, not only the open one", false)]
        Snowfall "Snow falls over Discord. Needs Snowcord" [number("flakes", "Flakes, 5 to 200", 60.0)]
        CursorBuddy "A small animal runs after your pointer. Needs Snowcord" [pick("buddy", "Animal", &[("cat", "Cat"), ("dog", "Dog"), ("ghost", "Ghost")])]
        MusicControls "Previous, play and next buttons above your name for the music on this computer. Needs Snowcord" [text("title", "Title", "Music")]
        SteamStatusSync "Sets Steam's status when yours changes. Needs Snowcord" [
            pick("online", "When you are online", STEAM), pick("idle", "When you are idle", &[("away", "Away"), ("online", "Online"), ("invisible", "Invisible"), ("", "Leave it")]),
            pick("dnd", "When you don't want to be disturbed", &[("busy", "Busy"), ("away", "Away"), ("invisible", "Invisible"), ("", "Leave it")]),
            pick("invisible", "When you are invisible", &[("invisible", "Invisible"), ("offline", "Offline"), ("", "Leave it")])]
        OpenInApp "Opens Spotify, Steam, Tidal and Epic links in their apps, from a message's menu. Needs Snowcord" []
        ExitSounds "Ctrl+Shift+E plays a soundboard sound in the call, then leaves it" [
            text("sound", "The sound's id", ""), text("server", "Its server's id, empty for Discord's own sounds", ""), number("seconds", "Seconds to wait before leaving", 1.0)]
    }
    "Finding things" {
        ServerSearch "Ctrl+Shift+S or /servers finds a server by name" []
        CommandPalette "Ctrl+Shift+P or /palette finds servers, channels and people, and mutes, deafens or leaves the call" []
        FriendTags "Your own tags for people, set from their menu and listed by /friend-tags" []
        FollowVoiceUser "Opens the call someone you follow joins, so you can join it too" [text("ids", "People to follow", "")]
    }
    "Other" {
        RecentDMSwitcher "Ctrl+Tab goes back to the direct message before" []
        KeepCurrentChannel "Opens the channel you were in when Discord starts" []
        IdleAutoRestart "Restarts Discord after you've been away, outside calls" [number("minutes", "Minutes away", 120.0)]
        GatewayLogger "Writes the names of Discord's events to Sunbird's log" []
    }
    "Calls and styles" {
        AutoModBypass "Sends your messages in another text style" [pick("style", "Style", &[
            ("fraktur", "Gothic"), ("zalgo", "Cursed"), ("squared", "Squared"), ("circled", "Circled"), ("boldItalic", "Bold italic"), ("custom1", "Custom 1"), ("custom2", "Custom 2"),
            ("custom3", "Custom 3"), ("fullWidth", "Full width"), ("strikethrough", "Strikethrough"), ("invisibleSeparator", "Invisible separator"), ("undetected", "Undetected")])]
        StaffDetector "Tells you when someone who can moderate the server is in your call" [text("ignore", "Never about these people, by id", "")]
        DetectBlock "Tells you when someone in your call seems to have blocked you, or checks from a person's menu. It asks Discord for each person's profile" []
        FakeMuteAndDeafen "Shows you as muted or deafened in calls while you still talk and hear. Starts with the next call or mute" [switch("mute", "Look muted", true), switch("deafen", "Look deafened", false)]
        RandomVoice "/random-voice opens a call that has people in it, for you to join" [text("servers", "Only these servers, by id", ""), number("people", "People in it, at least", 1.0)]
        VoiceRejoin "If Discord closes during a call, opens that call at the next start, for you to join" []
    }
    "Other apps and services" {
        MusicRichPresence "Shows the music you scrobble to Last.fm or ListenBrainz as your activity. Needs Snowcord" [
            pick("service", "Service", &[("lastfm", "Last.fm"), ("listenbrainz", "ListenBrainz"), ("own", "Your own ListenBrainz server")]),
            text("user", "User name", ""), secret("key", "Last.fm API key, free at last.fm/api"),
            text("site", "Your own server's address", ""), text("api", "Its API's address", ""),
            pick("name", "Activity name", &[("custom", "Your own words, below"), ("artist-first", "Artist - Song"), ("song-first", "Song - Artist"), ("artist", "Artist"), ("song", "Song"), ("album", "Album"), ("service", "The app it plays in")]),
            text("custom", "Your own words. {artist}, {album} and {title} are filled in", "some music"),
            pick("shown", "The member list shows", &[("name", "The activity name"), ("artist", "The artist"), ("track", "The song")]),
            switch("listening", "Say Listening to, not Playing", true), switch("cover", "Show the album cover", true), switch("logo", "Show the service's logo on it", true),
            switch("links", "Link the song, artist and album", true), switch("profile", "Button to your profile", false)]
        RichPresence "Shows what you play on stats.fm, Jellyfin, Plex, Navidrome, Audiobookshelf, Gensokyo Radio or osu! as your activity. Needs Snowcord" [
            pick("service", "Service", &[("statsfm", "stats.fm"), ("jellyfin", "Jellyfin"), ("plex", "Plex"), ("navidrome", "Navidrome"), ("audiobookshelf", "Audiobookshelf"), ("gensokyo", "Gensokyo Radio"), ("tosu", "osu!, through tosu")]),
            text("user", "User name, or for Jellyfin the user id", ""), text("server", "Your server's address. tosu's is known", ""),
            secret("secret", "Password for Navidrome and Audiobookshelf, API key for Jellyfin, token for Plex"),
            switch("cover", "Show covers", true), switch("servercover", "Also covers from your own server. Everyone can then see its address", false),
            switch("private", "Only say that you listen, watch or play", false)]
        TriviaAI "Has an AI answer a message, from its menu. The message goes to the AI service you choose" [
            secret("key", "Your AI service's key"), text("endpoint", "Its chat completions address", "https://openrouter.ai/api/v1/chat/completions"), text("model", "Model", "openrouter/auto"),
            lines("prompt", "What the AI is told first", "You answer trivia questions. Give only the answer, as short as you can, with no explanation."),
            pick("mode", "The answer goes", &[("box", "In the message box, for you to send"), ("reply", "Out at once, as a reply"), ("local", "Under the chat, for you only")]),
            number("tokens", "Longest answer, in tokens", 500.0), number("context", "Messages before it to send along, 50 at most", 0.0),
            switch("names", "Say who wrote each message", false), switch("images", "Send pictures along", false)]
        BadgeSelector "Gives anyone's profile any of Discord's badges, from their menu. Only you see them" []
        MoreStickers "Sticker packs from LINE's store, sent as pictures. /sticker-add adds one, /stickers shows them" []
        OpenInMpv "Plays a message's video in mpv, from its menu. Needs mpv and Snowcord" []
        PrivateSearchBrowser "/private-search opens a private search engine in your browser's private window. Needs Snowcord" [
            pick("engine", "Search engine", &[("qwant", "Qwant"), ("searloc", "Searloc"), ("araa", "Araa"), ("degoog", "degoog"), ("heexy", "Heexy")]),
            pick("browser", "Browser", &[("edge", "Edge"), ("firefox", "Firefox"), ("chrome", "Chrome"), ("brave", "Brave")])]
        XSOverlay "Shows messages and calls in VR, through XSOverlay. Needs Snowcord" [
            switch("dms", "Direct messages", true), switch("groups", "Group chats", true), switch("servers", "Mentions in servers", true), switch("calls", "Calls", true), switch("bots", "Bots too", false),
            number("seconds", "Seconds it stays", 3.0), number("opacity", "Opacity, 0 to 100", 100.0), number("volume", "Volume, 0 to 100", 20.0)]
        FileUpload "Uploads a message's files to a file host and copies the links, from its menu. Anyone with a link can open the file" [
            pick("service", "File host", &[("litterbox", "Litterbox, gone after a while"), ("catbox", "Catbox"), ("0x0", "0x0.st"), ("tmpfiles", "tmpfiles.org, gone after an hour"), ("zipline", "Your own Zipline server"), ("nest", "nest.rip"), ("ezhost", "E-Z Host")]),
            pick("time", "Litterbox keeps them for", &[("1h", "An hour"), ("12h", "12 hours"), ("24h", "A day"), ("72h", "Three days")]),
            text("server", "Your Zipline server's address", ""), secret("key", "Token or key, for Zipline, nest.rip and E-Z Host"),
            switch("insert", "Also put the links in the message box", false)]
        VoiceMessageTranscriber "Writes out a voice message under it, from its menu. The recording goes to the speech service you choose, which can be one on your computer" [
            text("endpoint", "The service's address", "https://api.openai.com/v1/audio/transcriptions"), secret("key", "Its key, if it needs one"), text("model", "Model", "whisper-1"),
            text("language", "Language, like en. Empty finds out by itself", "")]
    }
    "Small tools" {
        FlattenCopyServerInfo "Separate server-menu actions copy its name, icon, banner, owner ID and member count" []
        VoiceButtons "Message, server mute or server deafen a person from their menu" []
        NoRPC "Keeps every game and app off your status. Your custom status and Spotify stay" []
        GpuBinder "Has Windows run Discord on the graphics card you choose, from the next start. Needs Snowcord" [pick("card", "Graphics card", &[("default", "Let Windows decide"), ("high", "The fast one"), ("saving", "The power-saving one")])]
        ClientIcon "Gives Discord's window your own icon. Needs Snowcord" [text("file", "Path to an .ico file on this computer", "")]
        BetterRoleContext "Copy role IDs and colors or view icons from server and person menus. No role editing" [pick("roleIconFileFormat", "Role icon format", &[("png", "png"), ("webp", "webp"), ("jpg", "jpg")])]
        SekaiStickers "/sekai finds sticker templates by character and copies image links. No caption editor" [switch("AutoCloseModal", "Close the picker after copying a link", true)]
        ImageLink "Shows image-only message links below the message, even when Discord hides them" []
        BetterGifAltText "Shows GIF tags or filenames below messages. Does not replace native alt text" []
        CustomUserColors "Set a color from a person's menu. Shows a dot beside their name in chat and in the DM list" [switch("colorInServers", "Show custom colors in servers", true), switch("dmList", "Show custom colors in the DM list", true)]
        DiscordCleaner "/clean-logs deletes Discord's log files older than a day. Needs Snowcord" [switch("start", "Also each time Discord starts", false)]
        ClickableRoles "Pick a role from a person's menu to see up to 20 locally loaded members, with counts and copy actions. Native role clicks are unavailable" []
        ValidReply "Check and open the original message from a reply's menu. No hover preview" []
        ShowSongName "Shows loaded Spotify titles beside member names. Discord's native activity text stays unchanged" []
        DontRoundMyTimestamps "Shows relative timestamps rounded down below messages. Does not change Discord's own text" []
        CleanChannelName "Open a server menu to browse channels without decorative symbols. Also cleans sidebar labels on supported Snowcord builds" [text("ignoredChannels", "Channel IDs to leave untouched, separated by commas", "")]
        MessageFetchTimer "Shows the time spent fetching a channel’s newest messages in the channel list and with /fetch-time" [switch("showIcon", "Show the time in the channel list", true), switch("showMs", "Show milliseconds", true), text("iconColor", "Timing color", "#00d166")]
        ShowResourceChannels "Shows resource channels in the sidebar as new server data loads. Reload Discord after toggling" []
        AdvancedPermissions "Lists channel permission overrides from the channel menu. The native permissions editor stays unchanged" []
        FixImagesQuality "Open full-resolution Discord attachments from the message menu. Inline image quality stays unchanged" []
        ShowHiddenThings "Member timeouts and invite pause status from person/server menus. Native icons, tooltips and mod view are unavailable" [switch("showTimeouts", "Show timeout details from person menus", true), switch("showInvitesPaused", "Show invite pause status from server menus", true)]
        BetterSearch "/better-search uses extra search filters in the current channel. Native search autocomplete stays unchanged" []
        MoreUserTags "Webhook and moderation labels in message headers and member lists. Native APP tags and profile badges stay unchanged" [switch("dontShowForBots", "Hide extra tags on bots, including webhook bots", false), switch("showWebhookTagFully", "Show webhook tags on followed announcements", false), lines("tagSettings", "Tag settings as JSON: keys WEBHOOK, OWNER, ADMINISTRATOR, MODERATOR_STAFF, MODERATOR, VOICE_MODERATOR, CHAT_MODERATOR; fields text, showInChat, showInNotChat", "{}")]
        DirectFileDownload "Save one Discord CDN attachment from its message menu. Native download buttons stay unchanged" []
        BetterSessions "/sessions lists your devices and saves local names. Native device icons and background checks are unavailable; use session-notifier for alerts" []
        NoServerEmojis "Filters recognized custom-emoji markup in autocomplete. Requires the updated Snowcord client; unrecognized native insert formats stay unchanged" [pick("shownEmojis", "Emojis in autocomplete", &[("onlyUnicode", "Only Unicode emojis"), ("currentServer", "Unicode and current server"), ("all", "All emojis")])]
        MessageLogger "Keeps observed deleted messages red in the open chat. Cached or still available attachments can stay visible. Shows earlier edits inline" [switch("logDeletes", "Log deleted messages", true), switch("logEdits", "Log edited messages", true), switch("ignoreBots", "Ignore bots", true), switch("ignoreSelf", "Ignore your own messages", false), switch("ignoreSelfEdits", "Ignore your own edits", false), lines("ignoreUsers", "User IDs to ignore (comma separated)", ""), lines("ignoreChannels", "Channel IDs to ignore (comma separated)", ""), lines("ignoreGuilds", "Server IDs to ignore (comma separated)", "")]
        NameChanger "Larpcord local name overrides for supported chat, profile and member rows. Requires the matching Snowcord desktop runtime" [text("displayName", "Display name (32 characters)", ""), text("username", "Username (32 characters)", ""), switch("overrideNicknames", "Override server nicknames", false)]
    }
}

impl F {
    pub fn from(tag: u32) -> Option<Self> {
        LIST.get(tag as usize).map(|feature| feature.id)
    }

    pub const fn key(self) -> &'static str {
        LIST[self as usize].key
    }
}
