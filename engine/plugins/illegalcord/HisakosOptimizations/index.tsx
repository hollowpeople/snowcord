/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { isPluginEnabled } from "@api/PluginManager";
import { definePluginSettings } from "@api/Settings";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { OptionType } from "@utils/types";

let started = false;

const settings = definePluginSettings({
    disableSpringAnimations: {
        type: OptionType.BOOLEAN,
        description: "Skip Discord spring animations.",
        default: true,
        disabled: () => isPluginEnabled("DisableAnimations"),
        onChange: syncSpringAnimations
    },
    disableTypingDots: {
        type: OptionType.BOOLEAN,
        description: "Disable the CPU intensive typing dots animation.",
        default: true,
        disabled: () => isPluginEnabled("NoTypingAnimation")
    }
});

function syncSpringAnimations() {
    if (isPluginEnabled("DisableAnimations")) return;
    equicord.native.setReduceMotion?.(started && settings.store.disableSpringAnimations);
}

export default definePlugin({
    name: "Hisako's Optimizations",
    description: "Reduces animation overhead.",
    authors: [EquicordDevs.irritably],
    tags: ["Utility", "Appearance"],
    searchTerms: ["performance", "optimization", "lag", "animation", "emoji", "memory"],
    settings,

    // The engine reads disableTypingDots itself.
    start() {
        started = true;
        syncSpringAnimations();
    },

    stop() {
        started = false;
        syncSpringAnimations();
    }
});
