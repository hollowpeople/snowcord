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
