"""Writes `usage.rs`: how each plugin is used, and where its buttons are. Most of it comes from the
table the plugins themselves are built from, `features/src/needs.rs`, so it says what they really do.

python usage.py <where usage.rs goes> <folder of Sunbird's own plugins>
"""
import os
import re
import sys

NEEDS = open("features/src/needs.rs", encoding="utf-8").read()
CATALOG = open("features/src/catalog.rs", encoding="utf-8").read()
FEATURES = re.findall(r'^        ([A-Z]\w+) "', CATALOG, re.M)


def block(name):
    return re.search(r"(?:pub )?const " + name + r"\b[^=]*= &\[(.*?)\n?\];", NEEDS, re.S).group(1)


def names(name):
    return re.findall(r"F::(\w+)", block(name))


use = {name: [] for name in FEATURES}

for part, where in (("MESSAGE", "a message"), ("USER", "a person"), ("CHANNEL", "a channel"), ("GUILD", "a server's icon")):
    for line in block(part).splitlines():
        row = re.match(r'\s*(?:row|danger|with_rows)\(F::(\w+), "([^"]+)"', line)
        if row and row.group(1) != "FlattenCopyServerInfo":
            inside = re.search(r"&\[(.*?)\]", line)
            inside = ", ".join(re.findall(r'"([^"]+)"', inside.group(1))) if inside else ""
            use[row.group(1)].append(f"Right-click {where} and pick “{row.group(2)}”" + (f": {inside}." if inside else "."))

for name, command, about in re.findall(r'\(F::(\w+), \d+, "([^"]+)", "([^"]+)"', block("COMMANDS")):
    use[name].append(f"Type /{command} in the message box: {about[0].lower() + about[1:]}.")

