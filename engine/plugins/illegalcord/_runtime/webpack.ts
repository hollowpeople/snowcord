// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { copyToClipboard } from "./utils/clipboard";
import * as common from "./common";
import { findStore, updateGuildNotificationSettings, UserProfileStore } from "./stores";
const nothing = new Proxy(function () { }, { get: (_, key) => key === Symbol.toPrimitive ? () => "" : typeof key === "symbol" || key === "then" ? undefined : nothing, apply: () => undefined });
const modules = [{ updateGuildNotificationSettings }, common.ChannelActions, common.VoiceActions, common.MessageActions, common.ChannelActionCreators, common.IconUtils, common.RestAPI, { requestMembers: (guild, query = "", limit = 0) => request([guild].flat(), { query, limit }), requestMembersById: (guild, ids) => request([guild].flat(), { user_ids: [ids].flat() }) }, { redeemGiftCode: async ({ code, options }) => (await common.RestAPI.post({ url: `/entitlements/gift-codes/${code}/redeem`, body: { channel_id: options?.channelId } })).body }, { getRoleIconURL: ({ id, icon, unicodeEmoji }, size) => icon ? `https://cdn.discordapp.com/role-icons/${id}/${icon}.webp?size=${size ?? 24}` : undefined }];
const request = (ids, rest) => ids.forEach(guild_id => equicord.gateway.send(8, { guild_id, presences: true, ...rest }));
export const findByProps = (...props) => [...modules, UserProfileStore].find(module => props.every(prop => prop in module)) ?? nothing, findByPropsLazy = findByProps;
export const findStoreLazy = findStore, find = () => null, findLazy = () => nothing, findAll = () => [], findByCode = () => nothing, findByCodeLazy = () => nothing, findComponentByCode = () => () => null, findComponentByCodeLazy = () => props => common.React.createElement("button", { onClick: props.onClick, disabled: props.disabled, className: "vc-btn-base vc-btn-secondary vc-btn-small" }, props.children ?? props.tooltipText), findExportedComponentLazy = () => () => null, findComponentLazy = () => () => null;
export const findCssClassesLazy = (...names) => Object.fromEntries(names.map(name => [name, name])), findModuleId = () => null, extractAndLoadChunksLazy = () => async () => true, extractAndLoadChunks = async () => true, waitFor = () => { }, waitForStore = () => { }, onceReady = Promise.resolve(), mapMangledModuleLazy = () => nothing, mapMangledModule = () => nothing, DefaultExtractAndLoadChunksRegex = /./, wreq = nothing, cache = {}, filters = { byProps: () => () => false, byCode: () => () => false, byStoreName: () => () => false, componentByCode: () => () => false }, proxyLazyWebpack = make => make();
export { common as Common, copyToClipboard };
export const Vencord = { Webpack: { findByProps, findStore, Common: common } };
