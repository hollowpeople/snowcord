/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { isPluginEnabled, plugins, startPlugin, stopPlugin } from "@api/PluginManager";

import { isGhostClientActive, settings } from "./settings";

// What a plugin adds to Discord goes when it stops: its buttons, menu entries, badges, icons and pages. So pausing the
// others hides them all. Which ones were on is saved first, so they come back even if Discord closes in between.

// Kept as in the original, and those that hide or protect something, which pausing would undo in front of everyone.
const RETAINED = new Set(["GhostClient", "LarpCord", "ClientDiagnostics", "StreamProof", "DiscordLock", "LegalWarnings"]);

function resume() {
    const { suspendedPlugins } = settings.plain;
    if (!suspendedPlugins) return;
    for (const name of suspendedPlugins) {
        if (name in plugins && !isPluginEnabled(name)) startPlugin(plugins[name]);
    }
    settings.store.suspendedPlugins = undefined;
}

export function refreshSuspension() {
    if (!isGhostClientActive()) return resume();
    const running = Object.values(plugins).filter(plugin => !RETAINED.has(plugin.name) && !plugin.required && isPluginEnabled(plugin.name));
    if (!running.length) return;
    settings.store.suspendedPlugins = [...new Set([...settings.plain.suspendedPlugins ?? [], ...running.map(plugin => plugin.name)])];
    for (const plugin of running) stopPlugin(plugin);
}

export const stopSuspension = resume;
