// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export const getUserSetting = (group, name) => ({ getSetting: () => equicord.userSettings.getSetting(group, name), updateSetting: value => equicord.userSettings.updateSetting(group, name, value), useSetting: () => equicord.userSettings.getSetting(group, name) });
export const getUserSettingLazy = getUserSetting;
