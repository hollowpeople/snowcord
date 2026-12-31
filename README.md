<h1 align="left"><img src=".github/assets/snowcord-mark.png?v=4" alt="" width="28" height="28" align="absmiddle"> Snowcord 2.0</h1>

Plugins, themes and client settings for **Discord Phoenix**, Discord's native Windows client.

**[Download the installer](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe)** · [Release notes](https://github.com/hollowpeople/snowcord/releases/latest) · [Plugin list](PLUGINS.md) · [Installation guide](docs/INSTALL.md) · [Donate](https://nowpayments.io/donation/snowcord)

- **[428 plugins](PLUGINS.md)** from Equicord, Vencord and Illegalcord. They're all off until you turn them on.
- **Themes and QuickCSS**, from a link or a file.
- **One installer and nothing else to set up.** Snowcord 2.0 doesn't use Sunbird.
- **Bring your plugins with you.** [Import Plugins](docs/INSTALL.md#bring-your-plugins-from-another-client) turns on what you had in Equicord, Illegalcord, Vencord, Nightcord, BetterDiscord and others.
- **Updates itself.** Snowcord looks for a new version after Discord starts, and uses it from the next start. 2.0.0 and 2.1.0 can't: [update those once with the launcher or the installer](docs/INSTALL.md#later-updates).
- **Crash protection.** If Discord closes within a minute twice in a row, the plugins you added last are turned off.

> [!NOTE]
> Snowcord 2.0 still needs optimization. It can start slowly or feel heavier than it should. Updates that improve this will come soon.

## Install

You need Windows x64 and Discord Phoenix, which Snowcord doesn't include.

1. Close Discord Phoenix.
2. Run **[Snowcord.Installer.exe](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe)**, check the Discord folder and press **Install Snowcord**.
3. Start Discord as you always do. The first start takes longer, so don't open it again meanwhile.
4. Open **User Settings → Snowcord Settings → Plugins** and turn on what you want.

The installer also puts **Snowcord Launcher** in the Start menu, for updates, repairs and uninstalling. [Launcher guide](docs/LAUNCHER.md)

> [!WARNING]
> **Antivirus false positive:** on VirusTotal, one scanner, Trapmine, flagged the older v0.1.8 installer (1 of 68) and launcher (1 of 67) as `Malicious.moderate.ml.score`. The other scanners didn't. The files of 2.0.0 and later haven't been checked there yet, so they may be flagged too. Trapmine is well known for false positives, and [other open-source projects get them too](https://codeberg.org/librewolf/issues/issues/1285). That name is a machine-learning score, not a known virus. The likely cause is that Snowcord loads its own DLL into Discord and its files aren't code-signed.
>
> Download Snowcord only from this repository. If anything else flags it, compare your file's SHA-256 with `SHA256SUMS.txt` on the [release page](https://github.com/hollowpeople/snowcord/releases/latest).

## Update from v0.1.8 or older

> [!IMPORTANT]
> **Your settings and enabled plugins don't carry over.** 2.0 runs on a new engine, so every plugin starts off again. Write down what you use first.

1. Open your launcher, choose **Preferences → Update launcher** and wait for it to reopen.
2. Close Discord and press **Install Snowcord**.
3. Start Discord as you always do.

You can also run the [2.0 installer](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe) yourself, or press **Update Snowcord** in the old launcher. Close the old launcher's window afterwards: it can't start 2.0, and says that it found a third-party loader.

The installer removes the old Snowcord and the copy of Sunbird it downloaded. A Sunbird you installed yourself stays. [More about updating](docs/INSTALL.md#updating-from-v018-or-older)

If you have a 1.0 preview, your settings stay.

## Plugins

[PLUGINS.md](PLUGINS.md) lists every plugin, where it comes from and how well it works. Phoenix isn't a web page, so some plugins can't do everything they do in the originals:

| State in the list | Plugins | Meaning |
| --- | --- | --- |
| Nothing | 223 | No known gaps |
| `partly` | 201 | Works, with something missing. [What most of them lack](engine/docs/parity.md) |
| `can't work` | 3 | Needs a web page. Listed so that you can find it |

Most were tested with made-up data, not one by one in a live Discord.

> [!CAUTION]
> **PlatformSpoofer** can log you out, and lying about your device can get an account banned. **DiscordLock** locks Discord as soon as you turn it on. Its password is `1337` until you change it.

## Settings

Everything is in Discord, under **User Settings → Snowcord Settings**.

| Tab | What it has |
| --- | --- |
| Snowcord | Quick actions, the notification log, and switches for the client |
| Plugins | All plugins, each with the icon of the mod it comes from. You can show only Vencord's, Snowcord's or Equicord's, and import the ones you had in another client |
| Themes | Your themes, QuickCSS, and importing from a link or a file |
| Updater | Updates of Snowcord itself |
| Changelog | What changed in Snowcord |
| Cloud | Keeps your settings in step through Equicord's cloud, Vencord's, or your own |
| Backup & Restore | Exports to one file, and imports it or one from Equicord or Vencord |

Some plugins add tabs of their own, such as StartupTimings, IconViewer and ThemeLibrary.

## Help

| Problem | What to do |
| --- | --- |
| The Snowcord tabs are gone | Discord updated itself. Close it, open Snowcord Launcher and choose **Preferences → Repair** |
| Discord takes long to open | The first start after an install or update is slow. Wait, and don't open it twice |
| Discord keeps crashing | Choose **Preferences → Uninstall** in the launcher. Your settings stay |
| Only Sunbird's plugins show | Start Discord without Sunbird |

Still stuck? Open an [issue](https://github.com/hollowpeople/snowcord/issues) or email [snowcord.inquiry@gmail.com](mailto:snowcord.inquiry@gmail.com).

From a command line, the installer takes `install`, `repair`, `uninstall`, `start` and `status`, and `--discord <folder>` for another Discord Phoenix.

## Good to know

> [!WARNING]
> Snowcord is an unofficial, independent modification for Discord Phoenix on Windows. It is not a leaked Discord Phoenix client build and does not distribute Discord’s client executable or proprietary source code. Obtain Discord Phoenix separately. Snowcord is not affiliated with, endorsed by, or supported by Discord or the upstream projects. Client modifications may violate Discord’s terms; use is at your own risk. This software has compatibility limits and no security or stability guarantee.

This is an independent project, unaffiliated with [Paperclover's Snowcord](https://paperclover.net/snowcord/announcement).

## Build it yourself

See [docs/BUILDING.md](docs/BUILDING.md). The old version that ran on Sunbird is on [stable-0.1](https://github.com/hollowpeople/snowcord/tree/stable-0.1).

## Credits and license

Snowcord began as [Legalcord Phoenix](https://github.com/conciers/legalcord-phoenix) by [conciers](https://github.com/conciers). It runs on the engine of [Equicord-2](https://github.com/Equicord/Equicord-2), with changes, and carries the plugins of Equicord, [Vencord](https://github.com/Vendicated/Vencord) and [Illegalcord](https://github.com/ImHisako/Illegalcord). See [contributors](CONTRIBUTORS.md) and [branding and credits](docs/BRANDING.md).

It is GPL-3.0-or-later, like Equicord, Vencord and Illegalcord. The installer puts a copy of the engine's source into `%LOCALAPPDATA%\Snowcord`, and derives from the GPL-3.0 Illegalcord installer. Its window uses the Inter font, under the SIL Open Font License in `injector/assets/Inter-LICENSE.txt`. The SC mark adapts the [Vencord logo](https://vencord.dev/assets/logo.png) with a new first letter and colors.
