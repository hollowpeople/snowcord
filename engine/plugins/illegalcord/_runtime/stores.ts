// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Discord's Flux stores and events, answered from Phoenix's gateway data. Records keep the gateway's snake_case
// fields and also answer to the camelCase names plugins use.

const { stores } = equicord;
const snake = key => key.replace(/[A-Z]/g, c => `_${c.toLowerCase()}`);
const camel = key => key.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const cdn = (path, size, animated) => `https://cdn.discordapp.com/${path}.${animated ? "gif" : "png"}?size=${size ?? 128}`;

const cache = new WeakMap();
function record(raw, extra) {
    if (!raw || typeof raw !== "object") return raw;
    const known = cache.get(raw);
    if (known) return known;
    const view = new Proxy(raw, {
        get(target, key, self) {
            if (typeof key === "symbol") return target[key];
            if (extra && key in extra) {
                const value = extra[key];
                return value.call(self, self, target);
            }
            if (key in target) return deep(target[key]);
            return deep(target[snake(key)]);
        },
        has: (target, key) => key in target || !!extra && key in extra || typeof key === "string" && snake(key) in target,
    });
    cache.set(raw, view);
    return view;
}
const deep = value => value && typeof value === "object" && !Array.isArray(value) && Object.getPrototypeOf(value) === Object.prototype ? record(value) : Array.isArray(value) && value[0] && typeof value[0] === "object" ? value.map(deep) : value;

export function camelize(value) {
    if (Array.isArray(value)) return value.map(camelize);
    if (!value || typeof value !== "object") return value;
    return Object.fromEntries(Object.entries(value).map(([key, inner]) => [camel(key), camelize(inner)]));
}

/** `camelize` for what Discord sends at the sign-in, which is megabytes: each part once it is read. */
function camelizeLater(data) {
    const made = {};
    for (const [key, value] of Object.entries(data)) {
        let done, inner;
        Object.defineProperty(made, camel(key), {
            enumerable: true, configurable: true,
            get() {
                if (!done) {
                    inner = camelize(value);
                    done = true;
                }
                return inner;
            },
            set(next) { inner = next; done = true; },
        });
    }
    return made;
}

const flags = self => Number(self.public_flags ?? self.publicFlags ?? self.flags ?? 0);
export const toUser = raw => record(raw, USER);
const USER = {
    globalName: (_, raw) => raw.global_name ?? raw.globalName ?? null,
    tag: (_, raw) => raw.discriminator && raw.discriminator !== "0" ? `${raw.username}#${raw.discriminator}` : raw.username,
    bot: (_, raw) => !!raw.bot,
    system: (_, raw) => !!raw.system,
    createdAt: (_, raw) => new Date(SnowflakeUtils.extractTimestamp(raw.id)),
    premiumType: (_, raw) => raw.premium_type ?? raw.premiumType ?? null,
    publicFlags: self => flags(self),
    getAvatarURL: (_, raw) => (guildId, size, animate) => IconUtils.getUserAvatarURL(raw, animate, size),
    getAvatarSource: (_, raw) => (guildId, size) => ({ uri: IconUtils.getUserAvatarURL(raw, false, size) }),
    hasFlag: self => flag => (flags(self) & flag) !== 0,
    isNonUserBot: (_, raw) => () => !!raw.system,
    isClyde: () => () => false,
    toString: (_, raw) => () => raw.username,
};

const CHANNEL = {
    guild_id: (_, raw) => raw.guild_id ?? raw.guildId ?? null,
    guildId: (_, raw) => raw.guild_id ?? raw.guildId ?? null,
    recipients: (_, raw) => (raw.recipient_ids ?? raw.recipients ?? []).map(entry => typeof entry === "string" ? entry : entry.id),
    rawRecipients: (_, raw) => (raw.recipients ?? []).map(entry => typeof entry === "string" ? toUser(stores.user(entry)) ?? { id: entry } : toUser(entry)),
    name: (_, raw) => raw.name ?? "",
    isPrivate: (_, raw) => () => raw.type === 1 || raw.type === 3,
    isDM: (_, raw) => () => raw.type === 1,
    isGroupDM: (_, raw) => () => raw.type === 3,
    isMultiUserDM: (_, raw) => () => raw.type === 3,
    isThread: (_, raw) => () => raw.type >= 10 && raw.type <= 12,
    isVocal: (_, raw) => () => raw.type === 2 || raw.type === 13,
    isGuildVoice: (_, raw) => () => raw.type === 2,
    isGuildStageVoice: (_, raw) => () => raw.type === 13,
    isGuildVocal: (_, raw) => () => raw.type === 2 || raw.type === 13,
    isCategory: (_, raw) => () => raw.type === 4,
    isForumPost: () => () => false,
    getGuildId: (_, raw) => () => raw.guild_id ?? null,
    getRecipientId: self => () => self.recipients[0],
};
export const toChannel = raw => record(raw, CHANNEL);

const GUILD = {
    ownerId: (_, raw) => raw.owner_id ?? raw.properties?.owner_id,
    name: (_, raw) => raw.name ?? raw.properties?.name ?? "",
    icon: (_, raw) => raw.icon ?? raw.properties?.icon ?? null,
    banner: (_, raw) => raw.banner ?? raw.properties?.banner ?? null,
    splash: (_, raw) => raw.splash ?? raw.properties?.splash ?? null,
    description: (_, raw) => raw.description ?? raw.properties?.description ?? null,
    vanityURLCode: (_, raw) => raw.vanity_url_code ?? raw.properties?.vanity_url_code ?? null,
    premiumTier: (_, raw) => raw.premium_tier ?? raw.properties?.premium_tier ?? 0,
    premiumSubscriberCount: (_, raw) => raw.premium_subscription_count ?? 0,
    features: (_, raw) => new Set(raw.features ?? raw.properties?.features ?? []),
    joinedAt: (_, raw) => raw.joined_at ? new Date(raw.joined_at) : new Date(0),
    getIconURL: (_, raw) => size => IconUtils.getGuildIconURL({ id: raw.id, icon: raw.icon ?? raw.properties?.icon, size }),
};
export const toGuild = raw => record(raw, GUILD);

