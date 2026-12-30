/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { disableStyle, enableStyle } from "@api/Styles";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { ReporterTestable } from "@utils/types";

import { YMusicSyncPlayer } from "./components/Player";
import { startRichPresence, stopRichPresence } from "./richPresence";
import { settings } from "./settings";
import { YMusicSyncStore } from "./store";
import style from "./styles.css?managed";

export default definePlugin({
    name: "YMusicSync",
    description: "Control Yandex Music through Ynison and Discord RPC",
    authors: [EquicordDevs.diram1x],
    tags: ["Media", "Utility"],
    searchTerms: ["Yandex Music", "Ynison", "YMusicSync", "Music Controls"],
    settings,
    reporterTestable: ReporterTestable.None,

    accountPanel: YMusicSyncPlayer,

    start() {
        enableStyle(style);
        void YMusicSyncStore.start();
        startRichPresence();
    },

    stop() {
        disableStyle(style);
        stopRichPresence();
        void YMusicSyncStore.stop();
    },

    toolboxActions: {
        "Reconnect to Ynison": () => void YMusicSyncStore.restart(),
        "Rescan for Yandex Station": () => void YMusicSyncStore.rescanStations(),
        "Log YMusicSync diagnostics": () => void YMusicSyncStore.logDiagnostics()
    }
});
