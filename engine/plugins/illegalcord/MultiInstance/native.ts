/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job } from "../_runtime/node";

// The engine starts and watches the extra Discords. The original's Electron windows are whole Discords here, each with a
// data folder of its own.

export type InstanceMode = "detached" | "grouped";

export interface InstanceUser {
    id: string;
    username: string;
    globalName?: string | null;
    avatarUrl: string;
}

export interface InstanceStatus {
    id: string;
    mode: InstanceMode;
    user?: InstanceUser;
}

interface InstanceResult {
    ok: boolean;
    error?: string;
}

async function result(run: () => unknown): Promise<InstanceResult> {
    try {
        await run();
        return { ok: true };
    } catch (error) {
        return { ok: false, error: error instanceof Error ? error.message : String(error) };
    }
}

export const openInstance = (_: unknown, id: string, saveSession: boolean, performanceMode: boolean, mode: InstanceMode) =>
    result(() => equicord.native.openInstance!(id, saveSession, performanceMode, mode));
export const getOpenInstances = async (): Promise<InstanceStatus[]> => equicord.native.openInstances!();
export const closeInstance = (_: unknown, id: string) => result(() => job("closeInstance", id));
export const closeAllInstances = () => result(() => job("closeInstance", null));
export const clearSavedSession = (_: unknown, id: string) => result(() => equicord.native.clearInstance!(id));
export const reportInstanceUser = async (_: unknown, user: InstanceUser | null) => equicord.native.reportInstanceUser?.(user);
