// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { ChannelActionCreators, MessageActions, NavigationRouter, RestAPI, showToast } from "../common";
import { ChannelStore, GuildStore, SelectedChannelStore, SelectedGuildStore, UserProfileStore } from "../stores";
export { copyWithToast, copyToClipboard } from "./clipboard";
export const getIntlMessage = key => String(key).toLowerCase().replace(/_/g, " ").replace(/^./, c => c.toUpperCase()), getIntlMessageFromHash = getIntlMessage;
export const getCurrentChannel = () => ChannelStore.getChannel(SelectedChannelStore.getChannelId()), getCurrentGuild = () => GuildStore.getGuild(SelectedGuildStore.getGuildId());
export const openPrivateChannel = id => ChannelActionCreators.openPrivateChannel(id);
export const insertTextIntoChatInputBox = text => equicord.composer.insertText(text);
export const sendMessage = (channelId, data, wait, options) => MessageActions.sendMessage(channelId, data, wait, options);
export const fetchUserProfile = async (id, options) => { const cached = UserProfileStore.getUserProfile(id); if (cached) return cached; const { body } = await RestAPI.get({ url: `/users/${id}/profile`, query: { with_mutual_guilds: true, with_mutual_friends_count: true, ...options } }); return { ...body.user_profile, ...body, userId: id }; };
export const openUserProfile = async id => { const channel = await ChannelActionCreators.getOrEnsurePrivateChannel(id).catch(() => null); if (channel) NavigationRouter.transitionTo(`/channels/@me/${channel}`); else showToast("Could not open that user", "FAILURE"); };
export const openImageModal = item => equicord.native.openExternal(typeof item === "string" ? item : item.original ?? item.url);
export const openInviteModal = async code => { await RestAPI.post({ url: `/invites/${code}`, body: {} }); };
export const Theme = { Dark: 1, Light: 2 }, getTheme = () => equicord.userSettings.get("theme") === "light" ? Theme.Light : Theme.Dark;
export const getUniqueUsername = user => user.discriminator && user.discriminator !== "0" ? user.tag : user.username, getEmojiURL = (id, animated, size) => `https://cdn.discordapp.com/emojis/${id}.${animated ? "gif" : "webp"}?size=${size}`;
