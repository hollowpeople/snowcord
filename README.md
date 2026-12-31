<h1 align="left"><img src=".github/assets/snowcord-mark.png?v=4" alt="" width="28" height="28" align="absmiddle"> Snowcord</h1>

> This repository is an independent project, unaffiliated with [Paperclover's Snowcord](https://paperclover.net/snowcord/announcement).

> [!WARNING]
> Snowcord is an unofficial, independent modification for Discord Phoenix on Windows. It is not a leaked Discord Phoenix client build and does not distribute Discord’s client executable or proprietary source code. Obtain Discord Phoenix separately. Snowcord is not affiliated with, endorsed by, or supported by Discord or the upstream projects. Client modifications may violate Discord’s terms; use is at your own risk. This preview software has compatibility limits and no security or stability guarantee.

## How to install and update

**[Download the stable installer for Windows x64](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe)** · [Release notes](https://github.com/hollowpeople/snowcord/releases/tag/v0.1.8) · [Installation guide](docs/INSTALL.md)

> [!WARNING]
> **Antivirus false positive:** on VirusTotal, one scanner, Trapmine, flags the v0.1.8 installer (1 of 68) and launcher (1 of 67) as `Malicious.moderate.ml.score`. The other scanners don't. Trapmine is well known for false positives, and [other open-source projects get them too](https://codeberg.org/librewolf/issues/issues/1285). That name is a machine-learning score, not a known virus. The likely cause is that Snowcord loads its own DLL into Discord and its files aren't code-signed.
>
> Download Snowcord only from this repository. If anything else flags it, compare your file's SHA-256 with `SHA256SUMS.txt` on the [release page](https://github.com/hollowpeople/snowcord/releases/tag/v0.1.8).

### Stable v0.1.8

1. Install Discord Phoenix separately and close it.
2. Run **Snowcord.Installer.exe** once. Confirm the Phoenix folder and select **Install Snowcord**.
3. Open **Snowcord Launcher** from the Start menu and select **Launch Snowcord**.
4. Open **User Settings → Snowcord Settings → Plugins** and enable the plugins you want.

The installer includes Launcher v0.6.1 and [262 plugins](https://github.com/hollowpeople/snowcord/blob/v0.1.8/PLUGINS.md).
It reuses Sunbird or downloads and verifies a private copy automatically. If setup reports a conflict, choose a clean Phoenix folder or uninstall the conflicting modification first.

**Already using stable Snowcord?** Open the launcher and choose **Check for updates**. Close Phoenix before selecting **Update Snowcord**. For the launcher itself, choose **Preferences → Update launcher**. [Launcher guide](docs/LAUNCHER.md)

v0.1.8 adds **NameChanger** for Windows x64. Enable it in **Plugins** to set a local display name and username. Clear both fields to restore Discord’s names.

### Testing v1.0.5

The [v1.0.5 prerelease](https://github.com/hollowpeople/snowcord/releases/tag/v1.0.5) uses Equicord-2 and needs no Sunbird. Its installer includes its own Launcher v0.7.1. Installing it removes the older Snowcord integration and moves the old shortcuts over. Settings do not transfer. [Read the prerelease instructions first](docs/INSTALL.md#v105-prerelease).

v1.0.5 opens Discord faster and fixes Discord not coming back after its own restart.

## About this branch

The code, plugin list, settings and build instructions on `main` describe the Equicord-2 prerelease. For the stable Sunbird build, see [stable-0.1](https://github.com/hollowpeople/snowcord/tree/stable-0.1).

Snowcord adds plugins, themes and client settings to Discord Phoenix on Windows. It began as
[Legalcord Phoenix](https://github.com/conciers/legalcord-phoenix) by [conciers](https://github.com/conciers),
runs on the engine of [Equicord-2](https://github.com/Equicord/Equicord-2), and carries Equicord's, Vencord's and
[Illegalcord](https://github.com/ImHisako/Illegalcord)'s plugins. Illegalcord's carry the Snowcord icon in the app.

## Plugins

See [the plugin list](PLUGINS.md) for all of them, where each comes from, and which of Illegalcord's can't run in Phoenix and why.
The plugins were tested with made-up data. Not every one has been tried in a live Discord. Some of Equicord-2's plugins aren't
finished for Phoenix: the list marks those as `not working yet` or `partly`.

## Settings tabs

| Tab | What it has |
| --- | --- |
| Snowcord | Quick actions, the notification log, and switches for the client |
| Plugins | All plugins, each with the icon of the mod it comes from. The filter shows only Vencord's, Snowcord's or Equicord's, and one button turns all of them on or off |
| Themes | Your themes, QuickCSS, and importing from a link or a file |
| Updater | Updates of Snowcord itself |
| Changelog | What changed in Snowcord |
| Cloud | Keeps your settings in step through Equicord's cloud, Vencord's, or your own |
| Backup & Restore | Exports to one file, and imports it or one from Equicord or Vencord |

Some plugins add tabs of their own, such as StartupTimings, IconViewer and ThemeLibrary.

## Help and support

On stable, open Phoenix with **Launch Snowcord**. On the prerelease, try **Repair** if the tabs disappear after a Discord update.
On the prerelease, if Sunbird is installed too, start Discord without it, since a Discord that Sunbird started has only Sunbird's plugins. If you still need help, email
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
