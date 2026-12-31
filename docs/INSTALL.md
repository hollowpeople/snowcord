# How to install and update Snowcord

These steps are for Snowcord 2.1 on Windows x64.

## Install

1. Close Discord Phoenix. If you don't have it yet, install it separately first. Snowcord needs no other program.
2. Run [Snowcord.Installer.exe](https://github.com/hollowpeople/snowcord/releases/latest/download/Snowcord.Installer.exe), check your Discord Phoenix folder and choose **Install Snowcord**.
3. Start Discord as you always do. The first start after installing takes longer. Don't open Discord again meanwhile.
4. In Discord, open **User Settings → Snowcord Settings → Plugins** and enable only the plugins you want. They all start off.

## Updating from v0.1.8 or older

**Your settings and enabled plugins don't carry over.** Snowcord 2.0 runs on a new engine and keeps its settings in another place, so every plugin starts off again. Write down what you use before you update.

1. Open **Snowcord Launcher**, choose **Preferences → Update launcher** and wait for it to reopen.
2. Close Discord and press **Install Snowcord**. The launcher downloads and checks the installer for you.
3. Start Discord as you always do.

You can also run the new installer yourself, or press **Update Snowcord** in the old launcher. Both put the new launcher in. Close the old launcher's window afterwards: it can't start 2.0, and says that it found a third-party loader. If you keep a copy of the old launcher somewhere else, delete it.

Updating is optional. To stay on v0.1.8, don't choose **Update launcher**, **Update Snowcord** or **Repair** in its launcher. The new launcher can't start v0.1.8, and the other two install 2.0.

## Later updates

Open **Snowcord Launcher** and choose **Check for updates**, or use **User Settings → Snowcord Settings → Updater** in Discord. Your settings stay. If you have a 1.0 preview, update the same way.

**2.0.0 and 2.1.0 can't update from inside Discord.** Their updater stops at 10 MB, and Snowcord is larger. Use Snowcord Launcher or the new installer once. Later versions update themselves again.

## Bring your plugins from another client

In Discord's settings open **Plugins** and press **Import Plugins**. Snowcord looks for Equicord, Illegalcord, Vencord, Vesktop,
Equibop, Nightcord, Testcord, BetterDiscord and other clients built on Vencord, and turns on the plugins you had on there, with their settings.
For a client it doesn't find, export a settings backup there and press **Choose File**.

- It turns nothing off, and a plugin that is on already keeps its settings. The other client's files aren't changed.
- BetterDiscord's plugins are different code. Only those that have a counterpart here are turned on, without their settings.
- DiscordLock and PlatformSpoofer stay off, and the result names every plugin that Snowcord doesn't have.

## Repair or remove Snowcord

Close Discord, open **Preferences** in the launcher or installer, check the folder and choose **Repair** or **Uninstall**.

## What it changes

- It puts `version.dll`, which is Snowcord, into the folder of Discord's program.
- It changes two bytes in Discord's program, so that Windows loads that file. What was there is kept in
  `equicord-loadcfg.bak` beside it, and Uninstall puts it back.
- Settings and the log go to `%LOCALAPPDATA%\Snowcord`. They stay when you uninstall.
- A Snowcord from before 1.0, which needed Sunbird, is taken out. Shortcuts that started it now start
  Discord itself. That Snowcord's launcher is replaced, and the private copy of Sunbird it downloaded is deleted.
  Your own Sunbird and its plugins stay. Settings aren't carried over.
- Snowcord Launcher goes to `%LOCALAPPDATA%\Snowcord\Snowcord.Launcher.exe`. Installing again keeps one that updated itself.

If Discord closes within a minute twice in a row, the next start turns off the plugins you added since the last start that
kept running. Your settings are backed up first, and `crash.log` in `%LOCALAPPDATA%\Snowcord` says where it happened.

If Discord updated itself and the Snowcord tabs are gone, press **Repair**. If another mod is in the same Discord,
the installer says so and changes nothing. A Discord that Sunbird started runs with Sunbird's plugins only.

## Help and support

Email: snowcord.inquiry@gmail.com
