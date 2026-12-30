// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { IconUtils } from "../stores";
export const classes = (...names) => names.filter(Boolean).join(" ");
export const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
export const isObject = value => typeof value === "object" && value !== null && !Array.isArray(value), isObjectEmpty = value => { for (const key in value) if (Object.hasOwn(value, key)) return false; return true; };
export const parseUrl = text => { try { return new URL(text); } catch { return null; } };
export const identity = value => value, isPluginDev = () => false, isEquicordPluginDev = () => false, isAnyPluginDev = () => false, tryOrElse = (run, fallback) => { try { const result = run(); return result instanceof Promise ? result.catch(() => fallback) : result; } catch { return fallback; } };
export const pluralise = (n, one, many = one + "s") => n === 1 ? `${n} ${one}` : `${n} ${many}`, pluralize = pluralise;
export const interpolateIfDefined = (strings, ...args) => args.some(arg => arg == null) ? "" : String.raw({ raw: strings }, ...args);
export const removeFromArray = (list, test) => { const at = list.findIndex(test); if (at === -1) return false; list.splice(at, 1); return true; };
export const getUserAvatarUrl = (user, guildId, animate, size) => IconUtils.getUserAvatarURL(user, animate, size), checkIntersecting = () => true, isMobile = false, isTouch = false;
