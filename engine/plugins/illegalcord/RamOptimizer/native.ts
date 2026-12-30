/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export type ImageAnimationPolicy = "animate" | "animateOnce" | "noAnimation";

export interface ProcessMemory {
    name: string;
    type: string;
    memoryMb: number;
}

export interface MemorySnapshot {
    totalMb: number;
    rendererMb: number;
    systemFreeMb: number;
    systemTotalMb: number;
    systemFreePercent: number;
    processes: ProcessMemory[];
}

export type OptimizationResult =
    | { status: "optimized"; snapshot: MemorySnapshot; beforeMb: number; aggressive: boolean; }
    | { status: "belowThreshold"; snapshot: MemorySnapshot; }
    | { status: "debuggerBusy"; snapshot: MemorySnapshot; }
    | { status: "audioActive"; snapshot: MemorySnapshot; }
    | { status: "error"; error: string; };

const toMb = (bytes: number) => Math.round(bytes / 1048576);

function createMemorySnapshot(): MemorySnapshot {
    const usage = equicord.native.processUsage!();
    const memoryMb = toMb(usage.workingSet);
    return {
        totalMb: memoryMb,
        rendererMb: memoryMb,
        systemFreeMb: toMb(usage.systemFree),
        systemTotalMb: toMb(usage.systemTotal),
        systemFreePercent: Math.round(usage.systemFree / usage.systemTotal * 1000) / 10,
        // Phoenix is one process.
        processes: [{ name: "Discord Phoenix", type: "Browser", memoryMb }],
    };
}

export const getMemorySnapshot = (_event?: unknown) => createMemorySnapshot();

/** Phoenix has no image animation policy or spell checker of Chromium's. */
export const configure = (_event?: unknown, ..._options: unknown[]) => false;
export const restore = (_event?: unknown) => true;

export async function optimize(
    _event: unknown,
    minimumTotalMemoryMb: number,
    minimumSystemFreePercent: number,
    force: boolean,
    aggressive: boolean
): Promise<OptimizationResult> {
    if (!Number.isFinite(minimumTotalMemoryMb) || minimumTotalMemoryMb < 0 || minimumTotalMemoryMb > 65_536) {
        return { status: "error", error: "The Discord memory threshold is invalid." };
    }

    if (!Number.isFinite(minimumSystemFreePercent) || minimumSystemFreePercent < 0 || minimumSystemFreePercent > 100) {
        return { status: "error", error: "The system memory threshold is invalid." };
    }

    if (typeof force !== "boolean" || typeof aggressive !== "boolean") {
        return { status: "error", error: "The Discord renderer is not available." };
    }

    const snapshot = createMemorySnapshot();
    const systemMemoryLow = snapshot.systemFreePercent <= minimumSystemFreePercent;
    if (!force && (!systemMemoryLow || snapshot.totalMb < minimumTotalMemoryMb)) {
        return { status: "belowThreshold", snapshot };
    }

    return equicord.native.trimMemory!()
        ? { status: "optimized", snapshot: createMemorySnapshot(), beforeMb: snapshot.totalMb, aggressive: force && aggressive }
        : { status: "error", error: "Windows could not take back unused memory." };
}
