# Snowcord settings design concept

Open settings-preview.html locally in a browser. Keep settings-preview.js and snowcord-mark-santa.png beside it.

This preview preserves all 15 native sidebar tabs and includes 261 bundled plugin cards with source-declared setting controls. It uses example values, not account data. Some native controls are represented as layout-only dialogs; it is not the native Discord implementation. No requests, profile changes, scans, file operations or client updates run from this preview.

The icy-blue logo has a small Santa hat. The original logo remains unchanged. The installer and launcher use a separately background-matched festive asset.

The native GPUI implementation now adapts this design in client/crates/runtime-desktop/src/gpui/. See ../NATIVE_SETTINGS.md for the integrated scope and validation limits. This HTML remains the offline design reference.
