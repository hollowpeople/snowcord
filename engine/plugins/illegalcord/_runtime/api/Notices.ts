// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { textFrom } from "../common";
export const showNotice = (message, buttonText, onOkClick) => equicord.notices.showNotice(textFrom(message), textFrom(buttonText), onOkClick), popNotice = () => equicord.notices.popNotice();
