// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { buttonFactory } from "../plugin";
export const ChatBarButton = "phoenix-chatbutton";
export function addChatBarButton(id, render) {
    const draw = () => { const meta = factory(); if (meta) equicord.ui.chatBox.add(id, meta); else equicord.ui.chatBox.remove(id); };
    const factory = buttonFactory(render, { isMainChat: true, isAnyChat: true, isEmpty: true, type: { analyticsName: "normal" }, channel: {} }, ChatBarButton, draw);
    draw();
}
export const removeChatBarButton = id => equicord.ui.chatBox.remove(id);
