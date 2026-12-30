// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The Node modules Illegalcord's native.ts files import, for the ones that run inside the plugin: files are kept in the
// plugin's own storage, and there are no processes.

const nativeFetch = globalThis.fetch;
const encoder = new TextEncoder();
export const toBase64 = data => { let text = ""; for (let i = 0; i < data.length; i += 8192) text += String.fromCharCode(...data.subarray(i, i + 8192)); return btoa(text); };
const fromBase64 = text => Uint8Array.from(atob(text), c => c.charCodeAt(0));
const view = data => data instanceof Uint8Array ? data : data instanceof ArrayBuffer ? new Uint8Array(data) : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);

export class Buffer extends Uint8Array {
    static from(data, encoding) {
        if (typeof data !== "string") return new Buffer(view(data).slice().buffer);
        const bytes = encoding === "base64" || encoding === "base64url" ? fromBase64(data.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(data.length / 4) * 4, "=")) : encoder.encode(data);
        return new Buffer(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    }
    static alloc(size) { return new Buffer(size); }
    static byteLength(text) { return encoder.encode(text).length; }
    static concat(parts) {
        const out = new Buffer(parts.reduce((sum, part) => sum + part.length, 0));
        let at = 0;
        for (const part of parts) { out.set(part, at); at += part.length; }
        return out;
    }
    copy(target, at = 0, from = 0, to = this.length) { target.set(this.subarray(from, to), at); }
    writeUInt32BE(value, at = 0) { new DataView(this.buffer, this.byteOffset, this.byteLength).setUint32(at, value); }
    toString(encoding = "utf8") {
        if (encoding === "hex") return [...this].map(byte => byte.toString(16).padStart(2, "0")).join("");
        if (encoding === "base64") return toBase64(this);
        return encoding === "base64url" ? toBase64(this).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "") : new TextDecoder().decode(this);
    }
}

export const randomBytes = size => Buffer.from(equicord.native.randomBytes(size), "base64");
export function randomUUID() {
    const b = randomBytes(16);
    b[6] = b[6] & 15 | 64;
    b[8] = b[8] & 63 | 128;
    return b.toString("hex").replace(/^(.{8})(.{4})(.{4})(.{4})/, "$1-$2-$3-$4-");
}
export const aes = (seal, key, iv, extra, data) => fromBase64(equicord.native.aesGcm(seal, toBase64(view(key)), toBase64(view(iv)), toBase64(view(extra ?? new Uint8Array())), toBase64(view(data))));
export function createCipheriv(_algorithm, key, iv) {
    const parts = [];
    let sealed;
    return {
        update(data) { parts.push(view(data)); return Buffer.alloc(0); },
        final() { sealed = Buffer.from(aes(true, key, iv, null, Buffer.concat(parts))); return Buffer.from(sealed.subarray(0, -16)); },
        getAuthTag: () => Buffer.from(sealed.subarray(-16)),
    };
}

// ---- WebCrypto, as far as the plugins use it

export const subtle = {
    importKey: async (_format, data) => ({ $key: view(data).slice() }),
    async deriveKey({ salt, iterations }, base, { length }) { return { $key: fromBase64(await job("deriveKey", toBase64(base.$key), toBase64(view(salt)), iterations, length)) }; },
    encrypt: async ({ iv, additionalData }, key, data) => aes(true, key.$key, iv, additionalData, data).buffer,
    decrypt: async ({ iv, additionalData }, key, data) => aes(false, key.$key, iv, additionalData, data).buffer,
};

// ---- Natives that take a while

const waiting = new Map();
let listening;
/** The bundle's listeners go when the plugin stops, so each start listens again. */
export function listenForJobs() {
    listening = equicord.gateway.on("equicord:native-job", ({ id, value, error }) => {
        const wait = waiting.get(id);
        if (!wait) return;
        waiting.delete(id);
        if (error === undefined) wait.resolve(value);
        else wait.reject(new Error(error));
    });
    waiting.forEach(wait => wait.reject(new Error("The plugin was turned off")));
    waiting.clear();
}
export const job = (name, ...args) => new Promise((resolve, reject) => {
    if (!listening) listenForJobs();
    waiting.set(equicord.native[name](...args), { resolve, reject });
});

export const resolve4 = name => job("resolveVoiceHost", name);

// ---- Pictures

/** A picture as a JPEG that fills the size, or fits in it. */
export async function coverPicture(blob, width, height, quality, fit) {
    const made = await job("coverPicture", toBase64(new Uint8Array(await blob.arrayBuffer())), width, height, quality, fit);
    return { ...made, blob: new Blob([fromBase64(made.data)], { type: "image/jpeg" }) };
}

// ---- fetch with a body that can be read in parts

export async function fetch(input, init = {}) {
    const response = await (init.signal ? Promise.race([
        nativeFetch(String(input), init),
        new Promise((_, reject) => {
            const abort = () => reject(Object.assign(new Error("The request was cancelled"), { name: "AbortError" }));
            if (init.signal.aborted) abort();
            else init.signal.addEventListener("abort", abort);
        }),
    ]) : nativeFetch(String(input), init));
    if (init.redirect === "error" && response.redirected) throw new TypeError("The page moved");
    // Phoenix's response is frozen, and a proxy may not answer for a frozen object with anything else.
    const target = response;
    return new Proxy({}, {
        get(_, key) {
            if (key === "body") return { getReader() { let read = false; return { cancel: async () => { }, async read() { if (read) return { done: true }; read = true; return { done: false, value: new Uint8Array(await target.arrayBuffer()) }; } }; } };
            const value = target[key];
            return typeof value === "function" ? value.bind(target) : value;
        },
    });
}

// ---- A folder in the plugin's storage

const files = () => equicord.storage.get("files", {});
const save = change => { const all = { ...files() }; change(all); equicord.storage.set("files", all); };
const read = path => { const text = files()[path]; if (text === undefined) throw Object.assign(new Error("No such file"), { code: "ENOENT" }); return text; };
export const mkdirSync = () => { }, lstatSync = path => { const text = files()[path]; return { isDirectory: () => text === undefined, isFile: () => text !== undefined, isSymbolicLink: () => false, size: text?.length ?? 0 }; };
export const readdirSync = folder => Object.keys(files()).filter(path => path.startsWith(`${folder}/`)).map(path => ({ name: path.slice(folder.length + 1) }));
export const readFileSync = read, writeFileSync = (path, text) => save(all => { all[path] = text; });
export const join = (...parts) => parts.join("/"), normalize = path => path, sep = "/", basename = path => path.split(/[\\/]/).pop(), dirname = path => path.replace(/[\\/][^\\/]*$/, "");

// ---- Electron's side of Illegalcord

export const RendererSettings = { get plain() { return { cloud: {}, ...equicord.PlainSettings, plugins: { ...equicord.PlainSettings.plugins } }; } };
export const DATA_DIR = "data";
export const isTrustedSender = () => true;
