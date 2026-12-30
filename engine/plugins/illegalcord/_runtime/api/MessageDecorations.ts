// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { addRow, removeRow } from "../plugin";
export const addMessageDecoration = (id, render) => addRow("messageDecorations", id, render), removeMessageDecoration = id => removeRow("messageDecorations", id);
