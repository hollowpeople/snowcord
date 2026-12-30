<h1 align="left"><img src=".github/assets/snowcord-mark.png?v=4" alt="" width="28" height="28" align="absmiddle"> Snowcord</h1>

> This repository is an independent project, unaffiliated with [Paperclover's Snowcord](https://paperclover.net/snowcord/announcement).

> [!WARNING]
> Snowcord is an unofficial, independent modification built from the open-source Equicord-2 engine and credited plugin projects. It is not a leaked Discord Phoenix client build and does not distribute Discord’s client executable or proprietary source code. Obtain Discord Phoenix separately. Snowcord is not affiliated with, endorsed by, or supported by Discord or the upstream projects. Client modifications may violate Discord’s terms; use is at your own risk. This preview software has compatibility limits and no security or stability guarantee.

Snowcord adds plugins, themes and client settings to Discord Phoenix on Windows. It began as
[Legalcord Phoenix](https://github.com/conciers/legalcord-phoenix) by [conciers](https://github.com/conciers),
runs on the engine of [Equicord-2](https://github.com/Equicord/Equicord-2), and carries Equicord's, Vencord's and
[Illegalcord](https://github.com/ImHisako/Illegalcord)'s plugins.

## How to install and update

**Run the installer once. Use the launcher for every update after that.**

> [!NOTE]
> This page describes Snowcord 1.0.0, which is still a pre-release: get its files from [v1.0.0](https://github.com/hollowpeople/snowcord/releases/tag/v1.0.0).
> The latest stable release, v0.1.6, still needs Sunbird. The launcher doesn't offer pre-releases.

1. Close Discord Phoenix. You need nothing else besides Discord Phoenix itself.
2. Download `Snowcord.Installer.exe` and `Snowcord.Launcher.exe` from the [latest stable release](https://github.com/hollowpeople/snowcord/releases/latest).
3. Open the installer, confirm the Discord Phoenix folder and select **Install Snowcord**. It opens Discord again if it was open.
4. From then on Snowcord is there however you start Discord. Keep the launcher in a folder you can write to, for updates.
5. In Discord, go to **User Settings → Snowcord Settings → Plugins**. Plugins start disabled on a fresh install. Enable the ones you want.

The installer puts one file, `version.dll`, into Discord's folder and changes two bytes in Discord's program so that Windows
loads it. Uninstalling puts both back. The Snowcord that needed Sunbird is removed when you install this one. Its settings
aren't carried over.

### Keeping Snowcord up to date

- **Client updates** — Open the launcher and select **Check for updates**. When **Update Snowcord** appears, close Discord Phoenix, apply the update and launch Snowcord again. The launcher skips prereleases.
- **Launcher updates** — Open **Preferences** and select **Update launcher** when available. The launcher verifies the download and reopens itself. If you still use 0.4.0, download the latest launcher once to enable self-updates.
- **Appearance** — In **Preferences**, you can switch off the opening animation, falling stars and snowflakes, or ambient glow. The installer and launcher share these settings.

See the [installation guide](docs/INSTALL.md) and [launcher guide](docs/LAUNCHER.md) for repair, removal and older button labels.

## Plugins

See [the plugin list](PLUGINS.md) for all of them, where each comes from, and which of Illegalcord's can't run in Phoenix and why.
The plugins were tested with made-up data. Not every one has been tried in a live Discord. Some of Equicord-2's plugins aren't
finished for Phoenix: the list marks those as `not working yet` or `partly`.

## Settings tabs

| Tab | What it has |
| --- | --- |
| Snowcord | Quick actions, the notification log, and switches for the client |
| Plugins | All plugins, each with the icon of the mod it comes from |
| Themes | Your themes, QuickCSS, and importing from a link or a file |
| Updater | Updates of Snowcord itself |
| Changelog | What changed in Snowcord |
| Cloud | Keeps your settings in step through Equicord's cloud, Vencord's, or your own |
| Backup & Restore | Exports to one file, and imports it or one from Equicord or Vencord |

Some plugins add tabs of their own, such as StartupTimings, IconViewer and ThemeLibrary.

## Help and support

If the Snowcord tabs are missing, Discord updated itself: open the installer and press **Repair**.
If Sunbird is installed too, start Discord without it, since a Discord that Sunbird started has only Sunbird's plugins. If you still need help, email
[snowcord.inquiry@gmail.com](mailto:snowcord.inquiry@gmail.com).

For command-line use, the installer accepts `install`, `repair`, `uninstall`, `start` and `status`.
Use `--discord <folder>` to select a different Discord Phoenix installation.

## Build

See [docs/BUILDING.md](docs/BUILDING.md).

## License

Snowcord is GPL-3.0-or-later, like Equicord, Vencord and Illegalcord. The engine in `engine/` is Equicord-2 with changes, and the
installer puts a copy of its source into `%LOCALAPPDATA%\Snowcord`.

The window uses the Inter font, under the SIL Open Font License in `injector/assets/Inter-LICENSE.txt`.
The installer derives from the GPL-3.0 Illegalcord installer. The SC mark adapts the
[Vencord logo](https://vencord.dev/assets/logo.png) with a new first letter and colors.
See [branding and credits](docs/BRANDING.md) and [contributors](CONTRIBUTORS.md).
