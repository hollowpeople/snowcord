/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/*
 * ServerBadges — a Vencord userplugin
 *
 * Makes a server you OWN read as Verified and/or a Discord Partner, using
 * Discord's OWN native rendering — not a fake overlay icon.
 *
 * How it works:
 *   - It injects the "VERIFIED" / "PARTNERED" strings into the guild's client
 *     -side `features` set (GuildStore) AND into GuildProfileStore's separate
 *     per-guild `features` array. Discord's own code then draws the real badge in
 *     the header, the server-icon hover tooltip, the server-profile card and the
 *     invite embed — correct position, tooltip and styling.
 *   - For Partnered servers it injects the real "Partnered Server Owner" badge
 *     object into your profile's `badges` array, positioned right after Nitro to
 *     match Discord's native badge order.
 *
 * Everything is client-side and cosmetic — it only changes what YOU see on YOUR
 * client, and nothing is ever sent to Discord's servers.
 *
 * Because these are the real native badges, there are deliberately NO size /
 * icon / position options — it looks exactly like Discord's own.
 */

import { definePluginSettings } from "@api/Settings";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { OptionType } from "@utils/types";
import type { Guild, GuildFeatures } from "@vencord/discord-types";
import { GuildStore, React, showToast, UserStore } from "@webpack/common";


type Override = "none" | "verified" | "partner" | "both";

const FEATURES_FOR: Record<Exclude<Override, "none">, GuildFeatures[]> = {
    verified: ["VERIFIED"],
    partner: ["PARTNERED"],
    both: ["VERIFIED", "PARTNERED"]
};

// The real Discord "Partnered Server Owner" profile badge object. Discord builds
// the icon URL from the `icon` hash, so this is the genuine badge; injecting it
// into the profile's own `badges` array lets us place it in its exact native slot.
const PARTNER_BADGE = {
    id: "partner",
    description: "Partnered Server Owner",
    icon: "3f9748e53446a137a052f3454e2de41e",
    link: "https://discord.com/partners"
} as const;

// ─── Owned-servers settings panel ────────────────────────────────────────────

const OVERRIDE_OPTIONS: { value: Override; label: string; }[] = [
    { value: "none", label: "None" },
    { value: "verified", label: "Verified" },
    { value: "partner", label: "Discord Partner" },
    { value: "both", label: "Verified & Partnered" }
];

