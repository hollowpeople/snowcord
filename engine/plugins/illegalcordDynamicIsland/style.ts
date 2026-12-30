/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The custom properties style.css reads, for Discord's own theme and for each island colour.

export type IslandColor = "transparent" | "theme" | "amoled" | "white" | "blue" | "pink";

export interface Variables {
    backgroundFloating: string;
    backgroundModSubtle: string;
    backgroundModStrong: string;
    backgroundModifierHover: string;
    borderSubtle: string;
    borderStrong: string;
    textDefault: string;
    headerPrimary: string;
    textMuted: string;
    interactiveNormal: string;
    interactiveHover: string;
}

export const BRAND = "#5865f2ff";
export const GREEN = "#23a55aff";
export const RED = "#f23f43ff";
export const WHITE = "#ffffffff";

/** Discord's dark theme, for the names Phoenix has no colour for. */
const DISCORD: Variables = {
    backgroundFloating: "#28282dff",
    backgroundModSubtle: "#97979f14",
    backgroundModStrong: "#97979f33",
    backgroundModifierHover: "#97979f1f",
    borderSubtle: "#97979f1f",
    borderStrong: "#97979f70",
    textDefault: "#dfe0e2ff",
    headerPrimary: "#fbfbfbff",
    textMuted: "#94959cff",
    interactiveNormal: "#aaaab1ff",
    interactiveHover: "#fbfbfbff",
};

const NAMES: Record<keyof Variables, string[]> = {
    backgroundFloating: ["background-floating", "background-surface-high"],
    backgroundModSubtle: ["background-mod-subtle"],
    backgroundModStrong: ["background-mod-strong"],
    backgroundModifierHover: ["background-modifier-hover"],
    borderSubtle: ["border-subtle"],
    borderStrong: ["border-strong"],
    textDefault: ["text-default"],
    headerPrimary: ["header-primary", "text-strong"],
    textMuted: ["text-muted"],
    interactiveNormal: ["interactive-normal", "interactive-text-default"],
    interactiveHover: ["interactive-hover", "interactive-text-hover"],
};

const COLORS: Partial<Record<IslandColor, Variables>> = {
    amoled: {
        backgroundFloating: "#000000ff",
        backgroundModSubtle: "#111111ff",
        backgroundModStrong: "#1a1a1aff",
        backgroundModifierHover: "#242424ff",
        borderSubtle: "#2b2b2bff",
        borderStrong: "#555555ff",
        textDefault: "#dbdee1ff",
        headerPrimary: "#ffffffff",
        textMuted: "#aeb1b6ff",
        interactiveNormal: "#b5bac1ff",
        interactiveHover: "#ffffffff",
    },
    white: {
        backgroundFloating: "#ffffffff",
        backgroundModSubtle: "#f2f3f5ff",
        backgroundModStrong: "#e3e5e8ff",
        backgroundModifierHover: "#d9dce1ff",
        borderSubtle: "#d4d7dcff",
        borderStrong: "#9da2aaff",
        textDefault: "#313338ff",
        headerPrimary: "#111214ff",
        textMuted: "#5c5e66ff",
        interactiveNormal: "#4e5058ff",
        interactiveHover: "#111214ff",
    },
    blue: {
        backgroundFloating: "#c9edffff",
        backgroundModSubtle: "#b8e5fbff",
        backgroundModStrong: "#a6dcf7ff",
        backgroundModifierHover: "#92d1f0ff",
        borderSubtle: "#75bdddff",
        borderStrong: "#438dacff",
        textDefault: "#173849ff",
        headerPrimary: "#092635ff",
        textMuted: "#41697bff",
        interactiveNormal: "#285b72ff",
        interactiveHover: "#092635ff",
    },
    pink: {
        backgroundFloating: "#ffd6e9ff",
        backgroundModSubtle: "#f8c6ddff",
        backgroundModStrong: "#efb4d0ff",
        backgroundModifierHover: "#e8a2c3ff",
        borderSubtle: "#d98eb2ff",
        borderStrong: "#a94e79ff",
        textDefault: "#57253dff",
        headerPrimary: "#351225ff",
        textMuted: "#84546bff",
        interactiveNormal: "#77405aff",
        interactiveHover: "#351225ff",
    },
};

export function variables(color: IslandColor, theme: Record<string, string>): Variables {
    const own = COLORS[color];
    if (own) return own;
    const found = { ...DISCORD };
    for (const key of Object.keys(NAMES) as (keyof Variables)[]) {
        const name = NAMES[key].find(name => theme[name]);
        if (name) found[key] = theme[name];
    }
    return found;
}