SPECIAL = {
    "ZeroWidthSanitizer": "Choose sanitizeOutgoing and sanitizeEdits independently. showToastOnDetection defaults on; verboseLogs defaults off and logs counts only, never message text. Matches the upstream invisible-character set, including emoji joiners (joined emojis can change appearance). Edits use only the message PATCH route. Slash commands are left unchanged by the composer hook.",
    "Unindent": "Shared indentation is removed from closed multiline fenced code blocks on send and edit. Tabs become four spaces. Inline and unclosed blocks stay unchanged. Short blank lines keep their whitespace. Native rendering of received messages remains unchanged.",
    "WriteUpperCase": "Strings not to capitalize uses case-insensitive prefixes, like upstream blockedWords, and retains the existing skip storage key. Sentence boundaries require punctuation followed by whitespace; a bare newline is not a new sentence. Other text, including code, follows upstream capitalization behavior.",
    "EmbeddedURLs": "Rewrites the five upstream HTTPS origins (www.tiktok.com, vt.tiktok.com, x.com, www.twitter.com and www.instagram.com) to their embed mirrors. Hostnames are case-insensitive; queries, fragments and trailing punctuation stay intact. Other origins and nondefault ports stay unchanged. Like upstream, links inside code are included.",
    "NormalizeMessageLinks": "Right-click a message and choose Copy Normalized Message Link for a discord.com link. This is a separate menu action; Discord's built-in Copy Message Link remains unchanged. Canary/PTB links in sent text are also normalized for compatibility.",
    "NoServerEmojis": "Choose Only Unicode (default), Unicode and current server, or All. Requires the updated Snowcord client. Filters custom-emoji markup inserts; unknown native insert formats remain unchanged. Current-server IDs refresh off the render path on channel polling and emoji updates. While loading, in DMs, or after a failed lookup, only Unicode/unknown formats remain. Native hook behavior still needs isolated-client validation.",
    "FavoriteEmojiFirst": "Set aliases as name=emoji, one per line. Names are normalized to lowercase, 2–32 letters, digits or underscores. Exact aliases rank before prefix aliases and native matches; duplicate custom IDs collapse and existing native rows keep their artwork. NoServerEmojis also filters custom aliases. Clearing aliases releases the registration. Native favorite-store sorting, emoji-target menus, typed-alias send expansion and the upstream alias editor remain unavailable.",
    "SortFriends": "Use /friend-requests for incoming and outgoing requests, newest first. Show dates is off by default. Missing or invalid dates stay hidden. Discord's native friend rows are unchanged.",
    "BetterBlockedUsers": "Use /blocked, then type in Search users... to filter by username, display name or exact ID. Copy Name and Copy ID preserve selectable information. Unblock still asks for confirmation. Native blocked-profile prompts and blocked/ignored message groups are unchanged.",
    "BetterMutualServers": "The user-menu list includes role names in hierarchy order and join dates. Missing cached member details are fetched when opening the list. Native profile rows, colored role pills and hover tooltips are unavailable.",
    "MutualGroupDMs": "The user-menu list includes member counts and an Open action for locally loaded shared group chats. Native profile tabs and avatars are unavailable.",
    "ShowConnections": "The user-menu list includes verified labels, account links and optional public GitHub organizations. Organization lookups contact GitHub only when opening this list with the option enabled. Native profile icons, spacing, modal placement and OpenInApp integration are unavailable.",
    "BetterSessions": "Use /sessions for your device list, reported activity timestamps and local names. Rename opens a name box; submit an empty name to reset it. Names are stored separately per account. Discord's own Devices page and background checks stay unchanged; session-notifier provides alerts.",
    "FlattenCopyServerInfo": "Right-click a server for separate Copy Name, Copy Icon Link, Copy Banner Link, Copy Owner’s ID and Copy Member Count actions. Animated icons and banners keep their GIF format.",
    "ServerInfo": "The server menu shows metadata and locally loaded friends, blocked and ignored users. Choose display-name, username or original ordering. Unloaded people can be missing. Native mutual-user tabs and profile popouts are unavailable.",
    "WhoReacted": "The reactionLimit and reactorLimit options keep large lists hidden. Lists regular and super reactions separately, up to 100 users per type. Inline avatars, avatar profile controls and read-only channel filtering are unavailable.",
    "ReactionTimestamps": "Records confirmed reaction events while enabled, up to 2,000 entries. Removing reactions clears their timestamps. The message menu shows full dates and times; native popout labels are unavailable.",
    "ReplyTimestamp": "Only loaded replied-to messages with a valid timestamp get a label. Deleted replies, unavailable previews and forwarded messages stay unlabelled. The label appears below the reply.",
    "BetterInvites": "Shows up to three distinct invite codes per message, with inviter and expiration details. Editing the message refreshes the details. Native inviter profile buttons and server previews are unavailable.",
    "DirectFileDownload": "Choose one attachment to save through the file picker. Only HTTPS attachments on cdn.discordapp.com or media.discordapp.net are accepted. Native download buttons stay unchanged.",
    "DownloadAllAttachments": "Saves to a folder, with distinct filenames. Media-only downloads use preview URLs by default; enable downloadAllFileTypes for original URLs and non-media files. Upstream ZIP output is unavailable. The limit is 1 GiB per batch; individual failures do not stop other files.",
    "CopyFileContents": "Choose among attached text files. Copies complete UTF-8 text up to 1 MiB and removes a UTF-8 byte-order mark. Binary and oversized files are refused. Native preview buttons stay unchanged.",
    "ImageFilename": "Labels appear under the message. Enable showFullUrl for full image links; Tenor, Giphy and Imgur always show their URL. Hover tooltips are unavailable.",
    "BetterPollDetails": "Counts and percentages appear below polls when Discord supplies results. Missing results are shown as unavailable. Voting controls stay unchanged.",
    "MoreUserTags": 'Labels use channel permissions and loaded member roles. Customize tagSettings with JSON such as {"ADMINISTRATOR":{"text":"Admin","showInChat":true,"showInNotChat":false}}. Missing fields use upstream defaults. Invalid JSON hides labels. Native APP tag replacement and profile badges are unavailable.',
    "ShowBadgesInChat": "Show small icons beside chat names. Open a profile to load extra badges. Use the profile and Nitro switches and positions to choose visibility and order.",
    "ShowSongName": "Shows Spotify activity already supplied by Discord, including initial server presences. Discord's own activity text stays unchanged.",
    "UserMessagesPronouns": "Uses the loaded server profile, falling back to global pronouns. Bot, system and automod messages stay unlabelled. Lowercase is the default; Capitalized preserves the profile's spelling.",
    "ShowHiddenThings": "Right-click a person in the open server for their timeout expiry, or a server for its invite pause status. Only data Discord returns is shown. Native timeout icons, server tooltips and the moderation dashboard are unavailable.",
    "MessageLinkEmbeds": "The ID list matches the linked server/channel or the linking author. Blacklist is the default. Angle-bracketed links stay suppressed. Up to five distinct accessible messages get text previews. Use /clear-message-cache to refresh previews. Rich/automod layouts and background colors are unavailable.",
    "BetterSearch": "Use includeNsfw, repliedToMessageId, repliedToUserId, mentionsRoleId, mentionEveryone, embedType, embedProvider, commandId, commandName or slop (0–100), followed by a colon and value. Other words are literal message text. Shows the first result page in this channel; native search autocomplete is unchanged.",
    "QuickReply": "Press Ctrl+Up to reply to an earlier message, Ctrl+Down for a later one, Ctrl+Shift+Up to edit your last.",
    "QuickThemeSwitcher": "Press Ctrl+Shift+Y to go to the next theme in your themes folder.",
    "RecentDMSwitcher": "Press Ctrl+Tab to go through your latest DMs.",
    "ExitSounds": "Press Ctrl+Shift+E to leave the call with your sound.",
    "ValidReply": "Available on replies. Discord must still have the original message.",
    "DontRoundMyTimestamps": "Applies to relative timestamps like <t:1735689600:R> when the message is drawn.",
    "CleanChannelName": "To keep specific names unchanged, add their channel IDs to the plugin settings.",
    "ClickableRoles": "Pick one of their roles in the current server. Only locally loaded members appear.",
    "CustomUserColors": "Enter a hex color such as #05AFFF. Submit an empty box to clear it.",
    "SekaiStickers": "Search by character. Click the name under a preview to copy the image link.",
    "BetterRoleContext": "Pick a role. A person's menu offers their roles in the current server. Color and icon buttons appear only when available.",
    "ShowRolesInChat": "Use the server menu to hide or restore a role. Bot labels start off, and role colors start on.",
    "ShowResourceChannels": "Reload Discord after turning this plugin on or off so cached server data is refreshed.",
    "AdvancedPermissions": "Choose a server channel to read its explicit role and member overrides.",
    "ServerSearch": "Press Ctrl+Shift+S to search your servers.",
    "CommandPalette": "Press Ctrl+Shift+P to open it.",
    "Husk": "Point at a message and press “React” in the bar that shows on it.",
    "ChannelTabs": "The tabs are buttons above the chat.",
    "MusicControls": "Its buttons are in the panel above your name, at the bottom left.",
    "StickerPaste": "Pick a sticker as always. It goes out with the next message you send.",
    "FavoriteEmojiFirst": "Write your names in the options, then type : in the message box.",
    "BetterPlusReacts": "Type +:emoji: as a message to react to the last one, ++:emoji: for the one before it.",
    "SedEnhanced": "Type s/old/new/ as a message to fix your last one.",
    "BetterTimeMention": "Type @time 3pm, @time 24m or @time -2 hours in a message.",
    "UniversalMention": "Type @ and a user's ID in a message.",
    "AtSomeone": "Type @someone in a message.",
    "Securecord": "Set the same password as your friend in the options. Messages with it show readable to both of you.",
    "ProfileSets": "Use the cog on ProfileSets in Plugins, then Open plugin panel to save and wear profile sets.",
    "SendTrail": "Use the cog on SendTrail in Plugins, then Open plugin panel to see sent messages.",
}
for name, text in SPECIAL.items():
    use[name].insert(0, text)

