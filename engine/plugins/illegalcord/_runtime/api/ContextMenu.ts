// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { wrapMenuPatch } from "../plugin";
const { contextMenus } = equicord.ui;
const wrapped = new Map();
export const findGroupChildrenByChildId = (id, children, substring) => contextMenus.findGroupChildrenByChildId(id, children, substring);
export function addContextMenuPatch(navId, patch) {
    if (!wrapped.has(patch)) wrapped.set(patch, wrapMenuPatch(patch));
    contextMenus.addPatch(navId, wrapped.get(patch));
}
export const removeContextMenuPatch = (navId, patch) => wrapped.has(patch) && contextMenus.removePatch(navId, wrapped.get(patch));
export function addGlobalContextMenuPatch(patch) {
    if (!wrapped.has(patch)) wrapped.set(patch, (navId, children, context) => wrapMenuPatch((rows, props) => patch(navId, rows, props))(children, context));
    contextMenus.addGlobalPatch(wrapped.get(patch));
}
export const removeGlobalContextMenuPatch = patch => wrapped.has(patch) && contextMenus.removeGlobalPatch(wrapped.get(patch));
