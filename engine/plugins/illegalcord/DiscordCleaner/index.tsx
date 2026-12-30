/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { definePluginSettings } from "@api/Settings";
import { Button } from "@components/Button";
import ErrorBoundary from "@components/ErrorBoundary";
import { Paragraph } from "@components/Paragraph";
import { EquicordDevs } from "@utils/constants";
import { Margins } from "@utils/margins";
import definePlugin, { OptionType, type PluginNative } from "@utils/types";
import { React, useState } from "@webpack/common";

import { frequencies } from "./schedule";

const Native = VencordNative.pluginHelpers.DiscordCleaner as PluginNative<typeof import("./native")>;
const CLEANUP_KEYS: ["cache", "logs", "temporary"] = ["cache", "logs", "temporary"];

let timer: ReturnType<typeof setInterval> | undefined;
let started = false;

function schedule() {
    clearInterval(timer);
    const { frequency } = settings.store;
    if (started && frequency) timer = setInterval(() => {
        const { cache, logs, temporary } = settings.store;
        if (cache || logs || temporary) void Native.clean(cache, logs, temporary);
    }, frequency * 60_000);
}

const settings = definePluginSettings({
    frequency: {
        type: OptionType.SELECT,
        displayName: "Cleanup frequency",
        description: "Schedule cleanup while Discord is running.",
        options: frequencies,
        onChange: schedule,
    },
    cache: {
        type: OptionType.BOOLEAN,
        description: "Clear downloaded media and icon caches.",
        default: true,
    },
    logs: {
        type: OptionType.BOOLEAN,
        description: "Remove Discord's log files.",
        default: true,
    },
    temporary: {
        type: OptionType.BOOLEAN,
        description: "Remove temporary files and crash dumps.",
        default: true,
    },
});

function CleanerSettings() {
    const { cache, logs, temporary } = settings.use(CLEANUP_KEYS);
    const [busy, setBusy] = useState(false);
    const [status, setStatus] = useState("");

    async function clean() {
        setBusy(true);
        setStatus("");
        try {
            const result = await Native.clean(cache, logs, temporary);
            if (!result.success) {
                setStatus(result.error);
                return;
            }
            const { files, failedCaches } = result;
            const summary: string[] = [];
            if (cache) summary.push(failedCaches.length ? `Could not clear ${failedCaches.join(", ")}.` : "Cleared caches.");
            {
                summary.push(files.removed === 1 ? "Removed 1 file." : `Removed ${files.removed} files.`);
                if (files.failed) summary.push("Some files or folders could not be accessed. You can try again after restarting Discord.");
            }
            setStatus(summary.join(" "));
        } catch {
            setStatus("Could not reach the cleanup service. Restart Discord and try again.");
        } finally {
            setBusy(false);
        }
    }

    return <>
        <Paragraph className={Margins.bottom8}>Free up space used by this Discord client. Your sign in, settings and downloads are kept.</Paragraph>
        <Paragraph>Cleanup removes leftover files. Files written in the last ten minutes are left alone.</Paragraph>
        <Button className={Margins.top8} onClick={() => void clean()} disabled={busy || !(cache || logs || temporary)}>
            {busy ? "Cleaning Discord files…" : "Clean Discord files"}
        </Button>
        {status ? <Paragraph className={Margins.top8} role="status">{status}</Paragraph> : null}
    </>;
}

export default definePlugin({
    name: "DiscordCleaner",
    description: "Clears Discord cache, logs and old temporary files.",
    authors: [EquicordDevs.irritably],
    settings,
    settingsAboutComponent: ErrorBoundary.wrap(CleanerSettings, { noop: true }),
    start() {
        started = true;
        schedule();
    },
    stop() {
        started = false;
        schedule();
    },
});