function OwnedServersSetting() {
    const me = UserStore.getCurrentUser();
    const [, forceUpdate] = React.useReducer((x: number) => x + 1, 0);

    const guilds = Object.values(GuildStore.getGuilds() as Record<string, any>)
        .filter(g => g?.ownerId === me?.id);

    function setOverride(id: string, value: Override) {
        const next: Record<string, Override> = { ...(settings.store.overrides ?? {}) };
        if (value === "none") delete next[id];
        else next[id] = value;
        settings.store.overrides = next;
        forceUpdate();
        // Phoenix reads it when Discord sends the server.
        showToast("Restart Discord to see the server's new badge.");
    }

    if (!guilds.length)
        return <div style={{ color: "var(--text-muted)", padding: "8px 0" }}>You don't own any servers.</div>;

    return (
        <div style={{ display: "flex", flexDirection: "column", gap: 6, marginTop: 8 }}>
            <div style={{ color: "var(--header-secondary)", fontWeight: 600, fontSize: 12, textTransform: "uppercase" }}>
                Your servers
            </div>
            {guilds.map(g => {
                const current: Override = (settings.store.overrides ?? {})[g.id] ?? "none";
                return (
                    <div
                        key={g.id}
                        style={{
                            display: "flex",
                            alignItems: "center",
                            justifyContent: "space-between",
                            gap: 8,
                            padding: "6px 8px",
                            background: "var(--background-secondary)",
                            borderRadius: 6
                        }}
                    >
                        <div style={{ minWidth: 0 }}>
                            <div style={{ color: "var(--text-normal)", fontWeight: 500, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                                {g.name}
                            </div>
                            <div style={{ color: "var(--text-muted)", fontSize: 11 }}>{g.id}</div>
                        </div>
                        <select
                            value={current}
                            onChange={e => setOverride(g.id, e.currentTarget.value as Override)}
                            style={{
                                background: "var(--input-background)",
                                color: "var(--text-normal)",
                                border: "1px solid var(--border-subtle, transparent)",
                                borderRadius: 4,
                                padding: "4px 6px",
                                flex: "0 0 auto"
                            }}
                        >
                            {OVERRIDE_OPTIONS.map(o => (
                                <option key={o.value} value={o.value}>{o.label}</option>
                            ))}
                        </select>
                    </div>
                );
            })}
        </div>
    );
}

// ─── Settings ─────────────────────────────────────────────────────────────────

const settings = definePluginSettings({
    overrides: {
        type: OptionType.CUSTOM,
        description: "Badge overrides for servers you own.",
        default: {} as Record<string, Override>
    },
    manageServers: {
        type: OptionType.COMPONENT,
        component: OwnedServersSetting
    },
    profileBadge: {
        type: OptionType.BOOLEAN,
        description: "Also give your profile the native 'Partnered Server Owner' badge when you own a Partnered server",
        default: true
    }
});

// ─── Native-data injection ────────────────────────────────────────────────────

function ownedOverriddenGuilds() {
    const me = UserStore.getCurrentUser();
    const guilds = GuildStore.getGuilds();
    const overrides = settings.store.overrides ?? {};

    const result: { guild: Guild; features: GuildFeatures[]; }[] = [];
    for (const [id, ov] of Object.entries(overrides)) {
        if (ov === "none") continue;
        const guild = guilds[id];
        if (!guild || guild.ownerId !== me?.id) continue;
        result.push({ guild, features: FEATURES_FOR[ov] });
    }
    return result;
}

function ownsPartneredServer() {
    return ownedOverriddenGuilds().some(({ features }) => features.includes("PARTNERED"));
}

// Add feature strings to an object's plain-array `features`, replacing the array
// (rather than mutating) in case it's frozen.
function addArrayFeatures(obj: any, features: string[]) {
    if (!obj || !Array.isArray(obj.features)) return;
    const missing = features.filter(f => !obj.features.includes(f));
    if (missing.length) {
        try { obj.features = [...obj.features, ...missing]; } catch { /* not writable */ }
    }
}

/** Puts the features into a server as the gateway sends it, which is where Phoenix takes them from. */
function applyToGuild(guild: any, ownerId = guild?.properties?.owner_id ?? guild?.owner_id) {
    const override = guild && settings.store.overrides?.[guild.id];
    if (!override || override === "none" || ownerId !== UserStore.getCurrentUser()?.id && ownerId !== readyId) return false;
    for (const data of [guild, guild.properties]) addArrayFeatures(data, FEATURES_FOR[override]);
    return true;
}
let readyId: string | undefined;

// ─── Lifecycle ────────────────────────────────────────────────────────────────

export default definePlugin({
    name: "ServerBadges",
    description: "Make servers you own read as natively Verified/Partnered (real header + tooltip badges), plus the real Partnered Server Owner badge on your profile.",
    authors: [EquicordDevs.tomfront],
    settings,

    phoenix: {
        gatewayBefore: {
            READY(data: any) {
                readyId = data?.user?.id;
                if (Array.isArray(data?.guilds) && data.guilds.map((guild: any) => applyToGuild(guild)).some(Boolean)) return data;
            },
            GUILD_CREATE(data: any) { if (applyToGuild(data)) return data; },
            GUILD_UPDATE(data: any) { if (applyToGuild(data)) return data; }
        },
        userProfileBadges: [{
            id: PARTNER_BADGE.id,
            description: PARTNER_BADGE.description,
            iconSrc: `https://cdn.discordapp.com/badge-icons/${PARTNER_BADGE.icon}.png`,
            link: PARTNER_BADGE.link,
            shouldShow: ({ userId }: { userId: string; }) => userId === UserStore.getCurrentUser()?.id && settings.store.profileBadge && ownsPartneredServer()
        }]
    }
});
