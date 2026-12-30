# How to install and update Snowcord


## First installation - run the installer once

1. Close Discord Phoenix. Snowcord needs no other program.
2. Download **Snowcord.Installer.exe** and **Snowcord.Launcher.exe** from the newest
   [Snowcord release](https://github.com/hollowpeople/snowcord/releases/latest).
3. Run **Snowcord.Installer.exe**, check your Discord Phoenix folder and click **Install Snowcord**.
4. Start Discord as you always do. Keep **Snowcord.Launcher.exe** in a folder you own, for updates.
5. In Discord, open **User Settings → Snowcord Settings → Plugins** and enable only the
   plugins you want. Plugins start switched off.

## What it changes

- It puts `version.dll`, which is Snowcord, into the folder of Discord's program.
- It changes two bytes in Discord's program, so that Windows loads that file. What was there is kept in
  `equicord-loadcfg.bak` beside it, and Uninstall puts it back.
- Settings and the log go to `%LOCALAPPDATA%\Snowcord`. They stay when you uninstall.
- A Snowcord from before this version, which needed Sunbird, is taken out. Shortcuts that started it now start
  Discord itself. Sunbird and its own plugins stay. Settings aren't carried over.

If Discord updated itself and the Snowcord tabs are gone, press **Repair**. If another mod is in the same Discord,
the installer says so and changes nothing. A Discord that Sunbird started runs with Sunbird's plugins only.

## Later updates - use the launcher only

Open your existing **Snowcord Launcher** and choose **Check for updates**. When an update is available, choose **Update Snowcord**. Close Discord before updating. You do not need to download or run another installer yourself; the launcher downloads and verifies the release payload for you. Use **Launch Snowcord** when the update finishes.

Launcher versions before 0.6.0 label the same actions **Check updates**, **Install / Update** and **Start Discord**. Use **Preferences** for installation selection, repair and advanced update controls in the new design.

Starting with Launcher **0.5.0**, launcher updates also appear inside the launcher.
Click **Update launcher** to download and verify the new executable, replace the old
one and reopen it. The launcher folder must be writable. A backup of the previous
executable is kept beside it, and replacement/reopen failures attempt to restore it.

If you still use Launcher **0.4.0**, download Launcher **0.5.0** once to gain this new
self-update capability. Future launcher versions can then be applied from within it.

Keep the installer release asset available on GitHub: the launcher uses it behind the
scenes. Repair is available in the launcher if a client update is interrupted. Live
Discord installation and in-use launcher replacement remain separate validation limits.

## Help and support

Email: snowcord.inquiry@gmail.com

## Launcher and installer appearance

Use Preferences for snowfall, ambient glow, interface animations and automatic update checks. Manual Check updates remains available when automatic checks are off. These appearance choices are saved locally and shared by the installer and launcher.
