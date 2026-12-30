// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { textFrom } from "../common";
export const showNotification = data => equicord.notifications.show({ ...data, title: data.title ?? equicord.name, body: data.body ?? textFrom(data.richBody) });
export const openNotificationLogModal = () => equicord.notifications.openLog();