const MESSAGE = {
    author: (_, raw) => toUser(raw.author) ?? { id: "", username: "" },
    timestamp: (_, raw) => new Date(raw.timestamp ?? 0),
    editedTimestamp: (_, raw) => raw.edited_timestamp ? new Date(raw.edited_timestamp) : null,
    content: (_, raw) => raw.content ?? "",
    attachments: (_, raw) => raw.attachments ?? [],
    embeds: (_, raw) => raw.embeds ?? [],
    stickerItems: (_, raw) => raw.sticker_items ?? [],
    mentions: (_, raw) => raw.mentions ?? [],
    getChannelId: (_, raw) => () => raw.channel_id,
};
export const toMessage = raw => record(raw, MESSAGE);
export const toVoice = raw => record(raw, {
    selfStream: (_, raw) => !!raw.self_stream, selfVideo: (_, raw) => !!raw.self_video, selfMute: (_, raw) => !!raw.self_mute, selfDeaf: (_, raw) => !!raw.self_deaf,
    mute: (_, raw) => !!raw.mute, deaf: (_, raw) => !!raw.deaf, isVoiceMuted: (_, raw) => () => !!(raw.self_mute || raw.mute), isVoiceDeafened: (_, raw) => () => !!(raw.self_deaf || raw.deaf),
});
const toMember = raw => record(raw, {
    nick: (_, raw) => raw.nick ?? null, roles: (_, raw) => raw.roles ?? [], userId: (_, raw) => raw.user?.id ?? raw.user_id,
    joinedAt: (_, raw) => raw.joined_at, communicationDisabledUntil: (_, raw) => raw.communication_disabled_until ?? null, premiumSince: (_, raw) => raw.premium_since ?? null,
    avatar: (_, raw) => raw.avatar ?? null,
});

export const SnowflakeUtils = {
    extractTimestamp: id => Number((BigInt(id || 0) >> 22n) + 1420070400000n),
    fromTimestamp: time => String(BigInt(Math.max(0, Math.floor(time) - 1420070400000)) << 22n),
    age: id => Date.now() - SnowflakeUtils.extractTimestamp(id),
    compare: (a, b) => a === b ? 0 : BigInt(a) > BigInt(b) ? 1 : -1,
    isProbablyAValidSnowflake: id => /^\d{17,20}$/.test(id),
};

export const IconUtils = {
    getDefaultAvatarURL: id => `https://cdn.discordapp.com/embed/avatars/${Number((BigInt(id || 0) >> 22n) % 6n)}.png`,
    getUserAvatarURL: (user, animate, size) => user?.avatar ? cdn(`avatars/${user.id}/${user.avatar}`, size, animate && user.avatar.startsWith("a_")) : IconUtils.getDefaultAvatarURL(user?.id),
    getGuildIconURL: ({ id, icon, size, canAnimate }) => icon ? cdn(`icons/${id}/${icon}`, size, canAnimate && icon.startsWith("a_")) : undefined,
    getGuildBannerURL: (guild, animate) => guild?.banner ? cdn(`banners/${guild.id}/${guild.banner}`, 512, animate && guild.banner.startsWith("a_")) : undefined,
    getGuildSplashURL: ({ id, splash, size }) => splash ? cdn(`splashes/${id}/${splash}`, size ?? 512) : undefined,
    getUserBannerURL: ({ id, banner, size, canAnimate }) => banner ? cdn(`banners/${id}/${banner}`, size ?? 512, canAnimate && banner.startsWith("a_")) : undefined,
    getEmojiURL: ({ id, animated, size }) => cdn(`emojis/${id}`, size ?? 48, animated),
    getChannelIconURL: ({ id, icon, size }) => icon ? cdn(`channel-icons/${id}/${icon}`, size) : undefined,
    getGuildMemberAvatarURLSimple: ({ guildId, userId, avatar, size }) => cdn(`guilds/${guildId}/users/${userId}/avatars/${avatar}`, size),
    getApplicationIconURL: ({ id, icon, size }) => icon ? cdn(`app-icons/${id}/${icon}`, size) : undefined,
};

// Change listeners of every store run when the gateway sends anything the store could hold.
function store(name, events, methods) {
    const listeners = new Set();
    let unsubscribe = null;
    const base = {
        getName: () => name,
        addChangeListener(listener) {
            listeners.add(listener);
            unsubscribe ??= events.map(event => equicord.gateway.on(event, () => listeners.forEach(call => { try { call(); } catch (err) { console.error(err); } })));
        },
        removeChangeListener(listener) {
            listeners.delete(listener);
            if (!listeners.size) {
                unsubscribe?.forEach(stop => stop());
                unsubscribe = null;
            }
        },
        emitChange: () => listeners.forEach(call => call()),
        initialize() { }, addReactChangeListener(listener) { base.addChangeListener(listener); }, removeReactChangeListener(listener) { base.removeChangeListener(listener); },
    };
    return Object.defineProperties(base, Object.getOwnPropertyDescriptors(methods));
}

