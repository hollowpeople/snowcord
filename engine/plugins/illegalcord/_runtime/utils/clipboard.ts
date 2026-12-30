// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { showToast } from "../common";
export const copyToClipboard = async text => { equicord.native.copyToClipboard(String(text)); };
export const copyWithToast = async (text, message = "Copied to clipboard!") => { await copyToClipboard(text); showToast(message, "SUCCESS"); };
