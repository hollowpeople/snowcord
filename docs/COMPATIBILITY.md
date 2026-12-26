# Windows Phoenix compatibility

## 2026.12.27 compatibility preview

Backported the access-gate, settings renderer, split page setter, settings writer, slider, color-swatches ABI and restart detection fixes from [Sunbird commit 0f6b728579fdc223132291bbc1f2907a1af2f456](https://github.com/sunbird-tools/sunbird/commit/0f6b728579fdc223132291bbc1f2907a1af2f456). Sunbird's EUPL-1.2 license is retained. Snow Phoenix's custom settings entries, plugin hooks and branding remain in place.

Offline checks against Windows x64 Discord.exe **2.0.101989** now resolve the access gate; settings label, visibility, section renderer, sidebar rows/group, title, page-change handler, page selector and layer; sliders; color swatches; user-settings setter; and native restart path. The GPUI builders, layouts and native text fields also resolve. The original access-gate and settings-section misses were reproduced before the change. All 45 signature-library regression tests passed.

The settings-renderer fallback requires Accessibility and Developer Options anchors in the same function and runs only on Windows x64 when the old Privacy anchor is absent. Existing build paths remain. The color-swatches bridge uses the decoded SharedString ABI on the new build and keeps the static-string ABI for earlier builds. The locator source hash invalidates older cached layouts automatically; no manual deletion of user files is needed.

These are offline binary and synthetic-test results, not a live Discord UI test. The installer was not run and Discord was not restarted during validation. No real-account requests or private chat data were used. Earlier pinned Discord executables were not re-scanned during this backport.

## Remaining native hook gaps

The full scanner still exits with 29 misses on this executable. This release targets startup and settings compatibility, not complete plugin compatibility. Failed optional locators remain unavailable; some settings and plugins can be missing or limited. In particular, the prior autocomplete plugins do not have working native autocomplete hooks on this build yet.

gif front page, gif search, go live controls, voice user name, reactor name, poll voter name, target context menus, delete command, pane commands, profile roles, dm row, friend row, scroll handle, character count, mouse input, selectable text, message times, element paints, element nodes, pending delete, favorite media, favorite poster, autocomplete, picture arguments, message folds, folder toggle, channel toolbar, ready text, ready source.

Do not change `client/web/discord.json` to claim this build is fully vetted: that upstream pin denotes a complete locator pass, which this build does not have.

## Previous preview

The v2026.12.26-snow-preview assets predate these fixes and cannot locate the access gate or settings section in 2.0.101989. Reinstalling that older preview cannot repair its hooks. Use the rebuilt 2026.12.27 compatibility preview, while keeping the validation limits above in mind.

## Reproduce the checks

Build sigscan from this checkout, then run against the installed executable without launching it:

```powershell
sigscan.exe '<Discord.exe path>' check
sigscan.exe '<Discord.exe path>' check --only 'access gate' --only 'settings section' --only 'settings page changed' --only 'settings page select'
```

The full command currently reports the optional misses listed above; the focused command passes.