const me = () => stores.me()?.id;
const activities = id => id === me() ? stores.status()?.activities ?? [] : stores.presence(id)?.activities ?? [];
const members = new Map();
const membersOf = guildId => {
    const seen = new Map((stores.guildField(guildId, "members") ?? []).map(member => [member.user?.id ?? member.user_id, member]));
    members.get(guildId)?.forEach((member, id) => seen.set(id, member));
    return seen;
};
export function noteMembers(guildId, list) {
    if (!members.has(guildId)) members.set(guildId, new Map());
    for (const member of list) if (member?.user?.id) members.get(guildId).set(member.user.id, member);
}

export const UserStore = store("UserStore", ["USER_UPDATE", "PRESENCE_UPDATE"], {
    getCurrentUser: () => toUser(stores.me()),
    getUser: id => toUser(stores.user(id)),
    getUsers: () => Object.fromEntries([...stores.friends().map(friend => friend.user ?? friend), ...[...members.values()].flatMap(list => [...list.values()].map(member => member.user))].filter(user => user?.id).map(user => [user.id, toUser(user)])),
    findByTag: () => undefined, filter: () => [], isLoaded: () => true, isGuestFeatureEnabled: () => false,
});
export const GuildStore = store("GuildStore", ["GUILD_CREATE", "GUILD_UPDATE", "GUILD_DELETE"], {
    getGuild: id => id ? toGuild(stores.guild(id)) : undefined,
    getGuilds: () => Object.fromEntries(stores.guilds().map(guild => [guild.id, toGuild(guild)])),
    getGuildsArray: () => stores.guilds().map(toGuild),
    getGuildIds: () => stores.guildIds(),
    getGuildCount: () => stores.guildIds().length,
});
export const ChannelStore = store("ChannelStore", ["CHANNEL_CREATE", "CHANNEL_UPDATE", "CHANNEL_DELETE"], {
    getChannel: id => id ? toChannel(stores.channel(id)) : undefined,
    hasChannel: id => !!stores.channel(id),
    getBasicChannel: id => toChannel(stores.channel(id)),
    getChannelIds: guildId => stores.channels(guildId ?? undefined).map(channel => channel.id),
    getMutableGuildChannelsForGuild: guildId => Object.fromEntries(stores.channels(guildId).map(channel => [channel.id, toChannel(channel)])),
    getMutablePrivateChannels: () => Object.fromEntries(privates().map(channel => [channel.id, toChannel(channel)])),
    getSortedPrivateChannels: () => privates().sort((a, b) => Number(BigInt(b.last_message_id ?? 0) - BigInt(a.last_message_id ?? 0))).map(toChannel),
    getDMFromUserId: userId => privates().find(channel => channel.type === 1 && toChannel(channel).recipients[0] === userId)?.id,
    getDMUserIds: () => privates().filter(channel => channel.type === 1).map(channel => toChannel(channel).recipients[0]),
});
const privates = () => stores.channels().filter(channel => channel.type === 1 || channel.type === 3);
export const GuildChannelStore = store("GuildChannelStore", ["CHANNEL_CREATE", "CHANNEL_UPDATE", "CHANNEL_DELETE"], {
    getChannels: guildId => {
        const all = stores.channels(guildId).map((channel, i) => ({ channel: toChannel(channel), comparator: channel.position ?? i }));
        return { id: guildId, SELECTABLE: all.filter(({ channel }) => ![2, 4, 13].includes(channel.type)), VOCAL: all.filter(({ channel }) => channel.type === 2 || channel.type === 13), 4: all.filter(({ channel }) => channel.type === 4), count: all.length };
    },
    getDefaultChannel: guildId => toChannel(stores.channels(guildId).find(channel => channel.type === 0)),
});
export const SelectedChannelStore = store("SelectedChannelStore", ["equicord:channel-select", "VOICE_STATE_UPDATE"], {
    getChannelId: () => stores.activeChannelId(),
    getCurrentlySelectedChannelId: () => stores.activeChannelId(),
    getVoiceChannelId: () => stores.voiceState(me())?.channel_id ?? null,
    getLastSelectedChannelId: () => stores.activeChannelId(),
});
export const SelectedGuildStore = store("SelectedGuildStore", ["equicord:channel-select"], {
    getGuildId: () => stores.channel(stores.activeChannelId())?.guild_id ?? null,
    getLastSelectedGuildId: () => stores.channel(stores.activeChannelId())?.guild_id ?? null,
});
export const RelationshipStore = store("RelationshipStore", ["RELATIONSHIP_ADD", "RELATIONSHIP_REMOVE", "RELATIONSHIP_UPDATE"], {
    isFriend: id => stores.relationship(id)?.type === 1,
    isBlocked: id => stores.relationship(id)?.type === 2,
    isIgnored: id => !!stores.relationship(id)?.user_ignored,
    isBlockedOrIgnored: id => stores.relationship(id)?.type === 2 || !!stores.relationship(id)?.user_ignored,
    getRelationshipType: id => stores.relationship(id)?.type ?? 0,
    getNickname: id => stores.relationship(id)?.nickname ?? null,
    getSince: id => stores.relationship(id)?.since ?? null,
    getFriendIDs: () => stores.friends().map(friend => friend.id ?? friend.user?.id),
    getFriendCount: () => stores.friends().length,
    getMutableRelationships: () => new Map([...stores.friends().map(entry => [entry.id ?? entry.user?.id, 1]), ...stores.blocked().map(entry => [entry.id ?? entry.user?.id, 2])]),
    getRelationships: () => Object.fromEntries([...stores.friends().map(entry => [entry.id ?? entry.user?.id, 1]), ...stores.blocked().map(entry => [entry.id ?? entry.user?.id, 2])]),
    getPendingCount: () => 0,
});
export const VoiceStateStore = store("VoiceStateStore", ["VOICE_STATE_UPDATE"], {
    getVoiceStateForUser: id => toVoice(stores.voiceState(id)),
    getVoiceStatesForChannel: id => Object.fromEntries((id ? stores.voiceChannelUsers(id) : []).map(state => [state.user_id, toVoice(state)])),
    getVoiceStateForChannel: (channelId, userId = me()) => toVoice(stores.voiceChannelUsers(channelId).find(state => state.user_id === userId)),
    getVoiceStates: guildId => Object.fromEntries(stores.channels(guildId).filter(channel => channel.type === 2 || channel.type === 13).flatMap(channel => stores.voiceChannelUsers(channel.id)).map(state => [state.user_id, toVoice(state)])),
    getVoiceState: (_, id) => toVoice(stores.voiceState(id)),
    isInChannel: (channelId, userId = me()) => stores.voiceState(userId)?.channel_id === channelId,
    isCurrentClientInVoiceChannel: () => !!stores.voiceState(me())?.channel_id,
    getAllVoiceStates: () => Object.fromEntries(stores.guildIds().map(id => [id, VoiceStateStore.getVoiceStates(id)])),
});
export const PresenceStore = store("PresenceStore", ["PRESENCE_UPDATE"], {
    getStatus: id => id === me() ? stores.status()?.status ?? "offline" : stores.presence(id)?.status ?? "offline",
    getActivities: id => camelizeActivities(activities(id)),
    getPrimaryActivity: id => camelizeActivities(activities(id))[0] ?? null,
    getClientStatus: id => stores.presence(id)?.client_status,
    findActivity: (id, test) => camelizeActivities(activities(id)).find(test),
    getState: () => ({
        clientStatuses: Object.fromEntries([me(), ...stores.friends().map(friend => friend.id ?? friend.user?.id)].map(id => [id, stores.presence(id)?.client_status ?? {}])),
        statuses: Object.fromEntries(stores.friends().map(friend => friend.id ?? friend.user?.id).map(id => [id, stores.presence(id)?.status ?? "offline"])),
        activities: {}, presencesForGuilds: {},
    }),
    isMobileOnline: id => stores.presence(id)?.client_status?.mobile === "online",
});
const camelizeActivities = list => list.map(activity => ({ ...activity, ...camelize(activity) }));
export const MessageStore = store("MessageStore", ["MESSAGE_CREATE", "MESSAGE_UPDATE", "MESSAGE_DELETE", "equicord:messages-loaded"], {
    getMessage: (channelId, id) => toMessage(stores.message(channelId, id)),
    getMessages: channelId => {
        const list = stores.messages(channelId).map(toMessage);
        return { _array: list, toArray: () => list, last: () => list.at(-1), first: () => list[0], forEach: call => list.forEach(call), map: call => list.map(call), some: call => list.some(call), filter: call => list.filter(call), length: list.length, hasMoreAfter: false, ready: true };
    },
    getLastMessage: channelId => toMessage(stores.messages(channelId).at(-1)),
    hasPresent: () => true, isReady: () => true,
});
export const GuildMemberStore = store("GuildMemberStore", ["GUILD_MEMBER_ADD", "GUILD_MEMBER_UPDATE", "GUILD_MEMBER_REMOVE", "GUILD_MEMBERS_CHUNK"], {
    getMember: (guildId, userId) => toMember(membersOf(guildId).get(userId)),
    getMembers: guildId => [...membersOf(guildId).values()].map(toMember),
    getMemberIds: guildId => [...membersOf(guildId).keys()],
    isMember: (guildId, userId) => membersOf(guildId).has(userId),
    isGuestOrLurker: () => false, isCurrentUserGuest: () => false,
    getNick: (guildId, userId) => membersOf(guildId).get(userId)?.nick ?? null,
    getSelfMember: guildId => toMember(membersOf(guildId).get(me())),
    getMemberRoleWithPendingUpdates: (guildId, userId) => membersOf(guildId).get(userId)?.roles ?? [],
});
const roles = guildId => (stores.guildField(guildId, "roles") ?? []).map(role => record(role, {
    colorString: (_, raw) => raw.color ? `#${raw.color.toString(16).padStart(6, "0")}` : undefined,
    permissions: (_, raw) => BigInt(raw.permissions ?? 0),
}));
export const GuildRoleStore = store("GuildRoleStore", ["GUILD_ROLE_CREATE", "GUILD_ROLE_UPDATE", "GUILD_ROLE_DELETE"], {
    getRole: (guildId, id) => roles(guildId).find(role => role.id === id),
    getRoles: guildId => Object.fromEntries(roles(guildId).map(role => [role.id, role])),
    getRolesSnapshot: guildId => Object.fromEntries(roles(guildId).map(role => [role.id, role])),
    getSortedRoles: guildId => roles(guildId).sort((a, b) => b.position - a.position),
});
export const GuildMemberCountStore = store("GuildMemberCountStore", ["GUILD_CREATE", "GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"], {
    getMemberCount: id => stores.guildField(id, "member_count") ?? stores.guildField(id, "approximate_member_count") ?? null,
    getMemberCounts: () => Object.fromEntries(stores.guildIds().map(id => [id, stores.guildField(id, "member_count")])),
    getOnlineCount: id => stores.guildField(id, "approximate_presence_count") ?? null,
});
function permissions(channelOrGuild) {
    const guildId = channelOrGuild?.guild_id ?? channelOrGuild?.id;
    if (stores.guildField(guildId, "id") === undefined) return ~0n;
    if (stores.guildField(guildId, "owner_id") === me()) return ~0n;
    const own = new Set([guildId, ...membersOf(guildId).get(me())?.roles ?? []]);
    let bits = (stores.guildField(guildId, "roles") ?? []).filter(role => own.has(role.id)).reduce((sum, role) => sum | BigInt(role.permissions ?? 0), 0n);
    if (bits & 8n) return ~0n;
    const overwrites = channelOrGuild.permission_overwrites ?? [];
    const apply = list => { for (const entry of list) bits = bits & ~BigInt(entry.deny ?? 0) | BigInt(entry.allow ?? 0); };
    apply(overwrites.filter(entry => entry.id === guildId));
    apply(overwrites.filter(entry => entry.id !== guildId && own.has(entry.id)));
    apply(overwrites.filter(entry => entry.id === me()));
    return bits;
}
export const PermissionStore = store("PermissionStore", ["GUILD_ROLE_UPDATE", "CHANNEL_UPDATE"], {
    can: (bit, where) => (permissions(where) & BigInt(bit)) === BigInt(bit),
    canBasicChannel: (bit, where) => (permissions(where) & BigInt(bit)) === BigInt(bit),
    getGuildPermissions: guild => permissions(guild), getChannelPermissions: channel => permissions(channel),
    canManageUser: () => false, canAccessGuildSettings: guild => (permissions(guild) & 32n) !== 0n,
});
let asked;
const profileOf = (id, guildId) => {
    // A profile whose badges are asked for before it has loaded.
    const found = stores.profile(id, guildId) ?? (asked === id ? {} : undefined);
    if (!found) return null;
    const profile = found.user_profile ?? {};
    return {
        ...camelize(profile), userId: id, bio: profile.bio ?? "", pronouns: profile.pronouns ?? "", badges: found.badges ?? [], banner: profile.banner, accentColor: profile.accent_color, themeColors: profile.theme_colors,
        connectedAccounts: camelize(found.connected_accounts ?? []), premiumType: found.premium_type, premiumSince: found.premium_since ? new Date(found.premium_since) : null, premiumGuildSince: found.premium_guild_since ? new Date(found.premium_guild_since) : null,
        mutualGuilds: found.mutual_guilds, mutualFriends: found.mutual_friends, mutualFriendsCount: found.mutual_friends_count, legacyUsername: found.legacy_username, fetchStartedAt: Date.now(),
    };
};
/** The badges a plugin that replaced getUserProfile adds to someone's own. */
export function patchedProfile(userId, id) {
    const own = new Set((stores.profile(userId)?.badges ?? []).map(badge => badge.id));
    asked = userId;
    try {
        return (UserProfileStore.getUserProfile(userId)?.badges ?? []).filter(badge => !own.has(badge.id)).map(badge => ({
            id: `${id}-${badge.id}`, description: badge.description, link: badge.link, iconSrc: badge.iconSrc ?? (/^https?:/.test(badge.icon) ? badge.icon : `https://cdn.discordapp.com/badge-icons/${badge.icon}.png`),
        }));
    } finally { asked = undefined; }
}
export const UserProfileStore = store("UserProfileStore", ["USER_UPDATE"], {
    getUserProfile: id => profileOf(id),
    getGuildMemberProfile: (id, guildId) => camelize(stores.profile(id, guildId)?.guild_member_profile ?? null),
    getMutualFriends: id => stores.profile(id)?.mutual_friends?.map((user, i) => ({ key: user.id, user: toUser(user), status: PresenceStore.getStatus(user.id), index: i })),
    getMutualFriendsCount: id => stores.profile(id)?.mutual_friends_count ?? stores.profile(id)?.mutual_friends?.length,
    getMutualGuilds: id => stores.profile(id)?.mutual_guilds?.map(entry => ({ guild: GuildStore.getGuild(entry.id), nick: entry.nick })),
    isFetchingProfile: () => false,
});
export const StreamerModeStore = store("StreamerModeStore", ["equicord:streamer-mode"], {
    get enabled() { return equicord.native.streamerMode?.() === true; },
    get hidePersonalInformation() { return StreamerModeStore.enabled; },
    get hideInstantInvites() { return StreamerModeStore.enabled; },
    get disableSounds() { return StreamerModeStore.enabled; },
    get disableNotifications() { return StreamerModeStore.enabled; },
});
const mute = () => equicord.native.selfVoiceState?.();
export const MediaEngineStore = store("MediaEngineStore", ["VOICE_STATE_UPDATE"], {
    isSelfMute: () => !!(mute()?.mute || mute()?.deaf), isSelfDeaf: () => !!mute()?.deaf, isMute: () => !!(mute()?.mute || stores.voiceState(me())?.mute), isDeaf: () => !!(mute()?.deaf || stores.voiceState(me())?.deaf),
    isServerMute: () => !!stores.voiceState(me())?.mute, isServerDeaf: () => !!stores.voiceState(me())?.deaf, isSelfMutedTemporarily: () => false, isLocalMute: () => false,
    isEnabled: () => mute() != null, isVideoEnabled: () => !!equicord.native.selfVideo?.(), getMode: () => "VOICE_ACTIVITY", getOutputVolume: () => 100, getInputVolume: () => 100, getLocalVolume: () => 100,
    getMediaEngine: () => ({ connections: new Set(), on() { }, off() { }, once() { }, emitter: { on() { }, off() { }, addListener() { }, removeListener() { } }, enabled: true }),
    getInputDevices: () => ({}), getOutputDevices: () => ({}), getInputDeviceId: () => "default", getOutputDeviceId: () => "default", getState: () => ({ settingsByContext: { default: {} } }), getGoLiveSource: () => null,
});
const streamKey = (state, id) => state.guild_id ? `guild:${state.guild_id}:${state.channel_id}:${id}` : `call:${state.channel_id}:${id}`;
const streamOf = id => {
    const state = stores.voiceState(id);
    return state?.self_stream && state.channel_id ? { streamType: state.guild_id ? "guild" : "call", guildId: state.guild_id ?? null, channelId: state.channel_id, ownerId: id, state: "ACTIVE", streamKey: streamKey(state, id) } : null;
};
export const ApplicationStreamingStore = store("ApplicationStreamingStore", ["VOICE_STATE_UPDATE", "STREAM_CREATE", "STREAM_UPDATE", "STREAM_DELETE"], {
    getCurrentUserActiveStream: () => streamOf(me()),
    getStreamForUser: id => streamOf(id), getAnyStreamForUser: id => streamOf(id), getActiveStreamForUser: id => streamOf(id),
    getActiveStreamForStreamKey: key => streamOf(key?.split(":").at(-1)),
    getAllActiveStreams: () => [streamOf(me())].filter(Boolean), getAllApplicationStreams: () => [streamOf(me())].filter(Boolean),
    getViewerIds: () => [...viewers], getStreamerActiveStreamMetadata: () => null, getState: () => ({}), isSelfStreamHidden: () => false,
});
let viewers = [];
export const RTCConnectionStore = store("RTCConnectionStore", ["VOICE_STATE_UPDATE", "VOICE_SERVER_UPDATE"], {
    isConnected: () => !!stores.voiceState(me())?.channel_id, isDisconnected: () => !stores.voiceState(me())?.channel_id,
    getChannelId: () => stores.voiceState(me())?.channel_id ?? null, getGuildId: () => stores.voiceState(me())?.guild_id ?? null,
    getState: () => stores.voiceState(me())?.channel_id ? "RTC_CONNECTED" : "DISCONNECTED", getHostname: () => voiceHost, getLastPing: () => undefined, getAveragePing: () => undefined, getQuality: () => "unknown",
    getRTCConnection: () => null,
});
let voiceHost = null;
export const ChannelRTCStore = store("ChannelRTCStore", ["VOICE_STATE_UPDATE"], { getParticipants: () => [], getFilteredParticipants: () => [], getStreamParticipants: () => [], getParticipant: () => null, getSelectedParticipant: () => null, getSelectedParticipantId: () => null, getMode: () => "voice" });
export const AuthenticationStore = store("AuthenticationStore", [], { getId: () => me(), isAuthenticated: () => !!me() });
/** Read when first asked for. Every plugin here would otherwise read all that Discord sends at the sign-in, for this alone. */
const guildSettings = {
    known: new Map(), read: false,
    get(id) {
        if (!this.read) {
            this.read = true;
            noteGuildSettings(stores.guildSettings());
        }
        return this.known.get(id);
    },
};
const noteGuildSettings = entries => entries.forEach(entry => { if (entry?.guild_id) guildSettings.known.set(entry.guild_id, { ...guildSettings.known.get(entry.guild_id), ...entry }); });
const channelSettings = (guildId, id) => guildSettings.get(guildId)?.channel_overrides?.find?.(entry => entry.channel_id === id);
export const UserGuildSettingsStore = store("UserGuildSettingsStore", ["USER_GUILD_SETTINGS_UPDATE"], {
    isSuppressEveryoneEnabled: id => guildSettings.get(id)?.suppress_everyone === true, isSuppressRolesEnabled: id => guildSettings.get(id)?.suppress_roles === true,
    isMuted: id => guildSettings.get(id)?.muted === true, isChannelMuted: (guildId, id) => channelSettings(guildId, id)?.muted === true,
    isGuildOrCategoryOrChannelMuted: (guildId, id) => UserGuildSettingsStore.isMuted(guildId) || UserGuildSettingsStore.isChannelMuted(guildId, id) || UserGuildSettingsStore.isChannelMuted(guildId, stores.channel(id)?.parent_id),
    getMessageNotifications: id => guildSettings.get(id)?.message_notifications ?? stores.guildField(id, "default_message_notifications") ?? 0,
});
export async function updateGuildNotificationSettings(guildId, body) {
    try {
        const { body: saved } = await equicord.RestAPI.patch({ url: `/users/@me/guilds/${guildId}/settings`, body });
        noteGuildSettings([{ ...body, ...saved, guild_id: guildId }]);
    } catch {
        equicord.native.showToast?.("Discord did not take the notification settings", "danger");
    }
}
const folders = () => (equicord.userSettings.getSetting("guildFolders", "folders") ?? []).map(folder => ({ folderId: folder.id?.value == null ? undefined : String(folder.id.value), folderName: folder.name?.value, folderColor: folder.color?.value, guildIds: folder.guildIds ?? [] }));
export const SortedGuildStore = store("SortedGuildStore", [], {
    getGuildFolders: folders, getGuildFolderById: id => folders().find(folder => folder.folderId === String(id)), getFlattenedGuildIds: () => folders().flatMap(folder => folder.guildIds),
});
export const IncomingCallStore = store("IncomingCallStore", ["CALL_CREATE", "CALL_UPDATE", "CALL_DELETE"], { hasIncomingCalls: () => ringing.size > 0, getIncomingCalls: () => [...ringing].map(id => ({ channel: ChannelStore.getChannel(id) })), getIncomingCallChannelIds: () => ringing });
const ringing = new Set();
const ring = data => data.ringing?.includes(me()) ? ringing.add(data.channel_id) : ringing.delete(data.channel_id);
export const EmojiStore = store("EmojiStore", ["GUILD_EMOJIS_UPDATE"], {
    getGuilds: () => Object.fromEntries(stores.guilds().map(guild => [guild.id, { id: guild.id, emojis: (guild.emojis ?? []).map(emoji => ({ ...emoji, guildId: guild.id })) }])),
    getGuildEmoji: id => stores.guildField(id, "emojis") ?? [], getCustomEmojiById: id => stores.guilds().flatMap(guild => guild.emojis ?? []).find(emoji => emoji.id === id),
});
export const RawGuildEmojiStore = store("RawGuildEmojiStore", [], { getGuildEmojis: id => stores.guildField(id, "emojis") ?? [] });
export const StickersStore = store("StickersStore", [], { getStickersByGuildId: id => stores.guildField(id, "stickers") ?? [], getAllGuildStickers: () => new Map(stores.guilds().map(guild => [guild.id, guild.stickers ?? []])) });
export const LocaleStore = store("LocaleStore", [], { locale: "en-US" });
export const WindowStore = store("WindowStore", [], { isFocused: () => stores.windowFocused() });
export const TypingStore = store("TypingStore", ["TYPING_START"], { getTypingUsers: channelId => (watchTyping(), Object.fromEntries([...typing.get(channelId) ?? []].map(([id, at]) => [id, at]))), isTyping: (channelId, id) => (watchTyping(), !!typing.get(channelId)?.has(id)) });
const typing = new Map();
export const SpotifyStore = store("SpotifyStore", ["PRESENCE_UPDATE"], { getTrack: () => null, getActivity: () => null, getActiveSocketAndDevice: () => null, track: null, isPlaying: false, device: null, position: 0, setPlaying() { }, prev() { equicord.native.controlSpotify?.("previous"); }, next() { equicord.native.controlSpotify?.("next"); } });
export const ExpressionPickerStore = { closeExpressionPicker() { }, openExpressionPicker() { }, toggleExpressionPicker() { } };
export const InviteStore = store("InviteStore", [], { getInvite: () => undefined, getInvites: () => ({}), getInviteKeyForGuildId: () => undefined });
export const GuildProfileStore = store("GuildProfileStore", [], { getProfile: () => undefined, getGuildProfile: () => undefined });
export const ReadStateStore = store("ReadStateStore", ["MESSAGE_ACK", "MESSAGE_CREATE"], { hasUnread: id => stores.unreadChannels().some(entry => entry.channel_id === id), getMentionCount: () => 0, getUnreadCount: () => 0 });

