# Windows Phoenix compatibility

## Discord 2.0.101989

The client is based on Sunbird 0.8.8, which is made for this build, and comes from [Legalcord Phoenix 2026.12.26](https://github.com/conciers/legalcord-phoenix/releases/tag/v2026.12.26). Sunbird's EUPL-1.2 license is retained. Snow Phoenix's channel labels, emoji autocomplete filter, settings entries and branding remain in place.

An offline check of the installed Windows x64 Discord.exe **2.0.101989** finds all 188 patch points, with no misses. That includes the 29 the 2026.12.27 preview listed as gaps, native autocomplete among them.

The check shows that each patch finds its place, not that everything works in a running Discord. When Discord updates, run it again before saying that a build is supported.

## Earlier previews

The v2026.12.26-snow-preview and v2026.12.27-snow-preview assets predate this. On 2.0.101989 they show "patches off on this Discord build", and reinstalling them doesn't change that.

## Reproduce the checks

Build sigscan from this checkout, then run against the installed executable without launching it:

```powershell
sigscan.exe '<Discord.exe path>' check
sigscan.exe '<Discord.exe path>' check --only 'access gate' --only 'settings section' --only 'settings page changed' --only 'settings page select'
```

Both commands pass on 2.0.101989.
