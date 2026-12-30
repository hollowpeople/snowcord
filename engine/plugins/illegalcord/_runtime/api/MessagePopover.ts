// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { iconPath } from "../icons";
import { toMessage } from "../stores";
export const addMessagePopoverButton = (id, render, icon) => equicord.ui.messagePopover.addMessagePopoverButton(id, message => {
    const button = render(toMessage(message));
    return button ? { ...button, icon: iconPath(button.icon), message: undefined, channel: undefined } : null;
}, iconPath(icon));
export const removeMessagePopoverButton = id => equicord.ui.messagePopover.removeMessagePopoverButton(id);
