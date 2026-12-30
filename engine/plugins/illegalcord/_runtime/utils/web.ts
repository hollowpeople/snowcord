// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { File } from "../dom";
export const saveFile = file => { file.arrayBuffer().then(data => equicord.files.saveBytes(file.name, new Uint8Array(data))); };
export const chooseFile = async types => { const picked = await equicord.files.pickFiles({ accept: extensions(types) }); return picked?.[0] ? new File([picked[0].bytes], picked[0].name) : null; };
const extensions = types => String(types).split(",").flatMap(type => ({ "audio/*": [".mp3", ".wav", ".ogg", ".m4a", ".flac"], "image/*": [".png", ".jpg", ".jpeg", ".gif", ".webp"], "application/json": [".json"], "text/plain": [".txt"], "text/css": [".css"] })[type.trim()] ?? (type.trim()[0] === "." ? [type.trim()] : [])).join(",") || undefined;
