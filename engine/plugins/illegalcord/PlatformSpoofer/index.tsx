/*
 * Vencord, a Discord client mod
 * Copyright (c) 2024 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// PlatformSpoof by k1ng_op (https://github.com/k1ng0p/PlatformSpoof), on Phoenix's own sign-in frame.

import { definePluginSettings } from "@api/Settings";
import { Notice } from "@components/Notice";
import definePlugin, { OptionType } from "@utils/types";
import { showToast } from "@webpack/common";

type Platform = "off" | "desktop" | "web" | "mobile" | "meta" | "console";

/** Accounts of one start sign in together. */
const TOGETHER = 3_000;
/** Discord cancels a login it refuses within seconds. Signing in again this soon likely means that it did. */
const REFUSED_WITHIN = 5 * 60_000;

const settings = definePluginSettings({
    platform: {
        type: OptionType.SELECT,
        description: "Platform to spoof as",
        restartNeeded: true,
        options: [
            { label: "Off",                                value: "off", default: true },
            { label: "Desktop (Windows)",                  value: "desktop" },
            { label: "Web / Browser (Chrome)",             value: "web"     },
            { label: "Mobile (Discord Android)",           value: "mobile"  },
            { label: "Meta Quest / VR → VR: Online",       value: "meta"    },
            { label: "Console",                            value: "console" },
        ],
        onChange: () => { settings.store.spoofedAt = 0; },
    },
    spoofedAt: {
        type: OptionType.NUMBER,
        description: "When the last spoofed sign-in was sent",
        default: 0,
        hidden: true,
    },
});

function getSpoofProps(): Record<string, string> | null {
    switch (settings.store.platform as Platform) {
        case "desktop": return { os: "Windows",     browser: "Discord Client",   device: "" };
        case "web":     return { os: "Linux",       browser: "Chrome",           device: "" };
        case "mobile":  return { os: "Android",     browser: "Discord Android",  device: "Discord Android" };
        case "meta":    return { os: "Android",     browser: "Discord VR",       device: "Meta Quest" };
        case "console": return { os: "Playstation", browser: "Discord Embedded", device: "PlayStation" };
        default:        return null;
    }
}

export default definePlugin({
    name: "PlatformSpoofer",
    description: "Spoof your Discord client platform status",
    tags: ["Utility"],
    authors: [{ name: "k1ng_op", id: 641266820187160576n }],
    settingsAboutComponent: () => (
        <Notice.Warning>
            Discord checks the platform a login claims to be. It can refuse a spoofed one and log you out, and it may warn or ban your account. If you have to sign in again within five minutes, this goes back to Off and that login is a normal one.
        </Notice.Warning>
    ),
    settings,
    phoenix: {
        gatewaySendBefore: {
            IDENTIFY(data: any) {
                const spoof = getSpoofProps();
                if (!spoof || !data?.properties) return;
                const since = Date.now() - settings.store.spoofedAt;
                if (since > TOGETHER && since < REFUSED_WITHIN) {
                    settings.store.platform = "off";
                    showToast({ text: "You had to sign in again right after spoofing your platform, so PlatformSpoofer is set to Off.", variant: "critical" });
                    return;
                }
                if (since >= REFUSED_WITHIN) settings.store.spoofedAt = Date.now();
                Object.assign(data.properties, spoof);
                return data;
            }
        }
    }
});
