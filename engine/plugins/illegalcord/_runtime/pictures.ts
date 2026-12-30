// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Pictures a plugin made itself, as blob: and data: addresses. Phoenix loads pictures by path, so it is handed the bytes.
const RealURL = globalThis.URL;
const blobs = new Map(), served = new Map();
let count = 0;
export class URL extends RealURL {
    static createObjectURL(blob) { const url = `blob:${++count}`; blobs.set(url, blob); return url; }
    static revokeObjectURL(url) { blobs.delete(url); served.delete(url); }
}
const toBase64 = data => { let text = ""; for (let i = 0; i < data.length; i += 8192) text += String.fromCharCode(...data.subarray(i, i + 8192)); return btoa(text); };
export function servePicture(src) {
    if (!/^(blob|data):/.test(src)) return src;
    if (served.has(src)) return served.get(src);
    const data = src[0] === "b" ? blobs.has(src) && toBase64(blobs.get(src).$bytes) : /^data:image\/(?:png|jpe?g|gif|webp);base64,(.+)$/s.exec(src)?.[1];
    let path = "";
    try { path = data ? equicord.native.registerPicture(data) : ""; } catch (err) { console.warn(err); }
    if (served.size > 500) served.clear();
    served.set(src, path);
    return path;
}
