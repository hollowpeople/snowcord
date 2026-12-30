<h1 align="left"><img src=".github/assets/snowcord-mark.png?v=4" alt="" width="28" height="28" align="absmiddle"> Snowcord</h1>

> This repository is an independent project, unaffiliated with [Paperclover's Snowcord](https://paperclover.net/snowcord/announcement).

> **Disclaimer:** Snowcord is an unofficial, independent modification built from the open-source Sunbird runtime and credited plugin projects. It is not a leaked Discord Phoenix client build and does not distribute Discord’s client executable or proprietary source code. Obtain Discord Phoenix separately. Snowcord is not affiliated with, endorsed by, or supported by Discord or the upstream projects. Client modifications may violate Discord’s terms; use is at your own risk. This preview software has compatibility limits and no security or stability guarantee.

Snowcord adds plugins, themes and client settings to Discord Phoenix on Windows. It builds on
[Legalcord Phoenix](https://github.com/conciers/legalcord-phoenix) by [conciers](https://github.com/conciers)
and uses [Sunbird](https://github.com/sunbird-tools/sunbird) to run plugins compiled to WebAssembly.

## How to install and update

**Run the installer once. Use the launcher for every update after that.**

Already using stable Snowcord? Skip setup and select **Check for updates** in your launcher.

1. Close Discord Phoenix. If you don't have Discord Phoenix yet, install it separately first.
2. Download and run [Snowcord.Installer.exe](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe), confirm the Phoenix folder and choose **Install Snowcord**.
3. Open **Snowcord Launcher** from the Start menu and choose **Launch Snowcord**.
4. In Discord, open **User Settings → Snowcord Settings → Plugins** and enable the plugins you want.

Setup installs the launcher and plugins automatically. It reuses an existing Sunbird launcher or downloads
[Sunbird v0.8.8 for Windows x64](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.8)
and checks its size and SHA-256 before saving a private copy. First-time setup requires internet access
if Sunbird is missing. If setup detects a conflicting loader, select a clean Phoenix folder or use the
other modification's uninstaller first. Snowcord won't remove it for you.

### Keeping Snowcord up to date

- **Client updates** — Open the launcher and select **Check for updates**. When **Update Snowcord** appears, close Discord Phoenix, apply the update and launch Snowcord again. The launcher skips prereleases.
- **Launcher updates** — Open **Preferences** and select **Update launcher** when available. The launcher verifies the download and reopens itself. If you still use 0.4.0, download the latest launcher once to enable self-updates.
- **Appearance** — In **Preferences**, you can switch off the opening animation, falling stars and snowflakes, or ambient glow. The installer and launcher share these settings.

See the [installation guide](docs/INSTALL.md) and [launcher guide](docs/LAUNCHER.md) for repair, removal and older button labels.

## Snowcord v0.1.8

The ice-blue **S** and phoenix-red **C** appear in the launcher, installer and Snowcord settings.
The running Windows client keeps its ice-blue Discord taskbar icon. The launcher and installer
open on black for one second before the logo fades in and slides left.

This release includes 203 Snowcord plugins and 59 Sunbird plugins. Enable **NameChanger** in Plugins to set your own local display name and username. It starts disabled. Clear both fields to restore Discord’s names. Friendship ranks no longer
appear beside names in chat. The installer removes the old Snowcord copy of FriendshipRanks when you update.

See [plugin coverage](PLUGINS.md) for individual ports, the [source comparison](docs/COMPARISON.md)
for upstream settings and the [blocker inventory](docs/BLOCKERS.md) for remaining work.
Check [Windows compatibility](docs/COMPATIBILITY.md) for details on Phoenix 2.0.101989.
The [v1.0.0 prerelease](https://github.com/hollowpeople/snowcord/releases/tag/v1.0.0) uses a separate engine and installer. Do not mix the two versions.

## Settings tabs

| Tab                 | What it has                                                                     |
| ------------------- | ------------------------------------------------------------------------------- |
| Snowcord           | Quick actions, the notification log, and switches for the client                |
| Plugins             | All plugins, each with the icon of the mod it comes from                        |
| Themes              | Your themes and icon packs, QuickCSS, and importing from a link or a file       |
| Updater             | Plugin updates. Use the launcher for client updates     |
| Changelog           | What changed in Illegalcord, and which plugins are new here                     |
| Cloud               | Keeps your settings in step through a folder you pick, like one in OneDrive     |
| Backup & Restore    | Exports to one file, and imports it or one from Illegalcord, Equicord or Vencord |
| Client diagnostics  | Memory, processor time and what each plugin costs                               |
| Plugin Catalog      | Sunbird's own catalog                                                           |

ProfileSets, DiscordHardened, OSINTToolkit, PresenceLab and SendTrail are in **Plugins**.
Enable the plugin, open its cog and choose **Open plugin panel** for its tools.

## Help and support

If the Snowcord tabs are missing, close Discord Phoenix and use **Launch Snowcord** in the launcher.
The first start after an update can take up to two minutes. If you still need help, email
[snowcord.inquiry@gmail.com](mailto:snowcord.inquiry@gmail.com).

For command-line use, the installer accepts `install`, `repair`, `uninstall`, `start` and `status`.
Use `--discord <folder>` to select a different Discord Phoenix installation.

## Themes

Turn on ThemeLibrary and type `/themes` for the theme library Illegalcord uses. Phoenix has no web
page to style, so a theme brings its colors, not its layout, pictures or icons. Of the library's
125 themes, 97 set colors Sunbird can apply. The rest only move or decorate things, and say so when
you pick them.

## Limits

- StatusWhileActive and AutoDNDWhilePlaying leave the status they set when you turn them off while
  they hold it.
- UnreadCountBadge, SendTrail, ReactionTimestamps and VoiceChannelLog know only what happened since
  Discord started.
- StreamProofEnhanched, Title, Snowfall and the others that say "Needs Snowcord" do nothing when
  Discord is started with plain Sunbird.
- FollowVoiceUser opens the call. You press Join yourself.
- KeyboardSounds, Moyai and Animalese make their own sounds, not the ones Illegalcord has.
- InRole and LastActive see only the members and messages Discord has loaded.
- Scheduled messages go out only while Discord runs. One it missed by a while isn't sent late.
- CustomRPC, RPCEditor and IgnoreActivities take effect when Discord next sends your activity.
- A message that MessageBurst joins or SplitLargeMessages splits is no longer a reply.
- Securecord sends nothing when it can't lock a message, and puts the text back in the message box.
  Its password sits in Sunbird's settings on this computer.
- ServerCloner copies roles, channels and permissions. Members, messages, emojis and bots stay.

## Commands

68 of them, all in the plugin MoreCommands.

- **Chance:** choose, rolldice, flipcoin, ask, randomnumber
- **Text:** mock, freaky, uwuify, morse, slap, transform, googlethat
- **Only you see:** wordcount, ping, echo, countdown, pack-commands
- **This client:** systeminfo, getuptime, gettime, pack-debug
- **Pictures:** randomanimal, nekos, anime-boys, gifroulette, petpet, imgtogif, friendcloud, savegifs, saveworkinggifs
- **Music:** track, album, artist, musiclink
- **Discord:** create-friend-invite, view-friend-invites, revoke-friend-invites, inrole, refresh, refresh-commands
- **Switches:** signature, spoiler, silent-typing
- **Your own:** tags create, tags list, tags delete
- **Faces:** anger, angry, blush, comfy, confused, crying, dissatisfaction, ending1, give, giving, happy, joy, laughing, lenny, loveee, lovegive, lovegiving, lovehappy, music, peace, sleeping, smug, stars, uwu

## Differences from Equicord

- Names have no spaces: `create friend invite` is `create-friend-invite`. `equicord-debug` and
  `equicord-plugins` are `pack-debug` and `pack-commands`, which lists this pack only.
- `refresh` and `refresh-commands` count the app commands Discord lists, but can't reload the
  client's own list.
- `inrole` covers only the members Discord has loaded, and answers in a message.
- `musiclink` sends the song's song.link page, since song.link closed its public API.
- `anime-boys` uses nekos.best, since the subreddits it used are gone.
- `systeminfo` can't see the processor, memory or screen.
- `silent-typing` has one switch for others' typing, and no chat bar button.
- `petpet` and `imgtogif` send the GIF right away.
- `album` and `artist` work from the first song that starts after Discord does.
- Replies, faces and artwork are this project's own.

## Build

See [docs/BUILDING.md](docs/BUILDING.md).

## License

The plugins and the installer are GPL-3.0-or-later, like Illegalcord and Equicord. Sunbird, and so
the changed build of it, is EUPL-1.2. Its source is in `client/`, and the installer puts a copy beside
the runtime. `tools/fiber` is from wasmtime, Apache-2.0 with the LLVM exception.

The window uses the Inter font, under the SIL Open Font License in `injector/assets/Inter-LICENSE.txt`.
The installer derives from the GPL-3.0 Illegalcord installer. The SC mark adapts the
[Vencord logo](https://vencord.dev/assets/logo.png) with a new first letter and colors.
See [branding and credits](docs/BRANDING.md) and [contributors](CONTRIBUTORS.md).
