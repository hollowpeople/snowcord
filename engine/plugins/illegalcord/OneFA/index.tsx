/*
 * Vencord, a Discord client mod
 * Copyright (c) 2024 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { EquicordDevs } from "@utils/constants";
import definePlugin from "@utils/types";
import { showToast, UserStore } from "@webpack/common";

// Phoenix shows the warning for servers that ask their moderators for two steps, so it is told that none does.
function hide(guild: { mfa_level?: number; properties?: { mfa_level?: number; }; } | undefined) {
    let changed = false;
    for (const part of [guild, guild?.properties]) {
        if (!part?.mfa_level) continue;
        part.mfa_level = 0;
        changed = true;
    }
    return changed;
}

export default definePlugin({
    name: "1FA",
    description: "hide the 2fa moderation warning because annoying",
    tags: ["Appearance", "Utility"],
    authors: [EquicordDevs.Death],
    start() {
        // Phoenix reads it when a server arrives, which has happened by now.
        if (UserStore.getCurrentUser()) showToast("Restart Discord to hide the 2FA warning.");
    },
    phoenix: {
        gatewayBefore: {
            READY(data: { guilds?: Parameters<typeof hide>[0][]; }) {
                if ((data.guilds ?? []).map(hide).some(Boolean)) return data;
            },
            GUILD_CREATE(data: Parameters<typeof hide>[0]) {
                if (hide(data)) return data;
            },
            GUILD_UPDATE(data: Parameters<typeof hide>[0]) {
                if (hide(data)) return data;
            }
        }
    }
});
