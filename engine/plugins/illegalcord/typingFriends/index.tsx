/*
 * Vencord, a modification for Discord's desktop app
 * Copyright (c) 2023 Vendicated and contributors
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

import { definePluginSettings } from "@api/Settings";
import { Devs } from "@utils/constants";
import definePlugin, { OptionType } from "@utils/types";
import { ChannelStore, FluxDispatcher, GuildStore, RelationshipStore } from "@webpack/common";


const TYPING_GUILDS = new Map<string, Set<string>>();
const TYPING_USERS = new Map<string, string>();
const TYPING_LOCATIONS = new Map<string, string | null>();
const TIMERS = new Map<string, number>();

interface TypingEvent {
    userId: string;
    channelId: string;
}

function cleanupTyping(gid: string | null, userId: string): void {
    const previousGuildId = gid ?? TYPING_LOCATIONS.get(userId) ?? null;

    TYPING_USERS.delete(String(userId));
    TYPING_LOCATIONS.delete(String(userId));
    TIMERS.delete(userId);

    equicord.memberListDecorators.refresh(String(userId));
    if (!previousGuildId) return;

    const set = TYPING_GUILDS.get(previousGuildId);
    set?.delete(String(userId));
    if (set?.size === 0) TYPING_GUILDS.delete(previousGuildId);
}

function onTypingStart(e: TypingEvent) {
    if (!RelationshipStore.isFriend(e.userId)) return;

    const channel = ChannelStore.getChannel(e.channelId);
    if (!channel) return;

    const previousGuildId = TYPING_LOCATIONS.get(e.userId) ?? null;
    if (previousGuildId && previousGuildId !== channel.guild_id) {
        const previousSet = TYPING_GUILDS.get(previousGuildId);
        previousSet?.delete(String(e.userId));
        if (previousSet?.size === 0) TYPING_GUILDS.delete(previousGuildId);
    }

    if (!channel.guild_id) {
        TYPING_USERS.set(String(e.userId), "DMs");
        TYPING_LOCATIONS.set(String(e.userId), null);

        equicord.memberListDecorators.refresh();

        clearTimeout(TIMERS.get(e.userId));
        TIMERS.set(
            e.userId,
            window.setTimeout(() => cleanupTyping(null, e.userId), settings.store.typingTimeout)
        );

        return;
    }

    const gid = channel.guild_id;
    const guild = GuildStore.getGuild(gid);
    if (guild) TYPING_USERS.set(String(e.userId), guild.name);
    TYPING_LOCATIONS.set(String(e.userId), gid);

    if (!TYPING_GUILDS.has(gid)) TYPING_GUILDS.set(gid, new Set());
    TYPING_GUILDS.get(gid)!.add(String(e.userId));
    equicord.memberListDecorators.refresh();

    clearTimeout(TIMERS.get(e.userId));

    TIMERS.set(
        e.userId,
        window.setTimeout(() => cleanupTyping(gid, e.userId), settings.store.typingTimeout)
    );
}

function onTypingStop(e: TypingEvent) {
    const timer = TIMERS.get(e.userId);
    if (!timer) return;

    clearTimeout(timer);
    TIMERS.delete(e.userId);

    const channel = ChannelStore.getChannel(e.channelId);
    cleanupTyping(channel?.guild_id ?? null, e.userId);
}

const settings = definePluginSettings({
    showFriendsSection: {
        type: OptionType.BOOLEAN,
        default: true,
        description: "Show where friends are typing next to their names in the member list and DMs",
    },
    typingTimeout: {
        type: OptionType.NUMBER,
        default: 9000,
        description: "Time (ms) before typing indicator clears",
    },
});

export default definePlugin({
    name: "TypingFriends",
    description: "See which of your friends are typing anywhere",
    authors: [Devs.Xylen],
    tags: ["Friends", "Notifications"],
    settings: settings,

    phoenix: {
        // Phoenix's friends page and server icons have no place for plugins, the names in member lists and DMs do.
        renderMemberListDecorator({ user }: { user?: { id: string; }; }) {
            const where = settings.store.showFriendsSection && user && TYPING_USERS.get(user.id);
            return where ? { text: "Typing in " + where, tooltip: "Typing in " + where } : null;
        }
    },

    start() {


        FluxDispatcher.subscribe("TYPING_START", onTypingStart);
        FluxDispatcher.subscribe("TYPING_STOP", onTypingStop);
    },

    stop() {

        FluxDispatcher.unsubscribe("TYPING_START", onTypingStart);
        FluxDispatcher.unsubscribe("TYPING_STOP", onTypingStop);

        for (const timer of TIMERS.values()) clearTimeout(timer);

        TYPING_GUILDS.clear();
        TYPING_USERS.clear();
        TYPING_LOCATIONS.clear();

        TIMERS.clear();

        equicord.memberListDecorators.refresh();
    }
});
