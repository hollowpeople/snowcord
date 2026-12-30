# Snowcord

## Snowcord v0.1.5

- Added PlatformIndicators for status-colored device icons beside names when Discord reports a device. Enable it in Plugins.

- Enabled native Phoenix Dev content after its separate sidebar and content visibility checks diverged on Windows 2.0.101989. The page retains Discord's own renderer and controls.


## Snowcord 2026.12.28.0002

- ShowBadgesInChat draws 16 px Discord icons only beside author names. Repeated messages do not receive a separate badge row. Profile-only badges appear after Discord loads the profile.

## Snowcord 2026.12.28.0001 CursorBuddy artwork

- Replaced CursorBuddy's procedural Cat with the classic Oneko sprite sheet used by Vencord, from adryd325/oneko.js. Preserved the upstream MIT notice and source attribution.
- Added native eight-direction walking, resting, grooming and sleeping frames. Sprite data is decoded at build time and bundled; no upstream JavaScript runs and no runtime download is needed.
- Retained Dog/Ghost drawings, existing animal settings, pointer following and click-through overlay behavior. The native icy-blue settings changes are included.

## Snowcord 2026.12.27.0005 native settings styling

- Brought the icy-blue settings design into the native GPUI pages: charcoal surfaces, blue headings and borders, a compact shared brand header, and the approved S logo with Santa hat.
- Kept the 15 sidebar destinations, native controls, plugin settings, search/filter actions and 20-card pagination. Plugin cards use muted descriptions, clearer enabled borders and hover outlines.
- Scoped settings colors so chat decorations and Discord's global theme stay unchanged. Light themes keep native surfaces with a darker blue accent.
- Replaced the old home banner with flowing welcome/credits content and current release/support links. The retired MutualScanner tab displays a notice instead of offering installation.
- Local build and test validation is recorded in docs/NATIVE_SETTINGS.md in the main project. Live native layout remains unverified until installed and checked in settings.

## Snowcord 2026.12.27.0004 diagnostics note

- Added a note below the diagnostics memory counters explaining whole-process working-set memory, shared pages, Task Manager differences and peak usage. The measurements and labels are unchanged.

## Snowcord 2026.12.27.0003 integrated compatibility preview

- Integrated conciers' newer Sunbird 0.8.8 client, its additional native hooks and settings-card layout fix. Retained the custom emoji filters, item ownership and regression tests.
- Kept Snowcord product text, installer branding and Windows resource metadata throughout the combined client.

## Snowcord 2026.12.27 hook compatibility preview

- Backported the remaining 29 Windows 2.0.101989 locator fixes from Sunbird commit 0f6b728579fdc223132291bbc1f2907a1af2f456. The full offline scanner now resolves every registered locator on this executable.
- Updated runtime calling conventions for autocomplete (14 words), folded rows (six words), SVG painting (nine places), keyed layout nodes, grouped message commands, media rendering and the channel toolbar. READY rewriting covers both frame accessors; pending-delete replay handles its inlined helper pairs.
- Retained custom autocomplete alias priority, emoji filters and item destructors, and kept prior supported calling conventions.
- Renamed welcome screens, settings, notifications, dialogs, plugin descriptions and installer UI to Snowcord. Stored paths, setting keys, capability IDs and upstream attribution remain compatible.
- Offline and synthetic validation only; live Discord UI and earlier executable builds remain untested in this batch.

## Snow Phoenix, patches for Discord 2.0.101989

- Merged the client of Legalcord Phoenix 2026.12.26, which is Sunbird 0.8.8 and made for Discord 2.0.101989. It replaces the partial backport below. The channel labels, emoji autocomplete filter and branding of Snow Phoenix stay.
- The card at the top of the Snow Phoenix tab keeps its text inside, and the "SP" letters are gone.

## Snow Phoenix 2026.12.27 compatibility preview

- Backported the 2.0.101989 access-gate anchor and settings renderer/page-writer fixes from Sunbird commit 0f6b728579fdc223132291bbc1f2907a1af2f456.
- Restored offline resolution of settings sliders and color swatches; the color control uses its decoded SharedString calling convention. Native-only Windows restart no longer requires a removed GPUI script.
- Kept the custom Snow Phoenix sidebar and previous-build paths. Live UI validation remains pending; 29 unrelated optional locators still fail on this build. See docs/COMPATIBILITY.md in the root source tree.

