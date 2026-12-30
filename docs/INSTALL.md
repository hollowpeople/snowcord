# How to install and update Snowcord

## Stable v0.1.8

For [v1.0.4 prerelease](#v104-prerelease), use the separate downloads below. These steps cover stable Windows x64. If you already have the stable launcher, skip to **Later updates**.

### First installation - run the installer once

1. Close Discord Phoenix. If you don't have Discord Phoenix yet, install it separately first.
2. Run [Snowcord.Installer.exe](https://github.com/hollowpeople/snowcord/releases/download/v0.1.8/Snowcord.Installer.exe), confirm the Phoenix folder and choose **Install Snowcord**.
3. Open **Snowcord Launcher** from the Start menu and choose **Launch Snowcord**.
4. In Discord, open **User Settings → Snowcord Settings → Plugins** and enable the plugins you want.

Setup installs the launcher and plugins automatically. It reuses an existing Sunbird launcher or downloads
[Sunbird v0.8.8 for Windows x64](https://github.com/sunbird-tools/sunbird/releases/tag/v0.8.8)
and checks its size and SHA-256 before saving a private copy. First-time setup requires internet access
if Sunbird is missing. If setup detects a conflicting loader, select a clean Phoenix folder or use the
other modification's uninstaller first. Snowcord won't remove it for you.

The bundled launcher lives at %LOCALAPPDATA%\Snowcord\Snowcord.Launcher.exe and keeps its
own updates when you reinstall. Setup stores its private Sunbird copy under
%LOCALAPPDATA%\Legalcord\dependencies alongside the existing runtime folder.

### Later updates - use the stable launcher only

Open your existing **Snowcord Launcher** and choose **Check for updates**. When an update is available, choose **Update Snowcord**. Close Discord before updating. You do not need to download or run another installer yourself; the launcher downloads and verifies the release payload for you. Use **Launch Snowcord** when the update finishes.

Launcher versions before 0.6.0 label the same actions **Check updates**, **Install / Update** and **Start Discord**. Use **Preferences** for installation selection, repair and advanced update controls in the new design.

Starting with Launcher **0.5.0**, launcher updates also appear inside the launcher.
Click **Update launcher** to download and verify the new executable, replace the old
one and reopen it. The launcher folder must be writable. A backup of the previous
executable is kept beside it, and replacement/reopen failures attempt to restore it.

If you still use Launcher **0.4.0**, download the latest launcher once to enable self-updates. Use **Preferences → Repair** if a client update is interrupted.

### Repair or remove Snowcord

Close Discord Phoenix, open **Preferences**, confirm the selected folder and choose **Repair** or **Uninstall**.

### Help and support

Email: snowcord.inquiry@gmail.com

### Launcher and installer appearance

Use Preferences for snowfall, ambient glow, interface animations and automatic update checks. Manual **Check for updates** remains available when automatic checks are off. These appearance choices are saved locally and shared by the installer and launcher.

## v1.0.4 prerelease

Back up your settings first. The stable launcher skips prereleases, so get the installer from the prerelease page.

1. Close Discord Phoenix. Snowcord needs no other program.
2. Download **Snowcord.Installer.exe** from the
   [v1.0.4 prerelease](https://github.com/hollowpeople/snowcord/releases/tag/v1.0.4).
3. Run **Snowcord.Installer.exe**, check your Discord Phoenix folder and click **Install Snowcord**.
4. Start Discord as you always do. **Snowcord Launcher** in the Start menu is there for updates and repairs.
5. In Discord, open **User Settings → Snowcord Settings → Plugins** and enable only the
   plugins you want. Plugins start switched off.

### What it changes

- It puts `version.dll`, which is Snowcord, into the folder of Discord's program.
- It changes two bytes in Discord's program, so that Windows loads that file. What was there is kept in
  `equicord-loadcfg.bak` beside it, and Uninstall puts it back.
- Settings and the log go to `%LOCALAPPDATA%\Snowcord`. They stay when you uninstall.
- A Snowcord from before this version, which needed Sunbird, is taken out. Shortcuts that started it now start
  Discord itself. That Snowcord's launcher is replaced, and the private copy of Sunbird it downloaded is deleted.
  Your own Sunbird and its plugins stay. Settings aren't carried over.
- Snowcord Launcher goes to `%LOCALAPPDATA%\Snowcord\Snowcord.Launcher.exe`. Installing again keeps one that updated itself.

If Discord closes within a minute twice in a row, the next start turns off the plugins you added since the last start that
kept running. Your settings are backed up first, and `crash.log` in `%LOCALAPPDATA%\Snowcord` says where it happened.

If Discord updated itself and the Snowcord tabs are gone, press **Repair**. If another mod is in the same Discord,
the installer says so and changes nothing. A Discord that Sunbird started runs with Sunbird's plugins only.
