/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import illegalcordIcon from "file://./snowcord.png?base64";

export type IconMode = "illegalcord" | "custom" | "original";
export type IconResult = { success: true; preview: string; client: string; changed: number; failed: number; } | { success: false; error: string; };

const isMode = (value: unknown): value is IconMode => value === "illegalcord" || value === "custom" || value === "original";
const load = (mode: IconMode): string | null => mode === "illegalcord" ? illegalcordIcon : mode === "custom" ? equicord.storage.get("custom.png", null) : null;
const result = (icon: string | null): IconResult => ({ success: true, preview: icon ? `data:image/png;base64,${icon}` : "", client: "Discord", changed: 0, failed: 0 });

export async function preview(_event: unknown, mode: unknown): Promise<IconResult> {
    if (!isMode(mode)) return { success: false, error: "Choose a supported icon." };
    const icon = load(mode);
    return mode === "custom" && !icon ? { success: false, error: "The saved icon could not be loaded. Choose an image again or use the Snowcord icon." } : result(icon);
}

export async function configure(_event: unknown, mode: unknown, _shortcuts: unknown, data?: unknown): Promise<IconResult> {
    if (!isMode(mode) || (data !== undefined && (mode !== "custom" || typeof data !== "string" || data.length > 2_800_000))) return { success: false, error: "Invalid icon settings." };
    try {
        if (typeof data === "string" && !/^data:image\/png;base64,[A-Za-z0-9+/]+={0,2}$/.test(data)) return { success: false, error: "Choose a PNG image." };
        const icon = typeof data === "string" ? data.slice("data:image/png;base64,".length) : load(mode);
        if (mode !== "original" && !icon) return { success: false, error: "Choose a valid PNG image up to 2 MB and 4096 pixels per side." };
        equicord.native.setWindowIcon!(icon);
        if (typeof data === "string") equicord.storage.set("custom.png", icon);
        return result(icon);
    } catch {
        return { success: false, error: "Choose a valid PNG image up to 2 MB and 4096 pixels per side." };
    }
}
