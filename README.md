<h1 align="left"><img src=".github/assets/snowcord-mark.png?v=4" alt="" width="28" height="28" align="absmiddle"> Snowcord</h1>

> This repository is an independent project, unaffiliated with [Paperclover's Snowcord](https://paperclover.net/snowcord/announcement).

> [!WARNING]
> Snowcord is an unofficial, independent modification for Discord Phoenix on Windows. It is not a leaked Discord Phoenix client build and does not distribute Discord’s client executable or proprietary source code. Obtain Discord Phoenix separately. Snowcord is not affiliated with, endorsed by, or supported by Discord or the upstream projects. Client modifications may violate Discord’s terms; use is at your own risk. This software has compatibility limits and no security or stability guarantee.

## How to install and update

**[Download the stable installer for Windows x64](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe)** · [Release notes](https://github.com/hollowpeople/snowcord/releases/tag/v2.0.0) · [Installation guide](docs/INSTALL.md)

> [!WARNING]
> **Antivirus false positive:** on VirusTotal, one scanner, Trapmine, flagged the older v0.1.8 installer (1 of 68) and launcher (1 of 67) as `Malicious.moderate.ml.score`. The other scanners didn't. We haven't checked the 2.0.0 files there, so they may be flagged too. Trapmine is well known for false positives, and [other open-source projects get them too](https://codeberg.org/librewolf/issues/issues/1285). That name is a machine-learning score, not a known virus. The likely cause is that Snowcord loads its own DLL into Discord and its files aren't code-signed.
>
> Download Snowcord only from this repository. If anything else flags it, compare your file's SHA-256 with `SHA256SUMS.txt` on the [release page](https://github.com/hollowpeople/snowcord/releases/latest).

### Snowcord 2.0

1. Install Discord Phoenix separately and close it.
2. Run **Snowcord.Installer.exe**. Check the Phoenix folder and select **Install Snowcord**.
3. Start Discord as you always do. The first start after installing takes longer.
4. Open **User Settings → Snowcord Settings → Plugins** and enable the plugins you want. They all start off.

It needs no other program. The installer includes Launcher v0.7.1 and [427 plugins](PLUGINS.md). Snowcord Launcher in the Start menu is there for updates and repairs. [Launcher guide](docs/LAUNCHER.md)

### Updating from v0.1.8 or older

> [!IMPORTANT]
> **Your settings and enabled plugins don't carry over.** 2.0 runs on a new engine, so every plugin starts off again. Write down what you use before you update.

In the launcher, choose **Check for updates**, close Phoenix and select **Update Snowcord**. When it's done, close the old launcher window and start Discord as you always do. The old launcher can't start 2.0, and says that it found a third-party loader. [More about updating](docs/INSTALL.md#updating-from-v018-or-older)

To stay on v0.1.8, don't press **Update Snowcord** or **Repair** in its launcher: both install 2.0. Its code is on [stable-0.1](https://github.com/hollowpeople/snowcord/tree/stable-0.1).

## About Snowcord

Snowcord adds plugins, themes and client settings to Discord Phoenix on Windows. It began as
[Legalcord Phoenix](https://github.com/conciers/legalcord-phoenix) by [conciers](https://github.com/conciers),
runs on the engine of [Equicord-2](https://github.com/Equicord/Equicord-2), and carries Equicord's, Vencord's and
[Illegalcord](https://github.com/ImHisako/Illegalcord)'s plugins. Illegalcord's carry the Snowcord icon in the app.

## Plugins

See [the plugin list](PLUGINS.md) for all of them, where each comes from, and which of Illegalcord's can't run in Phoenix and why.
The plugins were tested with made-up data. Not every one has been tried in a live Discord. Many have less
than the original: the list marks 201 as `partly`, and 3 that `can't work` in Phoenix.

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

If the Snowcord tabs disappear after a Discord update, press **Repair** in the launcher.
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
