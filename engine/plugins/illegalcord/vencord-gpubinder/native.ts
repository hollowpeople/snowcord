/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export interface GpuInfo {
    id: string;
    specificAdapter: string;
    name: string;
    vendor: string;
    driverVersion: string;
    dedicatedMemoryBytes: number;
    preference: GpuPreference;
    preferenceLabel: string;
}

type GpuPreference = 0 | 1 | 2;

interface RawGpuInfo {
    Name?: string;
    PNPDeviceID?: string;
    AdapterCompatibility?: string;
    DriverVersion?: string;
    AdapterRAM?: number;
}

interface AppliedGpuPreference {
    changed: boolean;
    selectedGpu: GpuInfo | null;
    preference: GpuPreference;
}

export interface GpuState {
    gpus: GpuInfo[];
    configuredGpuId: string;
    configuredGpu: GpuInfo | null;
}

function getPreferenceLabel(preference: GpuPreference) {
    switch (preference) {
        case 2:
            return "High performance";
        case 1:
            return "Power saving";
        default:
            return "System default";
    }
}

function inferGpuPreference(name: string, vendor: string): GpuPreference {
    const haystack = `${name} ${vendor}`.toLowerCase();

    if (/\b(radeon\(tm\) graphics|radeon graphics|radeon \d{3,4}m)\b/.test(haystack)) {
        return 1;
    }

    if (/\b(nvidia|geforce|quadro|rtx|gtx|tesla|radeon rx|radeon pro|firepro|intel\(r\) arc|intel arc)\b/.test(haystack)) {
        return 2;
    }

    if (/\b(intel|uhd graphics|iris xe|hd graphics|vega|integrated)\b/.test(haystack)) {
        return 1;
    }

    return 2;
}

function getSpecificAdapterId(pnpDeviceId: string) {
    const match = /VEN_([^&]+)&DEV_([^&]+)&SUBSYS_([^&]+)/i.exec(pnpDeviceId);
    if (!match) return "";

    return `${match[1]}&${match[2]}&${match[3]}`.toUpperCase();
}

function parseSpecificAdapter(value: string) {
    return /SpecificAdapter=([^;]+)/i.exec(value)?.[1]?.toUpperCase() ?? "";
}

function normalizeGpu(rawGpu: RawGpuInfo, index: number): GpuInfo | null {
    const name = rawGpu.Name?.trim();
    if (!name) return null;

    const vendor = rawGpu.AdapterCompatibility?.trim() || "Unknown vendor";
    const pnpDeviceId = rawGpu.PNPDeviceID?.trim() || "";
    const specificAdapter = getSpecificAdapterId(pnpDeviceId);
    const id = pnpDeviceId || specificAdapter || `${vendor}:${name}:${index}`;
    const preference = inferGpuPreference(name, vendor);

    return {
        id,
        specificAdapter,
        name,
        vendor,
        driverVersion: rawGpu.DriverVersion?.trim() || "Unknown driver",
        dedicatedMemoryBytes: Math.max(0, Number(rawGpu.AdapterRAM) || 0),
        preference,
        preferenceLabel: getPreferenceLabel(preference),
    };
}

async function enumerateGpus(): Promise<GpuInfo[]> {
    try {
        return (equicord.native.gpuAdapters!() as RawGpuInfo[]).map(normalizeGpu).filter(Boolean) as GpuInfo[];
    } catch (error) {
        console.error("[GpuBinder Native] Failed to enumerate GPUs:", error);
        return [];
    }
}

async function resolveSelectedGpu(selectedGpuId: string): Promise<GpuInfo | null> {
    const gpus = await enumerateGpus();

    if (selectedGpuId) {
        const selectedGpu = gpus.find(gpu => gpu.id === selectedGpuId);
        if (selectedGpu) return selectedGpu;
    }

    return gpus.find(gpu => gpu.preference === 2) ?? gpus[0] ?? null;
}

function findGpuBySpecificAdapter(gpus: GpuInfo[], specificAdapter: string) {
    return gpus.find(gpu => gpu.specificAdapter === specificAdapter) ?? null;
}

/**
 * Manages Windows Graphics Settings (DirectX) for Discord.
 * Automatically binds the current Discord executable to the preferred GPU
 * and cleans up stale registry entries from previous versions.
 */
export async function getGpus(_event: unknown): Promise<GpuInfo[]> {
    return enumerateGpus();
}

export async function getGpuState(_event: unknown): Promise<GpuState> {
    const gpus = await enumerateGpus();

    try {
        const currentValue = equicord.native.gpuPreference!();
        const configuredGpu = findGpuBySpecificAdapter(gpus, parseSpecificAdapter(currentValue));

        return {
            gpus,
            configuredGpuId: configuredGpu?.id ?? "",
            configuredGpu,
        };
    } catch (error) {
        console.error("[GpuBinder Native] Failed to read configured GPU:", error);
        return { gpus, configuredGpuId: "", configuredGpu: null };
    }
}

export async function applyGpuPreference(_event: unknown, selectedGpuId: string | number): Promise<AppliedGpuPreference> {
    try {
        const selectedGpu = typeof selectedGpuId === "number"
            ? null
            : await resolveSelectedGpu(selectedGpuId);
        const preference = typeof selectedGpuId === "number"
            ? Math.max(0, Math.min(2, selectedGpuId)) as GpuPreference
            : selectedGpu?.preference ?? 2;
        const gpuValue = selectedGpu?.specificAdapter
            ? `SpecificAdapter=${selectedGpu.specificAdapter};GpuPreference=1073741824;`
            : `GpuPreference=${preference};`;

        const changed = equicord.native.gpuPreference!() !== (preference === 0 && !selectedGpu ? "" : gpuValue);
        if (changed && !equicord.native.setGpuPreference!(selectedGpu?.specificAdapter || preference)) throw new Error("Windows refused the preference");

        return { changed, selectedGpu, preference };
    } catch (error) {
        console.error("[GpuBinder Native] Registry operation failed:", error);
        throw error;
    }
}