const named = { SortedGuildStore, UserStore, GuildStore, ChannelStore, GuildChannelStore, SelectedChannelStore, SelectedGuildStore, RelationshipStore, VoiceStateStore, PresenceStore, MessageStore, GuildMemberStore, GuildRoleStore, GuildMemberCountStore, PermissionStore, UserProfileStore, StreamerModeStore, MediaEngineStore, ApplicationStreamingStore, RTCConnectionStore, ChannelRTCStore, AuthenticationStore, UserGuildSettingsStore, IncomingCallStore, EmojiStore, RawGuildEmojiStore, StickersStore, LocaleStore, WindowStore, TypingStore, SpotifyStore, InviteStore, GuildProfileStore, ReadStateStore };
const blank = {};
export const findStore = name => named[name] ?? (blank[name] ??= new Proxy(store(name, [], {}), { get: (target, key) => key in target ? target[key] : () => undefined }));

// Flux events made from gateway events: [gateway event, what the plugin gets or null].
const channelBefore = new Map();
const TRANSLATED = {
    VOICE_STATE_UPDATES: ["VOICE_STATE_UPDATE", data => {
        const old = channelBefore.get(data.user_id) ?? null;
        if (data.channel_id) channelBefore.set(data.user_id, data.channel_id);
        else channelBefore.delete(data.user_id);
        return { voiceStates: [{ ...data, ...camelize({ ...data, member: undefined }), member: data.member, channelId: data.channel_id ?? undefined, oldChannelId: old ?? undefined }] };
    }],
    VOICE_CHANNEL_SELECT: ["VOICE_STATE_UPDATE", data => {
        if (data.user_id !== me() || ownChannel === (data.channel_id ?? null)) return null;
        const currentVoiceChannelId = ownChannel;
        ownChannel = data.channel_id ?? null;
        return { channelId: ownChannel, guildId: data.guild_id ?? null, currentVoiceChannelId };
    }],
    RTC_CONNECTION_STATE: ["VOICE_STATE_UPDATE", data => data.user_id === me() ? { state: data.channel_id ? "RTC_CONNECTED" : "RTC_DISCONNECTED", channelId: data.channel_id, guildId: data.guild_id, context: "default", hostname: voiceHost } : null],
    MESSAGE_CREATE: ["MESSAGE_CREATE", data => ({ channelId: data.channel_id, guildId: data.guild_id, message: toMessage(data), optimistic: false, isPushNotification: false })],
    MESSAGE_UPDATE: ["MESSAGE_UPDATE", data => ({ guildId: data.guild_id, message: toMessage(data) })],
    CHANNEL_SELECT: ["equicord:channel-select", data => ({ channelId: data.channelId, guildId: data.guildId, messageId: null })],
    CONNECTION_OPEN: ["READY", camelizeLater],
    POST_CONNECTION_OPEN: ["READY", () => ({}), true],
    CURRENT_USER_UPDATE: ["USER_UPDATE", data => ({ user: toUser(data) })],
    PRESENCE_UPDATES: ["PRESENCE_UPDATE", data => ({ updates: [{ ...data, guildId: data.guild_id, clientStatus: data.client_status, activities: data.activities ?? [] }] })],
    CHANNEL_CREATE: ["CHANNEL_CREATE", data => ({ channel: toChannel(data) })],
    CHANNEL_DELETE: ["CHANNEL_DELETE", data => ({ channel: toChannel(data) })],
    CHANNEL_UPDATES: ["CHANNEL_UPDATE", data => ({ channels: [toChannel(data)] })],
    THREAD_CREATE: ["THREAD_CREATE", data => ({ channel: toChannel(data) })],
    THREAD_UPDATE: ["THREAD_UPDATE", data => ({ channel: toChannel(data) })],
    THREAD_DELETE: ["THREAD_DELETE", data => ({ channel: toChannel(data) })],
    GUILD_CREATE: ["GUILD_CREATE", data => ({ guild: toGuild(data) })],
    GUILD_UPDATE: ["GUILD_UPDATE", data => ({ guild: toGuild(data) })],
    GUILD_DELETE: ["GUILD_DELETE", data => ({ guild: { id: data.id, unavailable: data.unavailable } })],
    STREAMER_MODE_UPDATE: ["equicord:streamer-mode", data => ({ key: "enabled", value: data.enabled })],
    SPEAKING: ["equicord:speaking", data => ({ ...data, context: "default" })],
    STREAM_STOP: ["STREAM_DELETE", data => ({ streamKey: data.stream_key })],
    GUILD_MEMBERS_CHUNK_BATCH: ["GUILD_MEMBERS_CHUNK", data => ({ chunks: [{ guildId: data.guild_id, members: data.members, notFound: data.not_found, nonce: data.nonce }] })],
    AUDIO_TOGGLE_SELF_MUTE: ["VOICE_STATE_UPDATE", data => muteChange(data)],
    AUDIO_SET_SELF_MUTE: ["VOICE_STATE_UPDATE", data => muteChange(data)],
};
let ownChannel = null;
let ownMute;
function muteChange(data) {
    if (data.user_id !== me() || ownMute === data.self_mute) return null;
    ownMute = data.self_mute;
    return { context: "default", mute: data.self_mute };
}