for name in names("TABS"):
    use[name].append("Open its cog in Plugins, then choose Open plugin panel.")

SHOWN = {
    "message-header": "in the message header",
    "message-content": "under the message",
    "message-content-markup": "in the message itself",
    "message-edits": "above the message",
    "message-row": "behind the message",
    "message-mark": "on the message, as a mark",
    "author-name": "beside names in the chat",
    "member-name": "beside names in the member list and your DMs",
    "channel-label": "in place of channel names in the sidebar on supported builds",
    "channel-end": "at the end of the channel's row in the channel list",
}
places = {}
for name, place in re.findall(r'\(F::(\w+), "([^"]+)"\)', block("PLACES")):
    places.setdefault(name, []).append(SHOWN[place])
for name, where in places.items():
    if name not in ("DiscordHardened",):
        use[name].append(f"It shows {' and '.join(where)}.")

for name in names("HOOKED"):
    if name not in SPECIAL:
        use[name].append("Write and send as always. It changes the message on its way out.")

# What has to be filled in first, or only does something at some moment.
MOMENT = {
    "MusicRichPresence": "Write your Last.fm or ListenBrainz name in the options. It then shows on your status while you listen.",
    "RichPresence": "Write your media server's address and key in the options. It then shows on your status while you watch or listen.",
    "CustomRPC": "Write the activity in the options. It shows on your status.",
    "RPCEditor": "Write rules like Game=New name in the options.",
    "IgnoreActivities": "Write the games and apps to hide in the options.",
    "StatusCycler": "Write your statuses in the options.",
    "ClanSwitcher": "List the servers whose tags to wear in the options.",
    "HopOn": "Write the words to wait for in the options.",
    "BypassStatus": "List the people, channels and servers in the options.",
    "CustomStreamPreview": "Choose the picture in the options, before you share your screen.",
    "CustomFolderIcons": "Write each folder and its picture in the options.",
    "ClientTheme": "Pick the color in the options.",
    "FontLoader": "Write the font's name in the options.",
    "Title": "Write the title in the options.",
    "ClientIcon": "Write the path to an .ico file in the options.",
    "GpuBinder": "Choose the card in the options, then restart Discord. To undo it, choose “Let Windows decide” before you turn the plugin off.",
    "NoRPC": "There is no button. While it is on, others don't see what you play.",
    "FileUpload": "Choose the file host in the options. The link is copied when it is done.",
    "VoiceMessageTranscriber": "Write the speech service's key in the options first, or the address of one on your computer.",
    "TriviaAI": "Write the AI's address and key in the options first.",
    "WhitelistedEmojis": "List the emojis to keep in the options.",
    "ContentWarning": "Write the words in the options.",
    "InviteDefaults": "Set the limits in the options. They count for the next invite you make.",
}
for name, text in MOMENT.items():
    use[name].append(text)

