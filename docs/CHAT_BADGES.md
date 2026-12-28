# ShowBadgesInChat

The plugin adds 16 px images to the author name in a chat header. A grouped message with no name has no badge row. The profile and Nitro switches and numeric order settings apply separately. A Nitro tenure badge replaces the generic Nitro icon.

Public flags and subscription details come from the local user store and incoming authors. Discord can supply additional icons when it loads a profile. No profile requests are sent by the plugin. Missing data can leave a name without badges. The Discord client must support both header and component rendering.

The [asset manifest](../client/crates/runtime-desktop/src/gpui/assets/discord-badges/manifest.json) records the source URLs and fingerprints for the artwork, which belongs to Discord. The renderer bundles 52 PNGs and uses Discord's badge CDN for additional profile icon hashes. The 72 SVGs are reference variants and milestones. Downloading an asset never assigns it to a user. Server-specific and third-party contributor badges are outside this global author decoration.

Badge references come from [XYZenix](https://gist.github.com/XYZenix/c45156b7c883b5301c9028e39d71b479) and [DiscordBadgesAssets](https://github.com/Riyoway/DiscordBadgesAssets). The original plugin is credited to Inbestigator and KrystalSkull in [Equicord](https://github.com/Equicord/Equicord/tree/main/src/equicordplugins/showBadgesInChat).
