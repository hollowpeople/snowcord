// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

const manager = equicord.PluginManager;
export const plugins = new Proxy({}, { get: (_, name) => typeof name === "string" ? manager.plugins[name.replace(/[^A-Za-z0-9]/g, "")] : undefined, has: (_, name) => name in manager.plugins, ownKeys: () => Object.keys(manager.plugins), getOwnPropertyDescriptor: (_, name) => name in manager.plugins ? { value: manager.plugins[name], enumerable: true, configurable: true } : undefined });
const plain = name => (typeof name === "string" ? name : name.name).replace(/[^A-Za-z0-9]/g, "");
export const isPluginEnabled = name => manager.isPluginEnabled(plain(name)), isPluginRequired = name => manager.isPluginRequired(plain(name)), pluginRequiresRestart = plugin => manager.pluginRequiresRestart(plugin);
export const startPlugin = plugin => manager.startPlugin(plain(plugin)), stopPlugin = plugin => manager.stopPlugin(plain(plugin)), startDependenciesRecursive = plugin => manager.startDependenciesRecursive(plugin);
export const isSettingHidden = (...args) => manager.isSettingHidden(...args), addPatch = () => { };
