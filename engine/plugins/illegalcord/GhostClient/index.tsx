/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { isPluginEnabled } from "@api/PluginManager";
import { useSettings } from "@api/Settings";
import ErrorBoundary from "@components/ErrorBoundary";
import { Paragraph } from "@components/Paragraph";
import { EquicordDevs } from "@utils/constants";
import definePlugin from "@utils/types";
import type { Activity } from "@vencord/discord-types";
import { ApplicationStreamingStore, SelectedGuildStore, StreamerModeStore, useStateFromStores } from "@webpack/common";

import { handleKeyDown, isGhostClientActive, onChange, settings, toggleGhostClient } from "./settings";
import { refreshSuspension, stopSuspension } from "./suspension";

const INTERFACE_KEYS = ["active", "streamerMode", "blacklistedGuilds"] satisfies Parameters<typeof settings.use>[0];
const CLIENT_NAMES = /\b(?:snowcord|legalcord|sunbird|illegalcord|equicord|vencord|vesktop|equibop|betterdiscord|nightcord|testcord)\b/i;
const RECOGNIZABLE_PLUGINS: Record<string, string> = {
    CustomRPC: "Custom activities remain public unless they mention a filtered client name.",
    RichPresence: "Extra music and application activities remain public.",
    FakeNitro: "Some emoji and sticker features send recognizable links.",
    StatusCycler: "Custom status changes remain public.",
    ClientTheme: "Custom client colors remain visible in screen captures.",
    BadgeSelector: "Modified local profile badges can remain visible in screen captures.",
    ServerBadges: "Modified local server badges remain visible in screen captures.",
    MessageLoggerEnhanced: "Deleted and edited messages can remain visible in screen captures.",
    SnowcordMessageLogger: "Local message logs remain visible in screen captures.",
    ShowHiddenChannels: "Hidden channel entries remain visible in screen captures."
};
const AUDIT_KEYS: Parameters<typeof useSettings>[0] = Object.keys(RECOGNIZABLE_PLUGINS).map((name: string) => `plugins.${name}.enabled` as const);
const commands = [
    { name: "ghostclient", description: "Toggle manual GhostClient activation.", execute: toggleGhostClient },
    {
        name: "ghostclient-settings",
        description: "Show or hide the Snowcord settings section.",
        execute() { settings.store.hideSettings = !settings.store.hideSettings; }
    }
];

function refreshPrivacy() {
    refreshSuspension();
    equicord.native.hideSettingsSection?.(isGhostClientActive() && settings.plain.hideSettings);
}

function useInterfaceHidden() {
    const { active, streamerMode, blacklistedGuilds } = settings.use(INTERFACE_KEYS);
    return useStateFromStores([ApplicationStreamingStore, StreamerModeStore, SelectedGuildStore], isGhostClientActive,
        [active, streamerMode, blacklistedGuilds]);
}

function GhostClientAbout() {
    useSettings(AUDIT_KEYS);
    const active = useInterfaceHidden();
    const recognizable = Object.entries(RECOGNIZABLE_PLUGINS).filter(([name]: [string, string]) => isPluginEnabled(name));

    return (
        <>
            <Paragraph>{active ? "GhostClient is active." : "The Snowcord interface is visible."}</Paragraph>
            <Paragraph>
                GhostClient pauses your other plugins and switches them back on when you leave it, also after a restart.
                That hides their buttons, menu entries, badges, profile, message, member list and server list icons, and the Dynamic Island.
                A plugin that needs a restart to turn off can keep affecting Discord until then.
                Client Diagnostics, LarpCord with its email and phone replacements, StreamProof, DiscordLock and LegalWarnings keep running.
            </Paragraph>
            <Paragraph>
                Streamer Mode automatically hides the interface during screen sharing or Discord Streamer Mode.
                The server blacklist automatically hides it only while sharing your screen and viewing a selected server.
                Both restore the interface when their conditions end.
                Manual activation stays in effect until you turn it off.
            </Paragraph>
            <Paragraph>
                Press the configured shortcut (F6 by default) or use /ghostclient to toggle manual activation.
                Automatic triggers keep the interface hidden while their conditions apply.
                The shortcut works while Discord is focused, including when its settings section is hidden.
                Reopen settings after toggling to update the sidebar. Use /ghostclient-settings to change the sidebar preference.
            </Paragraph>
            <Paragraph>
                Themes can still reveal modifications.
                Public badges loaded by another user's client must be removed from their public source.
                This plugin cannot erase messages or activities other users have already seen.
            </Paragraph>
            <Paragraph>Enabled plugins with additional effects to review:</Paragraph>
            {recognizable.length ? <ul>{recognizable.map(([name, reason]: [string, string]) => <li key={name}><strong>{name}:</strong> {reason}</li>)}</ul>
                : <Paragraph>No plugins from the review list are enabled.</Paragraph>}
        </>
    );
}

export default definePlugin({
    name: "GhostClient",
    description: "Reduces visible client mod clues in activities and screen captures.",
    authors: [EquicordDevs.irritably],
    tags: ["Privacy", "Utility"],
    settings,
    settingsAboutComponent: ErrorBoundary.wrap(GhostClientAbout, { noop: true }),
    toolboxActions: { "Toggle GhostClient": toggleGhostClient },
    commands,
    flux: {
        STREAM_CREATE: refreshPrivacy,
        STREAM_DELETE: refreshPrivacy,
        VOICE_STATE_UPDATE: refreshPrivacy,
        STREAMER_MODE_UPDATE: refreshPrivacy,
        CHANNEL_SELECT: refreshPrivacy
    },

    start() {
        onChange(refreshPrivacy);
        // Plugins that were still paused when Discord closed come back here, unless it is still active.
        refreshPrivacy();
    },

    stop() {
        onChange(() => { });
        stopSuspension();
        equicord.native.hideSettingsSection?.(false);
    },

    phoenix: {
        gatewayBefore: { "equicord:keydown": handleKeyDown },
        gatewaySendBefore: {
            PRESENCE_UPDATE(data: { activities?: Activity[]; }) {
                const allowed = data.activities?.filter(activity => this.isActivityAllowed(activity));
                if (allowed && allowed.length !== data.activities!.length) return { ...data, activities: allowed };
            }
        }
    },

    isActivityAllowed(activity: Activity) {
        if (!isGhostClientActive() || !settings.plain.hideBrandedActivities) return true;
        return ![
            activity.name, activity.details, activity.state, activity.url, activity.details_url, activity.state_url,
            ...Object.values(activity.assets ?? {}), ...activity.buttons ?? [], ...activity.metadata?.button_urls ?? []
        ].some((text: string | undefined) => text != null && CLIENT_NAMES.test(text));
    }
});