OWN = {
    "always-super": ["Press its button in the message box to turn it on or off. The button is for Nitro accounts only."],
    "bigger-stream-preview": ["Right-click a person who streams and pick “View Stream Preview”."],
    "collapse-channels": ["Press its button at the top of the chat, or the shortcut in its options."],
    "copy-user-urls": ["Right-click a person and pick “Copy User URL”.", "Right-click a message and pick “Copy author URL”."],
    "edit-users": ["Right-click a person and pick “Edit Name”.", "Or type /editname in the message box."],
    "emoji-spam": ["Right-click a message and pick “Add Reaction Series”."],
    "favorite-anything": ["Press the star on a picture or video, as on a GIF."],
    "game-activity-toggle": ["Press its button beside Mute, at the bottom left."],
    "gif-names": ["Right-click a message with a GIF and pick “Name This GIF”.", "Then type :name: in a message."],
    "gif-paste": ["Pick a GIF in the GIF picker. It goes in the message box."],
    "gif-shuffle": ["Open the GIF picker and press “Send a random favorite GIF”."],
    "hide-media": ["Right-click a message and pick “Hide media”. Press the hidden media to show it."],
    "ignore-calls": ["Right-click a person or DM and pick its row, or choose who in the options."],
    "image-zoom": ["Open a picture and hold the left mouse button on it. Scroll to zoom."],
    "message-tags": ["Type /tags in the message box to make a tag, then /its-name to send it."],
    "pin-dms": ["Right-click a DM and pick “Pin DMs”."],
    "preview-message": ["Write a message and press “Preview message” in the message box."],
    "quick-delete": ["Delete a message as always. It doesn't ask first."],
    "quick-mention": ["Right-click a message and pick “Quick Mention”."],
    "read-all": ["Press “Read All” under Home, in the server list."],
    "reverse-image-search": ["Right-click a message with a picture and pick “Reverse image search”."],
    "send-timestamps": ["Type a time in backticks in a message, like `13:37`."],
    "server-list-indicators": ["The counts are under Home, in the server list."],
    "shortcut-screenshare": ["Set the shortcuts in its options. They work in any window."],
    "silent-typing": ["Press its button in the message box to turn it on or off."],
    "spoiler-mode": ["Press its button in the message box to turn it on or off."],
    "taptap": ["Double-click a message to reply, or your own to edit it."],
    "translate": ["Right-click a message and pick “Translate”."],
    "unsuppress-embeds": ["Right-click a message and pick “Toggle embed suppression”."],
    "view-icons": ["Open someone's picture large. Copy and Save are there."],
    "view-raw": ["Right-click a message and pick “View raw”."],
    "character-counter": ["The count is in the message box."],
    "member-count": ["Point at a server's icon in the server list."],
    "message-latency": ["The clock shows beside the message's time."],
    "show-me-your-name": ["It shows beside names in the chat."],
    "show-timeout-duration": ["It shows beside names in the chat."],
    "typing-indicator": ["It shows at the end of the channel's row in the channel list."],
    "voice-indicator": ["It shows beside names."],
    "call-timer": ["The time is in the panel at the bottom left while you are in a call."],
    "text-replace": ["Write the rules in the options. They count for each message you send."],
    "block-keywords": ["Write the words in the options."],
    "desktop-themes": ["Put .theme.css files in the themes folder and turn them on in the Themes tab."],
    "font-changer": ["Choose the font in the options."],
}


