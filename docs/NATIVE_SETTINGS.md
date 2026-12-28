# Native Snowcord settings design

The approved charcoal and icy-blue HTML concept is now implemented in the native GPUI settings renderers. It does not load a webview or replace the settings with example data.

## Integrated styling

- Snowcord-only canvas and card colors, icy-blue section headings, muted descriptions and blue borders.
- A compact shared header across all 15 sidebar destinations, with the approved S/Santa-hat PNG bundled in the runtime and served by the existing local asset-loader hook. There is no remote logo fetch or per-frame file read.
- A fluid column capped at 860 logical pixels, roomier plugin cards, enabled-state outlines and native hover outlines when supported.
- Flowing home welcome/credit text, current repository releases link and snowcord.inquiry@gmail.com support link.
- Existing native navigation, buttons, switches, dialogs, filtering, search, settings actions and 20-card pagination remain. Those controls retain Discord's native control styling; this is a native adaptation of the design, not a pixel-identical HTML renderer.
- Light themes keep native surfaces and use a darker blue accent. Chat and Discord's global palette are not changed.
- Mutual Scanner remains a sidebar destination with a retirement notice; scanning and installation are not offered by that page.

## Validation and local installation

Native compile check passed. The desktop runtime suite passed 218 tests, with one interactive window test ignored. Artifact build results are recorded in the local session handoff. No real account actions are used for testing. A successful build alone does not verify GPUI's live layout or the logo decoder on the installed Discord build.

Installing/restarting Discord requires the maintainer's permission. Do not publish this visual change as live-validated until it has been checked in the actual settings page. The standalone HTML remains a reference, not a screenshot of the running client.

## Local in-app check

Installed build 2026.12.27.0005-snowcord-icy-preview into the explicitly verified Sunbird target at %LOCALAPPDATA%/DiscordPhoenix, with the previous runtime/source backed up locally. The installed DLL hash matches the built runtime; the running process loaded %LOCALAPPDATA%/Legalcord/phoenix.dll.

Visually checked the Snowcord home page and Plugins page: header/logo/Santa hat, charcoal/blue styling, flowing credits, plugin cards and native controls rendered. Searching MessageLogger returned one result; clearing the query restored 261 results. No overlapping text was observed in the inspected areas.

Pagination was not verified. During that attempt a plugin switch appeared enabled; UI automation paused on detected manual input, and the maintainer confirmed BetterGifAltText was turned off manually. No further toggle was attempted. Other tabs, light mode and narrow-window layout remain unverified. Nothing was pushed or uploaded.
