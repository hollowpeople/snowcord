// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { buttonFactory } from "../plugin";
export const HeaderBarButton = "phoenix-headerbutton";
export const ChannelToolbarButton = "phoenix-headerbutton";
export const addHeaderBarButton = (id, render, priority) => equicord.ui.headerBar.addHeaderBarButton(id, buttonFactory(render, {}, "phoenix-headerbutton"), priority);
export const addChannelToolbarButton = (id, render, priority) => equicord.ui.headerBar.addChannelToolbarButton(id, buttonFactory(render, {}, "phoenix-headerbutton"), priority);
export const removeHeaderBarButton = id => equicord.ui.headerBar.remove(id);
export const removeChannelToolbarButton = id => equicord.ui.headerBar.remove(id);
export const _addChannelToolbarButtons = children => children;
