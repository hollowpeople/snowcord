/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

type NativeResult = { success: boolean; error?: string; };

const open = async (page: unknown): Promise<NativeResult> => equicord.native.openPrivateWindow!(String(page))
    ? { success: true }
    : { success: false, error: "No browser with a private window was found." };

export const openSearchEngine = (_event: unknown, engine: unknown) => open(engine);
export const openBrowserLeaks = (_event?: unknown) => open("browserleaks");
