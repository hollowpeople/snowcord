// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Illegalcord adds pages to the settings sidebar. Phoenix gives a plugin its settings, so the page opens from there, from the
// toolbox, and from the plugin's own buttons.
import { Modal, openModal, pages } from "./common";
const entries = [];
const show = entry => openModal(props => <Modal {...props} size="xl" title={entry.title}><entry.Component /></Modal>, { modalKey: `page-${entry.key}` });
const customEntries = new Proxy(entries, { set(target, key, value) { target[key] = value; if (value?.key) pages.set(value.key, () => show(value)); return true; }, deleteProperty(target, key) { const { key: page } = target[key] ?? {}; if (page) pages.delete(page); return delete target[key]; } });
/** The page the plugin added, for its own entry in the settings sidebar. */
export const addedPage = () => entries.at(-1);
export const openPage = () => entries.at(-1) && show(entries.at(-1));
export default { customEntries, customSections: [], settingsSectionMap: [], buildLayout: () => [], getInfoString: () => "", makeInfoElements: () => [], buildEntry: entry => entry };
