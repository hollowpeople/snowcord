/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job } from "../_runtime/node";

export type DnsFamily = 4 | 6;

export interface DnsResolveResult {
    success: boolean;
    hostname: string;
    server: string;
    family: DnsFamily;
    addresses: string[];
    error?: string;
}

const DEFAULT_TIMEOUT_MS = 5000;

function getErrorMessage(error: unknown) {
    return error instanceof Error ? error.message : String(error);
}

function normalizeServers(servers: string[]) {
    return servers
        .map(server => server.trim())
        .filter(Boolean);
}

async function resolveHost(hostname: string, servers: string[], family: DnsFamily, timeoutMs: number): Promise<DnsResolveResult> {
    const normalizedServers = normalizeServers(servers);

    if (!normalizedServers.length) {
        return {
            success: false,
            hostname,
            server: "",
            family,
            addresses: [],
            error: "No DNS servers configured."
        };
    }

    try {
        const addresses: string[] = await job("resolveDns", hostname, normalizedServers, family, timeoutMs);

        return {
            success: addresses.length > 0,
            hostname,
            server: normalizedServers.join(", "),
            family,
            addresses,
            error: addresses.length > 0 ? undefined : "No addresses returned."
        };
    } catch (error) {
        return {
            success: false,
            hostname,
            server: normalizedServers.join(", "),
            family,
            addresses: [],
            error: getErrorMessage(error)
        };
    }
}

export async function resolveDNS(
    _event: Electron.IpcMainInvokeEvent,
    hostname: string,
    servers: string[],
    family: DnsFamily = 4,
    timeoutMs = DEFAULT_TIMEOUT_MS
) {
    return resolveHost(hostname, servers, family, timeoutMs);
}
