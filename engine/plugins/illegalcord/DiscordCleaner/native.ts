/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job } from "../_runtime/node";

interface FileCleanup {
    removed: number;
    failed: number;
}

type CleanupResult = { success: true; files: FileCleanup; failedCaches: string[]; } | { success: false; error: string; };

let cleaning = false;

export async function clean(_event: unknown, cache: unknown, logs: unknown, temporary: unknown): Promise<CleanupResult> {
    if (typeof cache !== "boolean" || typeof logs !== "boolean" || typeof temporary !== "boolean" || !(cache || logs || temporary))
        return { success: false, error: "Select what to clean first." };
    if (cleaning) return { success: false, error: "Cleanup is already running." };

    cleaning = true;
    try {
        return { success: true, files: await job("cleanPhoenixFiles", cache, logs, temporary), failedCaches: [] };
    } catch {
        return { success: false, error: "Could not identify the Discord data folder." };
    } finally {
        cleaning = false;
    }
}
