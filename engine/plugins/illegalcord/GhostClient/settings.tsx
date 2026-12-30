/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { isPluginEnabled } from "@api/PluginManager";
import { definePluginSettings } from "@api/Settings";
import { Heading } from "@components/Heading";
import { Paragraph } from "@components/Paragraph";
import { OptionType } from "@utils/types";
import { ApplicationStreamingStore, GuildStore, lodash, React, SearchableSelect, SelectedGuildStore, StreamerModeStore, useStateFromStores } from "@webpack/common";

const BLACKLIST_KEYS: Array<"blacklistedGuilds"> = ["blacklistedGuilds"];

function ServerBlacklist() {
    const { blacklistedGuilds } = settings.use(BLACKLIST_KEYS);
    const options = useStateFromStores([GuildStore], () => Object.values(GuildStore.getGuilds())
        .map(guild => ({ label: guild.name, value: guild.id }))
        .sort((a, b) => a.label.localeCompare(b.label)), undefined, lodash.isEqual);

    return (
        <>
            <Heading>Server blacklist</Heading>
            <Paragraph>Automatically hide the Snowcord interface while sharing your screen and viewing any selected server.</Paragraph>
            <SearchableSelect
                options={options}
                value={blacklistedGuilds}
                multi
                clearable
                closeOnSelect={false}
                maxVisibleItems={6}
                placeholder="Select servers"
                onChange={(values: Array<string | { value: string; }>) => {
                    settings.store.blacklistedGuilds = values.map(value => typeof value === "string" ? value : value.value);
                }}
            />
        </>
    );
}

export function isSharing() {
    return ApplicationStreamingStore != null && StreamerModeStore != null
        && (ApplicationStreamingStore.getCurrentUserActiveStream() != null || StreamerModeStore.enabled);
}

export function isAutomaticallyActive() {
    const {
        streamerMode = settings.store.streamerMode,
        blacklistedGuilds = settings.store.blacklistedGuilds
    } = settings.plain;
    if (streamerMode && isSharing()) return true;
    if (!blacklistedGuilds.length) return false;

    const guildId = SelectedGuildStore?.getGuildId();
    return guildId != null && blacklistedGuilds.includes(guildId) && ApplicationStreamingStore?.getCurrentUserActiveStream() != null;
}

export function isGhostClientActive() {
    return isPluginEnabled("GhostClient") && (settings.plain.active || isAutomaticallyActive());
}

let changed = () => { };
/** Runs when something changes what should be hidden. */
export function onChange(listener: () => void) {
    changed = listener;
}

export const settings = definePluginSettings({
    active: {
        type: OptionType.BOOLEAN,
        description: "Enable GhostClient manually. Automatic activation works independently.",
        default: false,
        onChange: () => changed()
    },
    streamerMode: {
        type: OptionType.BOOLEAN,
        displayName: "Streamer Mode",
        description: "Automatically hide the Snowcord interface while sharing your screen or using Discord Streamer Mode.",
        default: true,
        onChange: () => changed()
    },
    blacklistedGuilds: {
        type: OptionType.COMPONENT,
        component: ServerBlacklist,
        default: Array<string>(),
        onChange: () => changed()
    },
    keybind: {
        type: OptionType.STRING,
        description: "Shortcut while Discord is focused. Use a key such as F6 or a combination such as Ctrl+Shift+D.",
        default: "F6",
        isValid(value: string) {
            const keys = value.toLowerCase().split("+").map(key => key.trim());
            const modifiers = keys.filter(key => ["ctrl", "alt", "shift", "meta"].includes(key));
            const main = keys.filter(key => !modifiers.includes(key));
            return new Set(keys).size === keys.length && main.length === 1
                && /^(?:[a-z0-9]|f(?:[1-9]|1\d|2[0-4])|space|enter|escape|tab|backspace|delete|insert|home|end|pageup|pagedown|arrow(?:up|down|left|right))$/.test(main[0])
                || "Enter a key such as F6 or a combination such as Ctrl+Shift+D.";
        }
    },
    hideSettings: {
        type: OptionType.BOOLEAN,
        description: "Hide the entire Snowcord section in user settings while GhostClient is active. Reopen settings to update the sidebar.",
        default: true,
        onChange: () => changed()
    },
    hideBrandedActivities: {
        type: OptionType.BOOLEAN,
        description: "Hide outgoing activities that mention a supported client mod in their text, buttons or URLs.",
        default: true,
        onChange: () => changed()
    }
}).withPrivateSettings<{
    suspendedPlugins?: string[];
}>();

export function toggleGhostClient() {
    settings.store.active = !settings.store.active;
}

const KEY_NAMES: Record<string, string> = { arrowup: "up", arrowdown: "down", arrowleft: "left", arrowright: "right" };

/** False keeps the key from Discord. */
export function handleKeyDown(event: Equicord.KeyEvent) {
    if (event.repeat) return;
    const keys = settings.plain.keybind.toLowerCase().split("+").map((key: string) => key.trim());
    const held = { ctrl: event.ctrl, alt: event.alt, shift: event.shift, meta: event.meta };
    if (!keys.every(key => key in held ? held[key as keyof typeof held] : (KEY_NAMES[key] ?? key) === event.key)) return;
    if (Object.entries(held).some(([key, down]) => down && !keys.includes(key))) return;
    if (event.textInputFocused && !event.ctrl && !event.alt && !event.meta && !/^f\d+$/.test(event.key)) return;
    toggleGhostClient();
    return false;
}
