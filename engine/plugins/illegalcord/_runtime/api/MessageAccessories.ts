// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { addRow, removeRow } from "../plugin";
export const addMessageAccessory = (id, render) => addRow("messageAccessories", id, render), removeMessageAccessory = id => removeRow("messageAccessories", id);
