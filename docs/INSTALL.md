# How to install and update Snowcord

> **Private distribution:** Access to hollowpeople/snowcord is required. This launcher does not yet authenticate private GitHub release downloads, so automatic client and launcher updates are unavailable for this private channel. Download approved updates while signed in to GitHub and run the installer manually for now. Never put an owner token in the launcher. The update instructions below describe the public-channel workflow.

## First installation — run the installer once

1. Install Sunbird and launch Discord Phoenix with it once. Snowcord requires that setup.
2. Download **Snowcord.Installer.exe** and **Snowcord.Launcher.exe** from the newest
   [Snowcord release](https://github.com/hollowpeople/snowcord/releases/latest).
3. Close Discord, run **Snowcord.Installer.exe**, choose your Discord Phoenix folder,
   and click **Install Snowcord**. This is the one-time setup step.
4. Keep **Snowcord.Launcher.exe** in a permanent folder you own, then open it to start Discord.
5. In Discord, open **User Settings → Snowcord Settings → Plugins** and enable only the
   plugins you want. Plugins start switched off.

## Later updates — use the launcher only

Open your existing **Snowcord Launcher**, click **Check updates**, close Discord and
choose **Install / Update** for the newest stable client release. You do not need to
download or run a fresh installer yourself; the launcher downloads and verifies the
release payload for you. Use **Start Discord** when the update finishes.

Starting with Launcher **0.5.0**, launcher updates also appear inside the launcher.
Click **Update launcher** to download and verify the new executable, replace the old
one and reopen it. The launcher folder must be writable. A backup of the previous
executable is kept beside it, and replacement/reopen failures attempt to restore it.

If you still use Launcher **0.4.0**, download Launcher **0.5.0** once to gain this new
self-update capability. Future launcher versions can then be applied from within it.

Keep the installer release asset available on GitHub: the launcher uses it behind the
scenes. Repair is available in the launcher if a client update is interrupted. Live
Discord installation and in-use launcher replacement remain separate validation limits.
