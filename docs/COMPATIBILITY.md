# Windows Phoenix compatibility

## Snowcord 2026.12.27 hook compatibility preview

The full offline scanner now resolves **184 of 184 registered locators, with zero misses**, against the installed Windows x64 Discord.exe **2.0.101989**. The previous preview resolved startup/settings but had 29 optional misses; all 29 are now resolved, including autocomplete.

Backported the compatibility code from [Sunbird commit 0f6b728579fdc223132291bbc1f2907a1af2f456](https://github.com/sunbird-tools/sunbird/commit/0f6b728579fdc223132291bbc1f2907a1af2f456). Sunbird's EUPL-1.2 license and original attribution are retained. The custom settings sidebar and plugin APIs remain in place. Product-facing branding now says Snowcord; stored paths, setting keys and capability IDs remain compatible.

### Restored hook groups

- GIF front page/search, Go Live controls, voice names, reactor/poll voter names, user/server context menus, grouped delete and pane commands.
- Profile roles, DM/friend rows, scroll bounds, character counter, mouse input, selectable text and message timestamps.
- Image/SVG painting, keyed layout nodes, pending-delete replay, favorite media/posters, picture arguments and folded messages.
- Autocomplete, folder toggles, channel toolbar and READY parsing/frame accessors.

Runtime bridges preserve the changed calling conventions, including fourteen autocomplete words, six folded-row words, nine SVG places, the extra media flag, grouped message-command context and the shorter toolbar builder. The old supported paths remain. READY rewriting substitutes both accessors consistently, fingerprints the complete frame and does not treat reused buffers with changed middle bytes as the same event. Pending-delete startup replay hooks only the verified helper pairs and forwards unchanged on partial installation.

Custom autocomplete alias ordering, channel-owned emoji filters and native item destructors are retained. NoServerEmojis and FavoriteEmojiFirst now have resolvable native hooks on this executable. This does not claim complete plugin parity: native favorite-store sorting and other plugin-specific limitations remain documented in PLUGINS.md.

### Validation limits

All **64 signature-library regression tests**, **7 isolated native autocomplete/replay tests** and **70 command-core tests** pass. The native READY frame-reuse and nine-place SVG forwarding tests also pass. Plugin and installer checks are recorded in the release notes after the builds complete.

These are offline binary and synthetic-test results, not a live Discord UI test. The installer was not run against Discord and Discord was not restarted. No real-account requests, credentials or private chat data were used. Earlier pinned executables and other platforms were not re-scanned during this batch. The upstream pin in client/web/discord.json remains unchanged because it also describes upstream validation outside this Windows-only backport.

## Previous previews

The v2026.12.26-snow-preview assets predate the startup/settings fixes and cannot locate the access gate or settings section in 2.0.101989. The v2026.12.27-snow-preview assets fix those startup/settings failures but still have the 29 optional locator misses. Use the newer Snowcord hook compatibility preview for this build.

## Reproduce the checks

Build sigscan from this checkout, then run against the executable without launching it:

```powershell
sigscan.exe '<Discord.exe path>' check
sigscan.exe '<Discord.exe path>' check --only 'autocomplete' --only 'ready source' --only 'element paints'
```

The full scanner and the focused command pass on Windows x64 2.0.101989. A locator pass establishes the static binary matches; live rendering and interaction still need isolated-client validation.
