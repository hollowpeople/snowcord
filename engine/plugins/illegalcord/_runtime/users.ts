// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/** Gateway hooks that change someone's user and member data before Phoenix reads it, wherever an event carries them. */
export function userHooks(changeUser, changeMember = () => false) {
    const member = (id, value) => !!value && [changeUser(value.user), changeMember(id ?? value.user?.id, value)].some(Boolean);
    const list = (values, change) => Array.isArray(values) && values.map(change).some(Boolean);
    const own = data => member(data?.user_id, data?.member);
    const message = data => !!data && [
        changeUser(data.author), !!data.member && changeMember(data.author?.id, data.member), list(data.mentions, changeUser),
        !!data.referenced_message && message(data.referenced_message),
    ].some(Boolean);
    const guild = data => list(data?.members, value => member(undefined, value));
    const hooks = {
        READY: data => [changeUser(data.user), list(data.users, changeUser), list(data.guilds, guild), list(data.private_channels, channel => list(channel?.recipients, changeUser)),
            list(data.merged_members, members => list(members, value => member(value?.user_id, value)))].some(Boolean),
        USER_UPDATE: changeUser, GUILD_CREATE: guild, GUILD_MEMBERS_CHUNK: guild, MESSAGE_CREATE: message, MESSAGE_UPDATE: message,
        GUILD_MEMBER_UPDATE: data => member(undefined, data), GUILD_MEMBER_ADD: data => member(undefined, data), TYPING_START: own, VOICE_STATE_UPDATE: own, MESSAGE_REACTION_ADD: own,
    };
    return Object.fromEntries(Object.entries(hooks).map(([event, change]) => [event, data => data && change(data) ? data : undefined]));
}

/**
 * `userHooks` for the own user, with a `replay` that sends the real data through the hooks again, so a change shows at
 * once instead of after the next sign-in. What was real is kept from before the hooks changed it.
 */
export function selfHooks(changeUser, changeMember) {
    let user, members = new Map();
    const copy = value => JSON.parse(JSON.stringify(value));
    const mine = id => !!id && id === (user?.id ?? equicord.stores.me()?.id);
    const keepMember = (guildId, value) => { if (guildId && value) members.set(guildId, copy(value)); };
    const hooks = userHooks(changeUser, changeMember);
    const before = {
        READY(data) {
            user = data.user && copy(data.user);
            members = new Map();
            data.guilds?.forEach((guild, i) => keepMember(guild?.id, data.merged_members?.[i]?.find(member => mine(member?.user_id))));
        },
        USER_UPDATE(data) { if (mine(data.id)) user = copy(data); },
        GUILD_MEMBER_UPDATE(data) { if (mine(data.user?.id)) keepMember(data.guild_id, data); },
    };
    for (const [event, keep] of Object.entries(before)) {
        const change = hooks[event];
        hooks[event] = data => { if (data) keep(data); return change(data); };
    }
    return {
        hooks,
        start() {
            // Turned on after the sign-in: nothing has been changed yet, so what Phoenix has is real.
            const me = equicord.stores.me();
            if (user || !me) return;
            user = copy(me);
            for (const guild of equicord.stores.guilds()) keepMember(guild.id, guild.members?.find(member => mine(member.user_id ?? member.user?.id)));
        },
        replay() {
            if (!user) return;
            try { equicord.gateway.dispatch("USER_UPDATE", copy(user)); } catch { return; } // Not signed in yet: READY brings it.
            // Only servers where a nickname covers the name have to hear of it. The engine takes 64 at once.
            [...members].filter(([, member]) => member.nick).slice(0, 40).forEach(([guild_id, member]) => equicord.gateway.dispatch("GUILD_MEMBER_UPDATE", { ...copy(member), guild_id, user: copy(user) }));
        },
    };
}