const subscriptions = new Map();
const deliver = (event, data) => {
    for (const interceptor of FluxDispatcher._interceptors) if (interceptor(data)) return;
    for (const callback of [...subscriptions.get(event)?.callbacks ?? []]) {
        try {
            const result = callback(data);
            result?.catch?.(err => console.error(err));
        } catch (err) { console.error(err); }
    }
};
export const FluxDispatcher = {
    _interceptors: [],
    addInterceptor(interceptor) { FluxDispatcher._interceptors.push(interceptor); },
    subscribe(event, callback) {
        let entry = subscriptions.get(event);
        if (!entry) {
            const [source, translate, bare] = TRANSLATED[event] ?? [event, camelize];
            if (event === "VOICE_CHANNEL_SELECT") ownChannel = stores.voiceState(me())?.channel_id ?? null;
            entry = {
                callbacks: new Set(),
                stop: equicord.gateway.on(source, bare ? () => deliver(event, { type: event }) : data => {
                    const made = translate(data);
                    if (!made) return;
                    if (!("type" in made)) made.type = event;
                    deliver(event, made);
                }),
            };
            subscriptions.set(event, entry);
        }
        entry.callbacks.add(callback);
    },
    unsubscribe(event, callback) {
        const entry = subscriptions.get(event);
        entry?.callbacks.delete(callback);
        if (entry && !entry.callbacks.size) {
            entry.stop();
            subscriptions.delete(event);
        }
    },
    async dispatch(action) {
        if (action.type === "AUDIO_TOGGLE_SELF_MUTE") equicord.native.toggleSelfMute?.();
        else if (action.type === "AUDIO_TOGGLE_SELF_DEAF") equicord.native.toggleSelfDeaf?.();
        else if (action.type === "LOCAL_ACTIVITY_UPDATE") equicord.native.setLocalActivity?.(action.socketId ?? equicord.name, action.activity ?? null);
        else if (action.type === "TYPING_START") equicord.gateway.dispatch("TYPING_START", { channel_id: action.channelId, user_id: action.userId, timestamp: Math.floor(Date.now() / 1000) });
        else if (action.type === "MESSAGE_DELETE") equicord.gateway.dispatch("MESSAGE_DELETE", { id: action.id, channel_id: action.channelId, guild_id: action.guildId });
        deliver(action.type, action);
    },
    wait: callback => setTimeout(callback, 0),
    isDispatching: () => false,
};