## Snow Phoenix compatibility handling

- Resolve the settings section and GPUI prerequisites before exposing the Phoenix Dev page. Missing render anchors no longer trigger that visibility change. This does not add compatibility with Discord 2.0.101989.
- Local-preview patch errors identify Snow Phoenix and the installed Discord version, and explain that reinstalling the same preview cannot fix missing hooks.
- Refreshed usage for the five outgoing-text plugin fixes. The existing public preview binaries are unchanged.

This is a changed copy of Sunbird 0.8.8 (https://github.com/sunbird-tools/sunbird), changed in December 2026.
Sunbird's license, the EUPL-1.2, is in LICENSE and covers these changes too.

- The settings tabs and texts say Legalcord, and there are more tabs: `crates/runtime-desktop/src/gpui/legal*`.
- Plugin cards show the mod a plugin comes from.
- The runtime does more for plugins that ask by name: `crates/runtime-desktop/src/native*`. That takes in activities,
  which go over Discord's own local connection, mpv, XSOverlay and a browser's private window.
- "Enable All" works in the background, and leaves the plugins that act by themselves off.
- It counts what each plugin costs: `crates/runtime/src/meter.rs`.

Build: `cargo build --release -p phoenix-loader`

## 2026.12.26.0001

- Opening Discord a second time while the first start is still scanning waits for that one. It used to start a plain Discord, and the one with Legalcord then closed.
- Taken over to Sunbird 0.8.8, made for Discord 2.0.101989.
- A launcher of its own, `legalcord.exe`: `crates/inject`. It finds Discord Phoenix, starts it with Legalcord, and points its shortcuts, pins, links and start with Windows at itself. Sunbird isn't needed.
- The runtime does more for plugins that ask by name: `native/lock.rs` covers Discord until a password is typed, `native/wave.rs` plays WAV files and the microphone to a device, and there are confetti, a sound every few clicks, videos in a small window and the rare ringtone.

## 2026.12.23.0002

- The Plugins tab draws 20 cards at a time, with buttons to the next page. It drew every card again at each step of a scroll. The Themes tab reads its files every few seconds instead of at each step.
- Plugin cards have the name, icons and switch on one line and the description under them, as Illegalcord's do.
- A plugin's window says how to use it and where its buttons are: `gpui/legal/usage.rs`. Its star, website and source buttons, which were blank, show their icons. Reset asks first.
- The runtime does more for plugins that ask by name: the window's icon, the graphics card Windows starts Discord on, and deleting old log files.

## 2026.12.23.0001

- The Legalcord, Plugins, Themes and Updater tabs follow Illegalcord's order, wording and layout. Its icons, plugin tags, authors and folders are copied from its source (GPL-3.0-or-later) into `gpui/legal/icons.rs` and `gpui/legal/facts.rs`.
- Plugins can be starred, filtered by tag and reset to their defaults.
- New switches: square window corners, no background slowdown (both through Windows), Legalcord's own notifications, and adding themes from links.

## Local autocomplete work

- Added a resource-owned autocomplete filter for recognized custom-emoji markup inserts. Filters intersect and apply to alias rows too; unknown insert formats are preserved. Current-channel guards prevent stale current-server allowlists being applied to another composer.
- Alias results rank exact matches before prefixes and other native rows, deduplicate custom emoji IDs, and reuse native items where possible. Removed native rows run the located item destructor. No query-time disk, network or WebAssembly callback is added.
- NoServerEmojis has its original three modes. FavoriteEmojiFirst still lacks native favorite-store sorting and upstream emoji-target menus. Both require isolated-client validation; synthetic tests do not establish native locator compatibility.

## Snow Phoenix local branding

- Visible client headings and notifications use Snow Phoenix. The home card identifies the fork and its upstream credits instead of presenting the upstream donation/community banner as its own.
- Persisted settings, capability names and installation paths remain compatible. Publishing is on hold.

- NameChanger replaces the text before layout in supported Windows chat headers and profile name fields. The plugin keeps the display name and username separate.
