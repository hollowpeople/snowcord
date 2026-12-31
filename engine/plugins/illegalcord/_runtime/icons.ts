// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Vencord takes icons as components. Phoenix takes a path, so the drawing is registered as one.

import { Surface } from "./nodes";
import { createElement, isValidElement } from "./react";

const paths = new Map();
const ids = new WeakMap();
let lastId = 0;
const idOf = value => {
    if (!ids.has(value)) ids.set(value, ++lastId);
    return ids.get(value);
};
/** An icon written as JSX is a new element on every draw, so it goes by what it says. */
function keyOf(icon) {
    if (!isValidElement(icon)) return icon;
    try {
        return JSON.stringify(icon, (_, value) => typeof value === "function" ? `\0${idOf(value)}` : typeof value === "symbol" ? `\0${String(value)}` : value);
    } catch { return icon; }
}

export function iconPath(icon) {
    if (icon == null || icon === false) return undefined;
    if (typeof icon === "string") return icon;
    const key = keyOf(icon);
    if (paths.has(key)) return paths.get(key);
    const surface = new Surface(isValidElement(icon) ? icon : createElement(icon, { width: 24, height: 24, className: "" }), () => { });
    let found;
    const find = node => {
        if (!node || found) return;
        if (node.type === "vector") found = node;
        else node.children?.forEach(find);
    };
    try { find(surface.render()); } catch (err) { console.error(err); } finally { surface.close(); }
    const path = found && equicord.native.registerIcon?.(found.body, found.viewBox) || undefined;
    if (paths.size >= 500) paths.delete(paths.keys().next().value);
    paths.set(key, path);
    return path;
}