/** What the stores need from the gateway. Stopping a plugin drops its listeners, so every start adds them. */
export function listenForStores() {
    equicord.gateway.on("READY", () => {
        guildSettings.known.clear();
        guildSettings.read = false;
    });
    equicord.gateway.on("USER_GUILD_SETTINGS_UPDATE", data => noteGuildSettings([data]));
    equicord.gateway.on("STREAM_UPDATE", data => { if (data.viewer_ids) viewers = data.viewer_ids; });
    equicord.gateway.on("STREAM_CREATE", data => { viewers = data.viewer_ids ?? []; });
    equicord.gateway.on("VOICE_SERVER_UPDATE", data => { voiceHost = data.endpoint ?? null; });
    equicord.gateway.on("CALL_CREATE", ring);
    equicord.gateway.on("CALL_UPDATE", ring);
    equicord.gateway.on("CALL_DELETE", data => { ringing.delete(data.channel_id); });
    equicord.gateway.on("GUILD_MEMBERS_CHUNK", data => noteMembers(data.guild_id, data.members ?? []));
    watchingTyping = false;
}
let watchingTyping = true;
/** Someone types all the time, so this listens from the first question on. */
function watchTyping() {
    if (watchingTyping) return;
    watchingTyping = true;
    equicord.gateway.on("TYPING_START", data => {
        if (!typing.has(data.channel_id)) typing.set(data.channel_id, new Map());
        const list = typing.get(data.channel_id);
        clearTimeout(list.get(data.user_id));
        list.set(data.user_id, setTimeout(() => list.delete(data.user_id), 10000));
    });
}
