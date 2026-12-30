// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { settingsSurface } from "../plugin";
import { createElement, usePolled } from "../react";

export const { Settings, PlainSettings, SettingsStore } = equicord;
export const migratePluginSettings = (...args) => equicord.migratePluginSettings(...args);
export const migratePluginSetting = (...args) => equicord.migratePluginSetting(...args);
export const migrateOldSettingToNewPlugin = () => { }, migrateSettingsToArrays = () => { }, migrateSettingsFromPlugin = () => { }, migrateSettingsToSettings = () => { };
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
export const useSettings = () => (usePolled(() => JSON.parse(JSON.stringify(equicord.PlainSettings.plugins?.[equicord.name] ?? {})), same), equicord.Settings);

export function definePluginSettings(def, checks) {
    const settings = {};
    const converted = Object.fromEntries(Object.entries(def).map(([key, option]) => {
        if (option.type !== "component") return [key, { ...option, ...option.onChange ? { onChange: value => option.onChange(value) } : {} }];
        const setValue = value => { settings.store[key] = value; };
        const drawn = settingsSurface(() => createElement(option.component, { setValue, option, setError() { } }));
        return [key, { type: "component", description: option.description, hidden: option.hidden, ...option.default !== undefined ? { default: option.default } : {}, render: drawn.render, onAction: drawn.onAction }];
    }));
    const real = equicord.definePluginSettings(converted, checks);
    Object.defineProperties(settings, {
        def: { value: def, enumerable: true }, store: { get: () => real.store, enumerable: true }, plain: { get: () => real.plain, enumerable: true }, pluginName: { get: () => real.pluginName, enumerable: true },
        use: { value: keys => { usePolled(() => JSON.parse(JSON.stringify(Object.fromEntries((keys ?? Object.keys(def)).map(key => [key, real.plain[key]])), (_, value) => typeof value === "bigint" ? String(value) : value)), same); return real.store; } },
        withPrivateSettings: { value: () => settings }, $real: { value: real },
    });
    return settings;
}
