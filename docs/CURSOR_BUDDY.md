# CursorBuddy cat artwork

The Cat choice uses the classic 32-pixel Oneko sprite sheet, obtained unchanged from adryd325/oneko.js at commit 14bab15a755d0e35cd4ae19c931d96d306f99f42. Vencord's official Oneko plugin points to that same asset. The upstream MIT license and copyright notice are retained beside the GIF and included in distribution archives.

Source: https://github.com/adryd325/oneko.js/tree/14bab15a755d0e35cd4ae19c931d96d306f99f42
Vencord integration: https://github.com/Vendicated/Vencord/blob/main/src/plugins/oneko/index.ts

Snowcord bundles the GIF and decodes it during the Rust build. Nothing is downloaded or evaluated while CursorBuddy runs. The native Windows overlay renders 32-by-32 frames with binary transparency. Movement selects eight directions and two walking frames; resting, grooming and sleeping use the same sheet. This is a native adaptation, not the complete JavaScript Oneko implementation: wall scratching, browser persistence and other browser behaviors are not implemented.

The existing native pointer-following speed, window bounds and click-through behavior remain. Dog and Ghost retain their original simple drawings. CursorBuddy remains off by default, with the same animal setting values.

Build-time decoding uses the gif crate. Runtime rendering does not decode or allocate an image per animation frame; it copies one 4 KiB tile to a stack buffer and sends it to GDI. Artwork is used from the pinned upstream repository under its accompanying license; no claim of original authorship is made.