def key(name):
    return "".join(c for c in name.lower() if c.isalnum() and c.isascii())


for name, text in {
    "FakeMuteAndDeafen": "There is no button. Choose in the options how you look, then join a call, or mute and unmute once.",
    "NameChanger": "Set a local display name or username in the plugin settings. Clear both to reset. Server nicknames take priority until Override server nicknames is enabled. A local display name takes priority over the local username. Leave Display name blank to show your local username, even with a Discord display name. On Windows x64, supported chat and member rows use the primary name and profiles also show the local username. The account name on Discord stays the same.",
    "MessageLogger": "Enable MessageLogger in Plugins. In the open chat, observed deletions stay red and earlier edits appear above the message. Image previews depend on Discord's cache and attachment availability.",
    "GatewayLogger": "There is no button. The names go to Snowcord's log.",
}.items():
    use[name] = [text]

BY_ITSELF = "There is no button. It works by itself while it is on."
rows = {key(name): lines or [BY_ITSELF] for name, lines in use.items()}
own = sys.argv[2]
for name in OWN:
    assert os.path.isdir(os.path.join(own, name)), name
for name in sorted(os.listdir(own)):
    if not name.startswith(".") and os.path.isdir(os.path.join(own, name)):
        rows.setdefault(key(name), OWN.get(name, [BY_ITSELF]))

for removed in open("excluded-plugins.txt", encoding="utf-8").read().splitlines():
    rows.pop(key(removed), None)

out = ['//! How each plugin is used and where its buttons are. Written by `usage.py` from the table the\n//! plugins are built from, so it isn\'t edited by hand.\n\n/// How to use the plugin called `name`, a line each.\npub(in super::super) fn of(name: &str) -> Option<&\'static str> {\n   let key = super::provider::key(name);\n   LIST\n      .binary_search_by_key(&key.as_str(), |&(name, _)| name)\n      .ok()\n      .map(|at| LIST[at].1)\n}\n\n#[rustfmt::skip]\nconst LIST: &[(&str, &str)] = &[\n']
for name, lines in sorted(rows.items()):
    text = "\\n".join(line.replace("\\", "\\\\").replace('"', '\\"') for line in lines)
    out.append(f'   ("{name}", "{text}"),\n')
out.append("];\n\n#[test]\nfn finds_its_plugins() {\n   assert!(LIST.is_sorted_by(|a, b| a.0 < b.0));\n   assert!(of(\"FileUpload\").is_some_and(|text| text.contains(\"Upload to File Host\")));\n   assert!(of(\"pin-dms\").is_some());\n}\n")
open(sys.argv[1], "w", encoding="utf-8", newline="").write("".join(out))
print(len(rows), "plugins;", sum(lines == [BY_ITSELF] for lines in rows.values()), "work by themselves:")
print(" ".join(name for name, lines in sorted(rows.items()) if lines == [BY_ITSELF]))
