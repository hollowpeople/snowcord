/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export function getResourceUsage(_event?: unknown) {
    try {
        const usage = equicord.native.processUsage!();
        return { success: true as const, cpuPercent: usage.cpuPercent, memoryMb: usage.workingSet / 1048576 };
    } catch {
        return { success: false as const, error: "Discord resource usage is unavailable." };
    }
}
