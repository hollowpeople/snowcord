# Plugins

428 plugins: 205 from Equicord, 61 from Illegalcord, 1 from Larpcord, 6 from the engine, 126 from Vencord, 29 from Vencord, changed by Equicord.
`scripts/pluginlist.py` writes this file. Don't change it by hand.

Equicord's and Vencord's plugins are Equicord-2's own code for Phoenix. Illegalcord's run from their original source on the layer in
`engine/plugins/illegalcord/_runtime`. NameChanger is a
port of [Larpcord's](https://github.com/aquaxs1/Larpcord), GPL-3.0-or-later. What a plugin did by patching Discord's web page can't happen in Phoenix, so some have less than the original.
They were tested with made-up data, not on a real account.

Equicord-2 is not finished either. **47 of its plugins are marked `not working yet`**: they are listed and may have settings, but do nothing
in Phoenix yet. The ones marked `partly` have something missing. [Equicord-2's own list](engine/docs/parity.md) says what, though its code has moved on since.

| Plugin | From | State | What it does |
| --- | --- | --- | --- |
| 1FA | Illegalcord |  | hide the 2fa moderation warning because annoying |
| AccountPanelServerProfile | Vencord | partly | Right click your account panel in the bottom left to view your profile in the current server |
| AddAttachments | Vencord | partly | Allows you to add new attachments while editing messages |
| AdvancedPermissions | Equicord |  | Show advanced permissions card by default. |
| AltKrispSwitch | Equicord |  | Makes the Noise Suppression Popout switch between None and Krisp instead of Krisp and Standard |
| AlwaysAnimate | Vencord | partly | Animates anything that can be animated |
| AlwaysExpandProfiles | Equicord |  | Always expands profile popouts to the full modal |
| AlwaysExpandRoles | Vencord, changed by Equicord |  | Always expands the role list in profile popouts |
| AlwaysTrust | Vencord, changed by Equicord | partly | Removes the annoying untrusted domain and suspicious file popup |
| Animalese | Equicord |  | Plays animal crossing animalese for every message sent (they yap a lot) |
| AnonLi | Illegalcord |  | Uploads encrypted files to Anon.li Drop from the upload button context menu. |
| AnonymiseFileNames | Vencord, changed by Equicord |  | Anonymise uploaded file names |
| AtSomeone | Equicord | partly | Mention someone randomly |
| AutoDNDWhilePlaying | Equicord |  | Automatically updates your online status (online, idle, dnd) when launching games |
| AutoJumpToMessage | Equicord |  | Automatically opens the channel from new messages. |
| AutoZipper | Equicord |  | Automatically zips specified file types and folders before uploading to Discord |
| BadgeAPI | The engine |  | API to add badges to users. |
| BadgeSelector | Illegalcord |  | Customize user badges - add, remove, or hide any Discord badge |
| BannersEverywhere | Equicord | partly | Displays banners in the member list  |
| BetterActivities | Equicord | partly | Shows activity icons in the member list and allows showing all activities |
| BetterAudioPlayer | Equicord | partly | Adds a spectrograph and oscilloscope visualizer to audio attachment players. |
| BetterBackreading | Equicord | partly | Improve backreading with earlier message loading and less rubberbanding. |
| BetterBanReasons | Equicord | partly | Create custom reasons to use in the Discord ban modal, and/or show a text input by default instead of the options. |
| BetterBlockedUsers | Equicord | partly | Allows you to search in blocked users list, make names selectable in settings, skips blocked profile prompt, and groups blocked / ignored messages. |
| BetterCommands | Equicord | partly | Enhances the command system with miscellaneous improvements. |
| BetterFolders | Vencord, changed by Equicord | partly | Shows server folders on dedicated sidebar and adds folder related improvements |
| BetterForwards | Equicord | partly | Message forward utilities including NSFW bypass and UI improvements. |
| BetterGifAltText | Vencord | partly | Change GIF alt text from simply being 'GIF' to containing the gif tags / filename |
| BetterGifPicker | Vencord |  | Makes the gif picker open the favorite category by default |
| BetterImageEditor | Equicord | partly | Keeps a shelf of your pictures in the avatar and banner editor, and remembers how you cropped each one. |
| BetterInvites | Equicord | partly | See invites expiration date, view inviter profile and preview servers before joining by clicking the name |
| BetterMutualServers | Equicord | partly | Shows roles and join dates in the Mutual Servers list. |
| BetterPlusReacts | Equicord | partly | The amount of plus before :emoji: is the message to add it to |
| BetterPollDetails | Equicord | partly | Shows poll percentages and vote counts before voting or expiration without disabling the ability to vote |
| BetterRoleContext | Vencord | partly | Adds options to copy role color / edit role / view role icon when right clicking roles in the user profile or in the member list |
| BetterRoleDot | Vencord | not working yet | Copy role colour on RoleDot (accessibility setting) click. Also allows using both RoleDot and coloured names simultaneously |
| BetterSearch | Vencord | not working yet | Allows you to use channel message search options that aren't normally available |
| BetterSessions | Vencord | partly | Enhances the sessions (devices) menu. Allows you to view exact timestamps, give each session a custom name, and receive notifications about new sessions. |
| BetterSettings | Vencord | partly | Enhances your settings-menu-opening experience |
| BetterTimeMention | Equicord | partly | Lets @time take durations like 24m or 2 hours and zoned times like UTC 02:45, 0300 GMT+2 or Europe/Berlin 15:00. |
| BetterUploadButton | Vencord | partly | Upload with a single click, open menu with right click |
| BetterYouTubeEmbeds | Vencord, changed by Equicord | partly | Block ads & bypass UMG blocks |
| BiggerStreamPreview | Vencord |  | This plugin allows you to enlarge stream previews |
| BlockKeywords | Equicord | partly | Blocks messages containing specific user-defined keywords, as if the user sending them was blocked. |
| BlockKrisp | Equicord |  | Prevent Krisp from loading |
| BlurNSFW | Vencord, changed by Equicord | partly | Blur attachments in NSFW channels until hovered |
| BoostCounts | Illegalcord |  | Shows all the boosters in the server and the number of boosts for each booster. |
| BypassPinPrompt | Equicord |  | Bypass the pin prompt when using the pin functions |
| BypassStatus | Equicord |  | Still get notifications from specific sources when in do not disturb mode. Right-click on users/channels/guilds to set them to bypass do not disturb mode. |
| CallTimer | Vencord, changed by Equicord | partly | Add a call timer for your own call above the account bar. |
| CancelFriendRequest | Equicord |  | Adds a way to cancel outgoing friend requests from profiles. |
| ChannelBadges | Equicord | not working yet | Adds badges to channels based on their type |
| ChannelTabs | Equicord | partly | Group your commonly visited channels in tabs, like a browser |
| CharacterCounter | Vencord | partly | Adds a character counter to the chat input |
| ClanSwitcher | Illegalcord |  | Automatically rotates Discord clan tags at a configurable interval. |
| CleanChannelName | Equicord | partly | Remove emoji and decoration from channel names. Reverts to the original while you're editing the channel. |
| CleanerChannelGroups | Equicord |  | Hides all channels in collapsed categories, even if they have unread messages. |
| ClearURLs | Vencord |  | Automatically removes tracking elements from URLs you send |
| ClickableRoles | Equicord |  | Click on roles in user profiles and the member list to see which members have them. |
| ClientDiagnostics | Illegalcord |  | Profiles plugins and monitors client memory growth, possible leaks, and responsiveness. |
| ClientIcon | Illegalcord |  | Changes the client icon, including its Windows taskbar icon. |
| ClientSideBlock | Equicord | partly | Allows you to locally hide almost all content from any user |
| ClientTheme | Vencord |  | Recreation of the old client theme experiment. Add a color to your Discord client theme |
| ClipsEnhancements | Equicord | partly | Add more Clip FPS and duration options, custom clip length, RPC tagging and more |
| ClipUpload | Equicord | not working yet | Adds a button to upload a local video file as a Discord clip. |
| CollapsibleUI | Equicord |  | Native collapsible channel, member, chat button, and user area surfaces. |
| ColorSighted | Vencord |  | Removes the colorblind-friendly icons from statuses, just like 2015-2017 Discord |
| CommandPalette | Equicord | partly | Raycast style command palette for running actions anywhere in Discord |
| ConfigEditor | Illegalcord |  | Edit client settings live, create named backups and remove unused plugin configuration. |
| ConsoleJanitor | Vencord | not working yet | Disables annoying console messages/errors |
| ConsoleShortcuts | Vencord | partly | Adds shorter Aliases for many things on the window. Run `shortcutList` for a list. |
| ContentWarning | Equicord | partly | Allows you to specify certain trigger words that will be blurred by default. Hovering/Clicking on the blurred content will reveal it. |
| ContributorBadges | Equicord |  | Adds the Equicord and Vencord contributor badges. |
| CopyEmojiMarkdown | Vencord | partly | Allows you to copy emojis as formatted string (<:blobcatcozy:1026533070955872337>) |
| CopyFileContents | Vencord | partly | Adds a button to text file attachments to copy their contents |
| CopyProfileColors | Equicord |  | A plugin to copy people's profile gradient colors to clipboard. |
| CopyStatusUrls | Equicord | not working yet | Copy the users status url when you right-click it |
| CopyUserMention | Equicord |  | Adds a button to copy user's mention on the user context menu, works best with ValidUser. |
| CopyUserURLs | Vencord |  | Adds a 'Copy User URL' option to the user context menu. |
| CrashHandler | Vencord | not working yet | Utility plugin for handling and possibly recovering from crashes without a restart |
| CursorBuddy | Equicord | partly | Adds a sprite that follows your cursor. |
| CustomCommands | Vencord | partly | Allows you to create custom slash commands / tags |
| CustomDNS | Illegalcord |  | Resolve Discord hosts through DNS.SB, Quad9, or custom DNS servers. |
| CustomFolderIcons | Equicord | partly | Customize folder icons with any png |
| CustomIdle | Vencord | partly | Allows you to set the time before Discord goes idle (or disable auto-idle) |
| CustomRPC | Vencord | partly | Add a fully customisable Rich Presence (Game status) to your Discord profile |
| CustomSounds | Equicord |  | Customize Discord's sounds. |
| CustomStatusTimeouts | Equicord | not working yet | Adds configurable timeout presets to the status (presence) menu. |
| CustomStreamPreview | Illegalcord |  | Replace your stream preview with your own images, with profiles and a slideshow. |
| CustomTimestamps | Equicord | partly | Custom timestamps on messages and tooltips |
| CustomUserColors | Equicord | partly | Lets you add a custom color to any user, anywhere! Highly recommend to use with typingTweaks and roleColorEverywhere |
| Dearrow | Vencord | partly | Makes YouTube embed titles and thumbnails less sensationalist, powered by Dearrow |
| Declutter | Equicord | partly | Cleans up Discord by removing non-essential UI elements like profile effects, shop tabs, boosts, and more. |
| DecodeBase64 | Equicord |  | Decode base64 content of any message and copy the decoded content. |
| Decor | Vencord, changed by Equicord | partly | Create and use your own custom avatar decorations, or pick your favorite from the presets. |
| DetectBlock | Illegalcord |  | Detects users who have blocked you and warns when they appear in voice channels or group DMs. |
| DevTools | The engine |  | Unlock and toggle Phoenix's developer tools. |
| DirectFileDownload | Vencord | not working yet | Directly download files from Discord instead of opening them in the browser |
| DisableAnimations | Illegalcord |  | Disables most of Discord's animations. |
| DisableCallIdle | Vencord | partly | Disables automatically getting kicked from a DM voice call after 3 minutes and being moved to an AFK voice channel. |
| DisableCameras | Equicord | partly | Disables cameras in a call by default |
| DiscordCleaner | Illegalcord |  | Clears Discord cache, logs and old temporary files. |
| DiscordDevBanner | Equicord | not working yet | Enables the Discord developer banner, in which displays the build-ID |
| DiscordHardened | Illegalcord |  | Reduces tracking with a request firewall, warns about suspicious attachments and hides embeds from unknown domains. |
| DiscordLock | Illegalcord |  | Locks Discord on startup, on inactivity, and on specified servers/channels/DMs. |
| DontRoundMyTimestamps | Vencord | partly | Always rounds relative timestamps down, so 7.6y becomes 7y instead of 8y |
| DownloadAllAttachments | Equicord | partly | Adds a popover button to download all attachments in a message at once. |
| DraftNavigator | Equicord | partly | Search unsent drafts, preview their text, and jump to the channel. |
| DragFavoriteEmotes | Equicord | not working yet | Adds the ability to change the order of your favorite emotes |
| Dragify | Equicord | not working yet | Drop users, channels, or servers into chat to insert mentions or invites. |
| DuplicateCategory | Equicord |  | Adds an option to duplicate a category with the same permissions. |
| EditUsers | Vencord | partly | Customize how users appear in your Discord client. |
| EmbeddedURLs | Illegalcord |  | Turns plain social links into embeddable URLs so posts and videos are fully viewable in Discord instead of forcing users to open the external site. |
| EquicordHelper | Equicord | partly | Used to provide support and fix discord caused crashes. |
| EquicordToolbox | The engine |  | Open Snowcord quick actions from the title bar. |
| Equissant | Equicord |  | Crossant every specified amount of clicks :trolley: |
| EquiTweaks | Equicord | partly | A collection of small tweaks and fixes for Discord. |
| ExitSounds | Equicord | partly | Play soundboard sounds when you disconnect from voice. |
| Experiments | Vencord, changed by Equicord | partly | Enable Access to Experiments & other dev-only features in Discord! |
| ExportMessages | Equicord | partly | Allows you to export any message to a file |
| ExpressionManager | Vencord | partly | Clone Emotes & Stickers. Adds context menu options to quickly clone, edit, or delete them. Also adds Copy & Save options for stickers |
| F8Break | Vencord | not working yet | Pause the client when you press F8 with DevTools (+ breakpoints) open. |
| FakeNitro | Vencord | partly | Allows you to send fake emojis/stickers, use nitro themes, and stream in nitro quality |
| FakeProfileThemes | Vencord | not working yet | Allows profile theming by hiding the colors in your bio thanks to invisible 3y3 encoding |
| FastDeleteChannels | Equicord | partly | Adds a trash icon to delete channels |
| FavoriteAnything | Equicord | partly | Favorite any image, video, or file attachment |
| FavoriteEmojiFirst | Vencord, changed by Equicord |  | Puts your favorite emoji first in the emoji autocomplete and also has emoji alias. |
| FileUpload | Equicord | partly | Upload files to hosting services like Zipline, Nest, S3, and WebDAV |
| FindReply | Equicord | partly | Jumps to the earliest reply to a message in a channel (lets you follow past conversations more easily). |
| FixCodeblockGap | Vencord | partly | Removes the gap between codeblocks and text below it |
| FixFileExtensions | Equicord |  | Fixes file extensions by renaming them to a compatible supported format if possible |
| FixImagesQuality | Vencord | partly | Improves quality of images by loading them at their original resolution |
| FixSpotifyEmbeds | Vencord | partly | Fixes spotify embeds being incredibly loud by letting you customise the volume |
| FlattenCopyServerInfo | Illegalcord |  | Puts the Copy Server Info items straight into the server context menu. |
| FloeP2PService | Illegalcord |  | Shares files and folders through Floe P2P CLI sessions. |
| FolderNotificationSettings | Illegalcord |  | Adds notification settings to folders for bulk changes |
| FollowUser | Illegalcord |  | Adds a follow option in the user context menu to always be in the same VC as them |
| FollowVoiceUser | Equicord | partly | Follow a friend in voice chat. |
| FontLoader | Equicord |  | Loads any font from Google Fonts |
| ForceOwnerCrown | Vencord |  | Force the owner crown next to usernames even if the server is large. |
| FrequentQuickSwitcher | Equicord | not working yet | Rewrites and filters the quick switcher results to be your most frequent channels |
| FriendCodes | Equicord | not working yet | Generate FriendCodes to easily add friends |
| FriendInvites | Vencord |  | Create and manage friend invite links via slash commands (/create friend invite, /view friend invites, /revoke friend invites). |
| FriendTags | Equicord | partly | Allows you to filter by custom tags in the quick switcher by starting a search with & |
| FullSearchContext | Vencord | partly | Makes the message context menu in message search results have all options you'd expect |
| FullVCPFP | Equicord | partly | Makes avatars take up the entire vc tile |
| GameActivityToggle | Vencord | partly | Adds a button next to the mic and deafen button to toggle game activity. Right click it to toggle Spotify activity. |
| GatewayLogger | Illegalcord |  | Logs gateway events to the console with optional full payloads. |
| GhostClient | Illegalcord |  | Reduces visible client mod clues in activities and screen captures. |
| Ghosted | Equicord | partly | A cute ghost will appear if you don't answer their DMs |
| GifCollections | Equicord | partly | Allows you to create collections of gifs. |
| GifMaker | Equicord | partly | Create and caption GIFs from any media in chat or the GIF picker. |
| GifPaste | Vencord |  | Makes picking a gif in the gif picker insert a link into the chatbox instead of instantly sending it |
| GifProviderSwitcher | Vencord |  | Allows you to use Tenor or Giphy GIF search instead of Klipy |
| GitHubRepos | Equicord | partly | Displays a user's public GitHub repositories in their profile |
| GlobalBadges | Equicord | partly | Adds global badges from other client mods |
| GoogleThat | Equicord |  | Adds a command to send a internet search link |
| GpuBinder | Illegalcord |  | Forces Discord to stay bound to a specific GPU even after updates by managing Windows Registry keys. |
| GreetStickerPicker | Vencord | partly | Allows you to use any greet sticker instead of only the random one by right-clicking the 'Wave to say hi!' button |
| GuildPickerDumper | Equicord | partly | Context menu to dump and download a server's emojis and stickers. |
| HideChatButtons | Equicord | partly | Able to hide the chat buttons |
| HideMedia | Vencord |  | Hide attachments and embeds for individual messages via hover button |
| HideMessages | Equicord | partly | Temporarily hide messages and DMs until you restart. |
| HideServers | Equicord | partly | Allows you to hide servers from the guild list and quick switcher by right clicking them |
| HisakosOptimizations | Illegalcord |  | Reduces animation overhead. |
| HomeTyping | Equicord | not working yet | Changes the home button to a typing indicator if someone in your dms is typing |
| HopOn | Equicord | partly | Hop on! Opens a configurable URL when a message matches a custom regex in the current channel. |
| Husk | Equicord |  | Adds Husk button (check settings to change used emoji) |
| IconViewer | Equicord | partly | Adds a new tab to settings to preview all icons. |
| IdleAutoRestart | Equicord |  | Automatically restarts the client after being idle for a configurable amount of time, but avoids restarting while you are in VC. |
| IgnoreActivities | Vencord | partly | Ignore activities from showing up on your status ONLY. You can configure which ones are specifically ignored from the Registered Games and Activities tabs, or use the general settings below |
| IgnoreCalls | Equicord | partly | Allows you to ignore calls from specific users or dm groups. |
| IGP | Illegalcord |  | Illegalcord PGP encryption. |
| IllegalcordAnnouncements | Illegalcord |  | Shows Illegalcord Telegram and GitHub announcements. |
| IllegalcordDynamicIsland | Illegalcord |  | Adds a Dynamic Island for Spotify, SoundCloud, calls, screen sharing, and notifications. |
| IllegalcordEasterEgg | Illegalcord |  | Shows random Illegalcord loading jokes. |
| IllegalcordTutorial | Illegalcord |  | Shows a first-run guided tutorial for Illegalcord features. |
| IllegalMessageLogger | Illegalcord |  | Persistently logs deleted and edited messages with batched storage, pagination, search and automatic maintenance. |
| ILoveSpam | Vencord | partly | Do not hide messages from 'likely spammers' |
| ImageFilename | Vencord | not working yet | Display the file name of images & GIFs as a tooltip when hovering over them |
| ImageLink | Vencord | partly | Never hide image links in messages, even if it's the only content |
| ImageZoom | Vencord | partly | Lets you zoom in to images and gifs. Use scroll wheel to zoom in and shift + scroll wheel to increase lens radius / size |
| ImplicitRelationships | Vencord | not working yet | Shows your implicit relationships in the Friends tab. |
| Ingtoninator | Equicord |  | Suffixes 'ington' to a random word in your message |
| InRole | Equicord | partly | Know who is in a role with the role context menu or /inrole command (read plugin info!) |
| InstantScreenshare | Equicord | partly | Instantly screenshare when joining a voice channel with support for desktop sources, windows, and video input devices (cameras, capture cards) |
| InvisibleChat | Equicord | partly | Encrypt your Messages in a non-suspicious way! |
| InviteDefaults | Equicord | partly | Allows you to edit the default values when creating server invites. |
| IrcColors | Vencord | not working yet | Makes username colors in chat unique, like in IRC clients |
| IRememberYou | Equicord | partly | Locally saves everyone you've been communicating with (including servers), in case of lose |
| JumpTo | Equicord |  | Adds context menu options to jump to the start or bottom of a channel/DM. |
| JumpToTop | Vencord | partly | Adds a button to jump to the first message in a channel |
| KeepCurrentChannel | Vencord | partly | Attempt to navigate to the channel you were in before switching accounts or loading Discord. |
| KeyboardNavigation | Equicord | partly | Allows you to navigate the UI with a keyboard. |
| KeyboardSounds | Equicord |  | Adds OperaGX or osu! sound effects when typing on your keyboard. |
| KeywordNotify | Equicord | partly | Sends a notification if a given message matches certain keywords or regexes |
| LarpCord | Illegalcord |  | Visually customize your local Discord profile preview with names, avatars, banners, badges and effects. |
| LastActive | Equicord | partly | A plugin to jump to last active message from yourself or another user in a channel/server. |
| LegalWarnings | Illegalcord |  | Displays legal and responsible use warnings for Illegalcord plugins. |
| LimitlessScreenshare | Equicord | partly | Adds a slider for screenshare resolution and fps. |
| LoadingQuotes | Vencord | partly | Replace Discords loading quotes |
| LoginWithQR | Equicord | partly | Allows you to login to another device by scanning a login QR code, just like on mobile! |
| MarkdownTables | Equicord | partly | Render GitHub-style markdown tables below Discord messages. |
| MediaPlaybackSpeed | Equicord | partly | Allows changing the (default) playback speed of media embeds |
| MemberCount | Vencord | partly | Shows the number of online members, total members, and users in voice channels on the server - in the member list and tooltip. |
| MentionAvatars | Vencord | partly | Shows user avatars and role icons inside mentions |
| MessageBurst | Equicord | partly | Merges messages sent within a time period with your previous sent message if no one else sends a message before you. |
| MessageClickActions | Vencord, changed by Equicord | partly | Customize click actions on messages. |
| MessageColors | Equicord | partly | Displays color codes like #FF0042 inside of messages |
| MessageFetchTimer | Equicord | partly | Shows how long it took to fetch messages for the current channel |
| MessageLatency | Vencord |  | Displays an indicator for messages that took ≥n seconds to send |
| MessageLinkEmbeds | Vencord | partly | Adds a preview to messages that link another message |
| MessageLinkTooltip | Equicord | partly | Adds a tooltip with a message preview when hovering over message links, replies, and forwarded messages. |
| MessageLogger | Vencord, changed by Equicord | partly | Temporarily logs deleted and edited messages. |
| MessageLoggerEnhanced | Equicord | partly | Improves MessageLogger with edited message history, ghost ping detection and more |
| MessageNotifier | Equicord |  | Get toasts for when chosen users send a message |
| MessagePeek | Equicord | partly | Shows the last message preview and timestamp in the Direct Messages list. |
| MessageTranslate | Equicord | partly | Auto translate messages to your language with caching, per-channel toggles, and more options. |
| MicLoopbackTester | Equicord |  | Adds mic loopback test icon to the user panel |
| MiddleClickTweaks | Equicord | partly | Various middle click tweaks, such as with pasting and link opening. |
| MoreCommands | Equicord | partly | Adds various fun and useful commands |
| MoreQuickReactions | Vencord, changed by Equicord | not working yet | Improves the quick react buttons in the message context menu. |
| MoreStickers | Equicord | partly | Adds sticker packs from other social media platforms. (e.g. LINE) |
| MoreUserTags | Equicord | partly | Adds tags for webhooks and moderative roles (owner, admin, etc.) |
| Moyai | Equicord |  | Plays a 🗿 sound effect whenever a moyai emoji is sent, reacted, or used as a voice effect in your current channel. |
| MultiInstance | Illegalcord |  | Opens extra Snowcord windows with separate Discord sessions. |
| MusicControls | Equicord | partly | Music Controls and Lyrics for multiple services  |
| MusicRichPresence | Vencord |  | Rich Presence for Last.FM/Listenbrainz |
| MutedServersActivityBadge | Vencord | not working yet | Keeps the servers activity badge visible even when server is muted. |
| MutualGroupDMs | Vencord | partly | Shows mutual group dms in profiles |
| NameChanger | Larpcord |  | Change your display name and username locally. Only you see it, your account stays the same. |
| NeverPausePreviews | Equicord |  | Prevents in-call/PiP previews (screenshare, streams, etc) from pausing even if the client loses focus |
| NewGuildSettings | Vencord, changed by Equicord | partly | Automatically mute new servers and change various other settings upon joining |
| NewPluginsManager | Equicord | partly | Utility that notifies you when new plugins are added to Equicord |
| NoAccountGate | Equicord |  | Skip the "No Access" screen that says this client isn't available for your account or is only for select users. |
| NoBlockedMessages | Vencord, changed by Equicord | partly | Hide all blocked/ignored messages from chat completely. |
| NoBuildExpiry | The engine |  | Keep using this Discord build after it expires. |
| NoDevtoolsWarning | Vencord | not working yet | Disables the 'HOLD UP' banner in the console. As a side effect, also prevents Discord from hiding your token, which prevents random logouts. |
| NoF1 | Vencord | partly | Disables F1 help bind. |
| NoMaskedUrlPaste | Vencord | partly | Pasting a link while having text selected will not paste as masked URL |
| NoMiddleClickPaste | Vencord | partly | Disable Linux middle-click paste - Linux only |
| NoMosaic | Vencord | partly | Removes Discord image mosaic |
| NoNitroUpsell | Equicord |  | Removes all of Discord's nitro upsells by tricking the client into thinking you have nitro. |
| NoOnboardingDelay | Vencord | not working yet | Skips the slow and annoying onboarding delay |
| NoPendingCount | Vencord | partly | Removes the ping count of incoming friend requests, message requests, and nitro offers. |
| NoProfileThemes | Vencord | partly | Completely removes Nitro profile themes from everyone but yourself |
| NoPushToTalk | Equicord |  | Bypasses the push-to-talk requirement for voice activity in channels that enforce it. |
| NoReplyMention | Vencord | partly | Disables reply pings by default |
| NormalizeMessageLinks | Equicord | not working yet | Strip canary/ptb from message links |
| NoRoleHeaders | Equicord | partly | We are all equal!! Removes the role headers in the member list. |
| NoRPC | Equicord |  | Disables Discord's RPC server. |
| NoServerEmojis | Vencord | partly | Do not show server emojis in the autocomplete menu. |
| NoSystemBadge | Equicord | partly | Disables the taskbar and system tray unread count badge. |
| NotificationTitle | Equicord | partly | Makes desktop notifications more informative |
| NotificationVolume | Vencord |  | Save your ears and set a separate volume for notifications and in-app sounds |
| NoTrack | The engine |  | Block Discord's analytics and Sentry crash reporting. |
| NoTypingAnimation | Vencord |  | Disables the CPU-intensive typing dots animation |
| NoUnblockToJump | Vencord | not working yet | Allows you to jump to messages of blocked or ignored users and likely spammers without unblocking them |
| OnePingPerDM | Vencord, changed by Equicord | partly | If unread messages are sent by a user in DMs multiple times, you'll only receive one audio ping. Read the messages to reset the limit |
| OpenInApp | Vencord, changed by Equicord | not working yet | Open links in their respective apps instead of your browser |
| OpenInMpv | Equicord | partly | Opens video attachments and embeds in mpv. |
| OpSec | Illegalcord |  | Safely autocorrects outgoing messages without touching links, mentions, or code. |
| OrbolayBridge | Equicord | partly | Bridge plugin to connect Orbolay to Discord |
| OSINTToolkit | Illegalcord |  | Adds OSINT commands and quick lookup links, including CordCat Discord intelligence tools. |
| OverrideForumDefaults | Vencord |  | Allows you to override default forum layout/sort order. you can still change it on a per-channel basis |
| PartyMode | Equicord | partly | Allows you to use party mode cause the party never ends ✨ |
| PauseInvitesForever | Vencord |  | Brings back the option to pause invites indefinitely that stupit Discord removed. |
| PermissionFreeWill | Vencord | not working yet | Disables the client-side restrictions for channel permission management. |
| PermissionsViewer | Vencord | partly | View the permissions a user or channel has, and the roles of a server |
| PetPet | Vencord | not working yet | Adds a /petpet slash command to create headpet gifs from any image |
| PictureInPicture | Vencord | not working yet | Adds picture in picture to videos (next to the Download button) |
| PinDMs | Vencord | partly | Allows you to pin private channels to the top of your DM list. To pin/unpin or re-order pins, right click DMs |
| PingNotifications | Equicord |  | Customizable notifications with improved mention formatting |
| PinIcon | Equicord | partly | Adds a pin icon to pinned messages |
| PlainFolderIcon | Vencord |  | Dont show the small guild icons in folders |
| PlatformIndicators | Vencord, changed by Equicord | partly | Adds platform indicators (Desktop, Mobile, Web...) to users |
| PlatformSpoofer | Illegalcord |  | Spoof what platform or device you're on |
| PolishWording | Equicord |  | Tweaks your messages to make them look nicer and have better grammar. See settings |
| PresenceLab | Illegalcord |  | Local-only dashboard for operators, targets, and manually logged experimental presence sessions. |
| PreviewMessage | Vencord | partly | Lets you preview your message before sending it. |
| PrivateSearchBrowser | Illegalcord |  | Opens a private search engine in your browser's private window. |
| ProfileSets | Equicord | partly | Allows you to save and load different profile presets. |
| Questify | Equicord | partly | Enhance specific Quest features, disable annoyances, or completely remove Quests. |
| QuickMention | Vencord |  | Adds a quick mention button to the message actions bar |
| QuickReply | Vencord | not working yet | Reply to (ctrl + up/down) and edit (ctrl + shift + up/down) messages via keybinds |
| QuickThemeSwitcher | Equicord | partly | Quickly switch between themes using keyboard shortcuts. |
| Quoter | Equicord | not working yet | Adds the ability to create an inspirational quote image from a message. |
| RamOptimizer | Illegalcord |  | Adaptively reduces memory used by Discord's Electron processes while in the background. |
| RandomVoice | Equicord | partly | Adds a button near mute to join a random voice channel. |
| ReactErrorDecoder | Vencord | not working yet | Replaces "Minified React Error" with the actual error. |
| ReactionTimestamps | Equicord | not working yet | Shows each reaction time in the reaction popout. |
| ReadAllNotificationsButton | Vencord |  | Read all server notifications with a single button click! |
| RecentDMSwitcher | Equicord | partly | Ctrl+Tab between most recently used DMs (Ctrl+Shift+Tab reverse) |
| RelationshipNotifier | Vencord | partly | Notifies you when a friend, group chat, or server removes you. |
| RemixRevived | Equicord | not working yet | Revives Remix and brings it to Desktop |
| RepeatMessages | Equicord |  | Allows you to repeat messages quickly. If you hold shift while clicking the Repeat option, it will reply to the message. |
| ReplaceGoogleSearch | Vencord | partly | Replaces the Google search with different Engine(s) |
| ReplyPingControl | Equicord |  | Control whether to always or never get pinged on message replies, with whitelist and blacklist features |
| ReplyTimestamp | Vencord | not working yet | Shows a timestamp on replied-message previews |
| RevealAllSpoilers | Vencord | not working yet | Reveal all spoilers in a message by Ctrl-clicking a spoiler, or in the chat with Ctrl+Shift-click |
| ReverseImageSearch | Vencord | partly | Adds ImageSearch to image context menus |
| ReviewDB | Vencord, changed by Equicord | partly | Review other users (Adds a new settings to profiles) |
| RichMagnetLinks | Equicord | partly | Renders magnet links like message links |
| RichPresence | Equicord | partly | Unified rich presence hub for AudioBookShelf, osu!, stats.fm, Jellyfin, Plex, Navidrome, and Gensokyo Radio. |
| RoleColorEverywhere | Vencord | not working yet | Adds the top role color anywhere possible |
| RPCEditor | Equicord | partly | Edit the type and content of any Rich Presence |
| SaveFavoriteGIFs | Equicord |  | Export favorited GIF urls |
| ScamLinkDetector | Illegalcord |  | Detects and warns about scam links using the Discord AntiScam database |
| ScheduledMessages | Equicord | partly | Schedule messages to be sent at a specific time or after a delay. |
| ScreenShareAlert | Illegalcord |  | Sends native notifications when someone starts sharing their screen in voice. |
| SearchFix | Equicord | partly | Fixes the annoying "We dropped the magnifying glass!" error. |
| SecretRingToneEnabler | Vencord |  | Always play the secret version of the discord ringtone (except during special ringtone events) |
| SecureBookmarks | Illegalcord |  | Saves encrypted message bookmarks from the message context menu. |
| Securecord | Illegalcord |  | AES-256 end-to-end encryption for Discord. Share the same password with other users to communicate securely. |
| SecurecordOpossum | Illegalcord |  | High-Performance, Post-Quantum Resilient end-to-end encryption for Discord based on BlazingOpossum cipher. Share the same password with other users to communicate securely. |
| SecureZipper | Illegalcord |  | Encrypts Discord uploads into 7z archives with AES-256 before sending. (Required 7zip & Windows) |
| SedEnhanced | Equicord | partly | Expands on Discord's rudimentary `sed` support. |
| SekaiStickers | Equicord | not working yet | Sekai Stickers built in discord originally from github.com/TheOriginalAyaka |
| SendTimestamps | Vencord | partly | Send timestamps easily via chat box button & text shortcuts. Read the extended description! |
| SendTrail | Illegalcord |  | Tracks your newly sent messages, lets you select them, and purges them in a dedicated Illegalcord settings page. |
| ServerBadges | Illegalcord |  | Make servers you own read as natively Verified/Partnered (real header + tooltip badges), plus the real Partnered Server Owner badge on your profile. |
| ServerCloner | Illegalcord |  | Clone servers with channels, roles, permissions and community features. |
| ServerInfo | Vencord, changed by Equicord | partly | Allows you to view info about a server |
| ServerListIndicators | Vencord |  | Add online friend count or server count in the server list |
| ServerSearch | Equicord | not working yet | Navigate your servers better with a quick search button |
| Settings | The engine |  | Adds settings UI and debug info. |
| ShareClientConfig | Illegalcord |  | Share your Illegalcord configuration in chat without API keys or other sensitive values. |
| ShikiCodeblocks | Vencord | partly | Brings vscode-style codeblocks into Discord, powered by Shiki |
| ShowAllMessageButtons | Vencord | partly | Always show all message buttons no matter if you are holding the shift key or not. |
| ShowBadgesInChat | Equicord | partly | Shows the message author's badges beside their name in chat. |
| ShowConnections | Vencord | partly | Show connected accounts in user popouts and the DM sidebar |
| ShowHiddenChannels | Vencord, changed by Equicord | partly | Shows hidden channels. Discord heavily limited this functionality. More info in the plugin settings. |
| ShowHiddenThings | Vencord | partly | Displays various hidden & moderator-only things regardless of permissions. |
| ShowMessageEmbeds | Equicord |  | Adds a context menu option to show embeds for links that don't have one |
| ShowMeYourName | Vencord, changed by Equicord | partly | Display any permutation of custom nicknames, friend nicknames, server nicknames, display names, and usernames in chat. |
| ShowResourceChannels | Equicord |  | shows the channels hidden behind the server resources in the channel list |
| ShowRolesInChat | Equicord | partly | Shows a user's highest role next to their name in chat messages. Hide/show specific roles in their context menu (right-click). |
| ShowSongName | Equicord | partly | Shows song name instead of artist for Spotify activity |
| ShowTimeoutDuration | Vencord | partly | Shows how much longer a user's timeout will last, either in the timeout icon tooltip or next to it |
| SidebarChat | Equicord | partly | Open a channel or DM as a sidebar or a popout. |
| Signature | Equicord |  | Automated fingerprint/end text |
| SilenceUsers | Equicord |  | Silences @mention pings and server badge counts from specific users. Regular messages and DMs are untouched. |
| SilentDelete | Illegalcord |  | "Silently" deletes a message. Bypass message loggers by replacing the message with a placeholder. |
| SilentEdit | Illegalcord |  | "Silently" edit a message without showing the edit tag and bypass Vencord's message logger. |
| SilentGroupCall | Illegalcord |  | Start DM and group calls without ringing the other members — they can still see and join the call, they just don't get the incoming-call notification. |
| SilentMessageToggle | Vencord, changed by Equicord |  | Adds a button to the chat bar to toggle sending a silent message. |
| SilentTyping | Vencord, changed by Equicord | partly | Hide that you are typing |
| Snowfall | Equicord | partly | Let it snow on Discord |
| SongLink | Equicord |  | Adds streaming service buttons below song links |
| SongSpotlight | Equicord | partly | Show off songs on your profile |
| SortFriends | Vencord, changed by Equicord |  | Sorts friend requests by date of receipt |
| SoundcloudRPC | Illegalcord |  | Shows SoundCloud playback from WebNowPlaying as Discord Rich Presence. |
| SoundPad | Illegalcord |  | Routes local audio files through a virtual microphone device. (Beta) Require https://vb-audio.com/Cable/ |
| SplitLargeMessages | Equicord | partly | Splits oversized messages into Discord-sized chunks before sending. |
| SpotifyCrack | Vencord | partly | Free listen along, no auto-pausing in voice chat, and allows activity to continue playing when idling |
| SpotifyShareCommands | Vencord |  | Share your current Spotify track, album or artist via slash command (/track, /album, /artist) |
| StaffDetector | Illegalcord |  | Highlights staff names in red in voice channels and alerts when staff join or leave your voice channel. |
| StartupTimings | Vencord | partly | Adds Startup Timings to the Settings menu |
| StatusCycler | Illegalcord |  | Automatically rotates through custom status phrases and emojis at a configurable interval. |
| StatusPresets | Equicord | partly | Allows you to remember your statuses and set them later |
| StatusWhileActive | Equicord |  | Automatically updates your online status when in a voice channel. |
| SteamStatusSync | Equicord |  | Sync your status to Steam! (Online, Away, Invisible, or Offline.) |
| StickerBlocker | Equicord | partly | Allows you to block stickers from being displayed. |
| StickerPaste | Vencord | partly | Makes picking a sticker in the sticker picker insert it into the chatbox instead of instantly sending |
| StopAutoUnread | Equicord |  | Stops Discord from automatically bumping a channels notification setting to "All Messages" |
| Streaks | Equicord | partly | Shows a streak next to a user when you exchange DMs with them on consecutive days. |
| StreamerModeOn | Vencord |  | Automatically enables streamer mode when you start streaming in Discord |
| StreamingCodecDisabler | Equicord |  | Disable video codecs of your choice for streaming and cameras. |
| StreamProofEnhanched | Illegalcord |  | Keeps Discord out of screen shares, recordings and screenshots while you stream or when you turn it on. |
| SuperReactionTweaks | Vencord | partly | Customize the limit of Super Reactions playing at once, and super react by default |
| SupportHelper | Equicord | partly | Helps us provide support to you |
| TalkInReverse | Equicord | partly | Reverses the message content before sending it. |
| TextReplace | Vencord, changed by Equicord | partly | Replace text in your messages. You can find pre-made rules in the #textreplace-rules channel in Vencord's Server |
| ThemeAttributes | Vencord | partly | Adds data attributes to various elements for theming purposes |
| ThemeLibrary | Equicord | partly | A library of themes for Vencord. |
| TidalEmbeds | Equicord | partly | Embeds TIDAL songs to make them playable in Discord. |
| Timezones | Equicord | partly | Shows the local time of users in profiles and message headers |
| Title | Equicord | partly | Replaces the window title prefix |
| ToastNotifications | Equicord | partly | Show a pop-up toast notification, configurable for DMs, group, friends, or guild channels. |
| ToggleVideoBind | Equicord | partly | Adds a customizable bind to toggle webcam. |
| ToneIndicators | Equicord | partly | Show tooltips for tone indicators like /srs, /gen, etc. in sent messages. |
| Translate | Vencord | partly | Translate messages with Google Translate, DeepL or Kagi. |
| TranslatePlus | Equicord |  | Vencord's translate plugin but with support for artistic languages! |
| TriviaAI | Equicord |  | A plugin that helps you answer trivia questions using AI. |
| TypingFriends | Illegalcord |  | See which of your friends are typing anywhere |
| TypingIndicator | Vencord, changed by Equicord | not working yet | Adds an indicator if someone is typing on a channel. |
| TypingTweaks | Vencord, changed by Equicord | not working yet | Show avatars and role colours in the typing indicator |
| Unindent | Vencord | partly | Trims leading indentation from codeblocks |
| UnitConverter | Equicord |  | Converts metric units to Imperial units and vice versa |
| UniversalMention | Equicord | partly | Mention any user, regardless of channel access. |
| UnlimitedAccounts | Equicord |  | Increases the amount of accounts you can add. |
| UnlockedAvatarZoom | Vencord |  | Allows you to zoom in further in the image crop tool when changing your avatar |
| UnreadCountBadge | Equicord | not working yet | Shows unread message count badges on channels in the channel list |
| UnsuppressEmbeds | Vencord |  | Allows you to unsuppress embeds in messages |
| UrlHighlighter | Equicord | partly | Highlights URLs in messages that match your patterns. |
| UserMessagesPronouns | Vencord | partly | Adds pronouns to chat user messages |
| UserPFP | Equicord | partly | Allows you to set local static or animated avatars for yourself and other users |
| UserVoiceShow | Vencord | partly | Shows an indicator when a user is in a Voice Channel |
| USRBG | Vencord | not working yet | Displays user banners from USRBG, allowing anyone to get a banner without Nitro |
| ValidReply | Vencord | partly | Fixes "Message could not be loaded" upon hovering over the reply |
| ValidUser | Vencord | partly | Fix mentions for unknown users showing up as '@unknown-user' (hover over a mention to fix it) |
| VcNarrator | Vencord | partly | Announces when users join, leave, or move voice channels via narrator |
| VCPanelSettings | Equicord | not working yet | Control voice settings right from the voice panel |
| ViewIcons | Vencord | partly | Makes avatars and banners in user profiles clickable, adds View Icon/Banner/Avatar Decoration entries in the user, server and group channel context menu. |
| ViewRaw | Vencord | partly | Copy and view the raw content/data of any message, channel or guild |
| VoiceButtons | Equicord | partly | Quickly DM, mute, or deafen any user right from the voice-call panel. |
| VoiceChannelLog | Equicord | partly | Logs voice channel activity including joins, leaves, soundboard, mute, camera, screenshare, and more. |
| VoiceChatDoubleClick | Vencord |  | Join voice chats via double click instead of single click |
| VoiceChatUtilities | Equicord |  | This plugin allows you to perform multiple actions on an entire channel (move, mute, disconnect, etc.) (originally by dutake) |
| VoiceDownload | Vencord |  | Adds a download to voice messages. (Opens a new browser tab) |
| VoiceJoinMessages | Equicord |  | Recieve client-side ephemeral messages when your friends join voice channels |
| VoiceMessages | Vencord, changed by Equicord | partly | Allows you to send voice messages like on mobile. To do so, right click the upload button and click Send Voice Message |
| VoiceMessagesInBackground | Equicord | partly | Keeps voice messages playing across chats with a synchronized mini player. |
| VoiceMessageTranscriber | Equicord | partly | On-device transcriptions for voice messages powered by Whisper |
| VoiceRejoin | Equicord | partly | Rejoins DM/Server call automatically when restarting Discord. |
| VoiceServerInfo | Illegalcord |  | Shows the Discord voice relay IP address, location, organization and ping. |
| VoiceStats | Equicord |  | Shows how long you've spent in voice with each user in their profile |
| VolumeBooster | Vencord |  | Allows you to set the user and stream volume above the default maximum |
| WaitForSlot | Equicord | partly | Automatically join a full voice channel when a slot opens. |
| WhitelistedEmojis | Equicord | partly | Adds the ability to disable all message emojis except for a whitelisted set. |
| WhoReacted | Vencord | not working yet | Renders the avatars of users who reacted to a message |
| WhosWatching | Equicord | not working yet | Hover over the screenshare icon to view what users are watching your stream |
| WigglyText | Equicord | partly | Adds a new markdown formatting that makes text wiggly. |
| WriteUpperCase | Equicord |  | Changes the first Letter of each Sentence in Message Inputs to Uppercase |
| XSOverlay | Vencord |  | Forwards discord notifications to XSOverlay, for easy viewing in VR |
| YMusicSync | Illegalcord |  | Control Yandex Music through Ynison and Discord RPC |
| ZeroWidthSanitizer | Illegalcord |  | Removes invisible zero-width characters from messages to prevent fingerprinting and tracking |
| ZipPreview | Equicord | partly | Previews ZIP contents inside file attachments. |

## Illegalcord's plugins that aren't here

| Plugin | Why |
| --- | --- |
| BetterMicrophone | It changes settings inside the Electron client's voice engine, which has no counterpart to reach in Phoenix |
| BetterScreenshare | It changes settings inside the Electron client's voice engine, which has no counterpart to reach in Phoenix |
| ConsoleCleaner | It filters Discord's messages in the browser's DevTools, which Phoenix doesn't have |
| CrashHandlerEnhanced | It brings the web page back after a crash. Phoenix isn't one |
| DontLimitMe | It lifts the limit that keeps people from spamming, and says itself that it gets accounts banned |
| ExpandedWidgets | It changes a check inside the web page's profile editor |
| FastGifPicker | It loads lighter previews in the web page's GIF picker. Phoenix's own already does |
| NightcordPort | It marks where Illegalcord's plugins came from in Illegalcord's list. The table above says it |
| OpenOptimizer | A hidden second name for Hisako's Optimizations, which is here |
| PhilsPluginLibrary | It only holds what BetterMicrophone and BetterScreenshare share |
| PluginStars | Snowcord's plugin list has favorites of its own |
| StereoInstaller | It replaces the voice files of the Electron client |
| StereoScreenshareAudio | It changes the browser's WebRTC. Phoenix has its own voice engine |
| WebRTCLeakPrevent | It wraps the browser's WebRTC. Phoenix has its own voice engine |
| Stalker, Surveillance, MassMention, NitroSniper, NitroSniper Nighty Ver, GhostSelfbot | Declined: they spam, spy on people or take over an account |
| AutoModBypass, FakeMuteAndDeafen, FriendshipRanks, MutualScanner, PlatformIndicatorsSpoofer | Removed at the maintainer's request, see docs/REMOVED_PLUGINS.md |
