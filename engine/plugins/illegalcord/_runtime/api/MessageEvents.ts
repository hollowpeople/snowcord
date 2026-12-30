// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

const undo = new Map();
const add = method => listener => { undo.set(listener, equicord.messages?.[method]?.(listener)); return listener; };
export const addMessagePreSendListener = add("onBeforeSend"), addMessagePreEditListener = add("onBeforeEdit"), addMessageClickListener = add("onClick");
export const removeMessagePreSendListener = listener => undo.get(listener)?.(), removeMessagePreEditListener = removeMessagePreSendListener, removeMessageClickListener = removeMessagePreSendListener;
