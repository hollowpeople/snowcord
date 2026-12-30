// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import * as native from "illegalcord:native";

// Illegalcord's native.ts files, which run inside the plugin and call the engine's natives where they need Windows.
const event = { sender: { isDestroyed: () => false } };
const cache = {};
export const pluginHelpers = new Proxy({}, {
    get: (_, plugin) => plugin !== native.owner ? undefined : cache[plugin] ??= new Proxy({}, {
        get: (_, method) => typeof method !== "string" || method === "then" ? undefined : async (...args) => {
            if (plugin !== native.owner || typeof native[method] !== "function") throw new Error("This part is not available on Discord Phoenix");
            return native[method](event, ...args);
        },
    }),
});
export const VencordNative = {
    pluginHelpers, native: { openExternal: url => equicord.native.openExternal(url), getVersions: () => ({ electron: "", chrome: "", node: "" }) },
    settings: { get: () => equicord.PlainSettings, set: async () => { }, getSettingsDir: async () => "" }, quickCss: { get: async () => equicord.styles.getQuickCss(), set: async css => equicord.styles.setQuickCss(css) },
    themes: { getThemesList: async () => equicord.styles.listThemes(), getThemeData: async name => equicord.styles.readTheme(name) }, csp: { isDomainAllowed: async () => true, requestAddOverride: async () => "ok" }, updater: {}, tray: {},
};
