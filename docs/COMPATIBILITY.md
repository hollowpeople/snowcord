# Windows Phoenix compatibility

The 2026.12.26 Snow Phoenix preview is not compatible with every Discord Phoenix build. Local compilation and mock plugin tests do not establish native binary compatibility.

An offline scan of the installed Windows x64 Discord.exe, file version **2.0.101989**, reproduced the reported failures:

| Locator | Result |
| --- | --- |
| access gate | Miss: access gate page matched 0 times |
| settings label | Found |
| settings visibility | Found, page 25 |
| settings section | Miss: settings page loading ids load matched 0 times |

The executable no longer contains the `desktop_access_gate_blocked` or `privacy-loading` anchors used by those locators. This establishes that these locators cannot work on that binary; it does not establish that access gating was removed or that other hooks are compatible. No fallback offsets were guessed.

The loader previously exposed the gated Phoenix Dev settings page before resolving its replacement renderer. When that lookup failed, a visible but empty page could remain. The source now resolves the settings section and GPUI prerequisites before changing page visibility. The error dialog identifies Snow Phoenix and the installed Discord version and no longer suggests that reinstalling the same preview fixes missing hooks.

These are failure-handling changes, not support for 2.0.101989. They require a new runtime build and have not been tested inside a live Discord process. The published v2026.12.26-snow-preview assets are unchanged and do not contain this correction. Do not expect reinstalling that release to fix the blank page.

The source checkout's `client/web/discord.json` pins 2.0.101652 with 2.0.101321 as previous. Those are upstream pin declarations, not live-validation results for this fork. No Discord files, user data or account settings were changed during diagnosis, and Discord was not installed or restarted.

To reproduce with the locally built sigscan tool, supply an installed executable path:

```powershell
sigscan.exe '<Discord.exe path>' check --only 'access gate' --only 'settings visibility' --only 'settings section' --only 'settings label'
```
