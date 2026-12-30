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
export function iconPath(icon) {
    if (icon == null || icon === false) return undefined;
    if (typeof icon === "string") return icon;
    if (paths.has(icon)) return paths.get(icon);
    const surface = new Surface(isValidElement(icon) ? icon : createElement(icon, { width: 24, height: 24, className: "" }), () => { });
    let found;
    const find = node => {
        if (!node || found) return;
        if (node.type === "vector") found = node;
        else node.children?.forEach(find);
    };
    try { find(surface.render()); } catch (err) { console.error(err); } finally { surface.close(); }
    const path = found && equicord.native.registerIcon?.(found.body, found.viewBox) || undefined;
    paths.set(icon, path);
    return path;
}
