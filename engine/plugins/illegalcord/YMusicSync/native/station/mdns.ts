/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job } from "../../../_runtime/node";

export interface DiscoveredStation {
    deviceId: string;
    platform: string;
    name: string;
    host: string;
    port: number;
}

/** Asks the home network for Yandex speakers, for 15 seconds. */
export const discoverStations = (): Promise<DiscoveredStation[]> => job("yandexStations");
