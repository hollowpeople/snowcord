// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The browser globals plugins touch. Phoenix has no page, so what only makes sense in one does nothing.

import { registerCss, toggleCss } from "./css";
import { fetch, subtle } from "./node";

const start = Date.now();
export const performance = { now: () => Date.now() - start, timeOrigin: start, mark() { }, measure() { }, getEntriesByType: () => [] };
export const requestAnimationFrame = call => setTimeout(() => call(performance.now()), 16), cancelAnimationFrame = id => clearTimeout(id);
export const queueMicrotask = call => { Promise.resolve().then(call); };
export const structuredClone = value => value === undefined ? undefined : value instanceof Map ? new Map(value) : value instanceof Set ? new Set(value) : ArrayBuffer.isView(value) ? value.slice() : JSON.parse(JSON.stringify(value));
export const localStorage = { getItem: key => equicord.storage.get(`ls:${key}`, null), setItem: (key, value) => equicord.storage.set(`ls:${key}`, String(value)), removeItem: key => equicord.storage.delete(`ls:${key}`), clear() { }, length: 0, key: () => null }, sessionStorage = localStorage;
const events = () => {
    const listeners = new Map();
    return {
        addEventListener(type, call) { if (!listeners.has(type)) listeners.set(type, new Set()); listeners.get(type).add(call); listen(type); },
        removeEventListener(type, call) { listeners.get(type)?.delete(call); },
        dispatchEvent(event) { [...listeners.get(event.type) ?? []].forEach(call => typeof call === "function" ? call(event) : call.handleEvent?.(event)); return true; },
    };
};
const listening = new Set();
const KEYS = { keydown: "equicord:keydown", keyup: "equicord:keyup" };
let watching;
function watchFocus() {
    let hidden = document.hidden;
    clearInterval(watching);
    watching = setInterval(() => {
        if (hidden === document.hidden) return;
        hidden = document.hidden;
        document.dispatchEvent({ type: "visibilitychange" });
    }, 1000);
}
function listen(type) {
    if (type === "visibilitychange") return watchFocus();
    if (!KEYS[type] || listening.has(type)) return;
    listening.add(type);
    equicord.gateway.on(KEYS[type], data => {
        const event = { type, ...data, key: data.key, code: data.code, ctrlKey: data.ctrl, shiftKey: data.shift, altKey: data.alt, metaKey: data.meta, target: { tagName: "BODY", matches: () => false, closest: () => null }, preventDefault() { }, stopPropagation() { }, stopImmediatePropagation() { } };
        document.dispatchEvent(event);
        window.dispatchEvent(event);
    });
}
/** What an <input type="file"> does when it is clicked. */
export async function pickInto(input) {
    const picked = await equicord.files.pickFiles({ accept: String(input.accept ?? "").split(",").flatMap(type => TYPES[type.trim()] ?? (type.trim()[0] === "." ? [type.trim()] : [])).join(",") || undefined, multiple: !!input.multiple });
    return picked?.length ? picked.map(file => new File([file.bytes], file.name, { type: MIME[file.name.split(".").pop().toLowerCase()] ?? "" })) : null;
}
const TYPES = { "image/*": [".png", ".jpg", ".jpeg", ".gif", ".webp"], "image/png": [".png"], "image/jpeg": [".jpg", ".jpeg"], "image/webp": [".webp"], "image/gif": [".gif"], "audio/*": [".mp3", ".wav", ".ogg", ".m4a", ".flac"], "application/json": [".json"], "text/plain": [".txt"] };
const MIME = { png: "image/png", jpg: "image/jpeg", jpeg: "image/jpeg", gif: "image/gif", webp: "image/webp", mp3: "audio/mpeg", wav: "audio/wav", ogg: "audio/ogg", json: "application/json", txt: "text/plain" };
function element(tag) {
    const node = {
        tagName: tag.toUpperCase(), nodeType: 1, id: "", className: "", textContent: "", innerHTML: "", children: [], childNodes: [], dataset: {}, attributes: {}, isConnected: false, parentElement: null,
        style: { setProperty(name, value) { this[name] = value; }, removeProperty(name) { delete this[name]; }, getPropertyValue(name) { return this[name] ?? ""; } },
        classList: { add() { }, remove() { }, toggle() { }, contains: () => false }, ...events(),
        append(...nodes) { nodes.forEach(child => node.appendChild(child)); }, appendChild(child) { node.children.push(child); attach(child); return child; }, prepend(...nodes) { node.append(...nodes); }, insertBefore(child) { return node.appendChild(child); },
        remove() { detach(node); }, removeChild(child) { detach(child); return child; }, replaceChildren() { node.children.length = 0; }, setAttribute(name, value) { node.attributes[name] = value; if (name === "id") node.id = value; }, getAttribute: name => node.attributes[name] ?? null, removeAttribute(name) { delete node.attributes[name]; }, hasAttribute: name => name in node.attributes,
        querySelector: () => null, querySelectorAll: () => [], closest: () => null, matches: () => false, contains: () => false, focus() { }, blur() { }, async click() {
            if (node.type !== "file") return;
            const files = await pickInto(node);
            if (files) { node.files = files; node.onchange?.({ target: node, currentTarget: node }); }
        }, play: async () => { }, pause() { }, load() { }, getContext: () => null, getBoundingClientRect: () => ({ x: 0, y: 0, width: 0, height: 0, top: 0, left: 0, right: 0, bottom: 0 }),
    };
    return node;
}
let sheets = 0;
function attach(node) {
    if (node?.tagName !== "STYLE") return;
    node.$sheet ??= `dom-${++sheets}`;
    registerCss(node.$sheet, node.textContent);
}
const detach = node => { if (node?.$sheet) toggleCss(node.$sheet, false); };
export const document = {
    ...events(), body: element("body"), head: element("head"), documentElement: element("html"), readyState: "complete", activeElement: null, title: "Discord",
    get hidden() { return !equicord.stores.windowFocused(); }, get visibilityState() { return document.hidden ? "hidden" : "visible"; }, hasFocus: () => equicord.stores.windowFocused(), createElement: element, createElementNS: (_, tag) => element(tag), createTextNode: text => ({ textContent: text }), createDocumentFragment: () => element("fragment"), getElementById: () => null, querySelector: () => null, querySelectorAll: () => [], getElementsByClassName: () => [], getElementsByTagName: () => [], execCommand: () => false,
};
export const navigator = { userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Discord Phoenix", appVersion: "5.0", platform: "Win32", language: "en-US", languages: ["en-US"], hardwareConcurrency: 4, onLine: true, clipboard: { writeText: async text => { equicord.native.copyToClipboard(text); }, readText: async () => equicord.native.readClipboard() }, mediaDevices: undefined, getGamepads: () => [] };
export const location = { href: "https://discord.com/channels/@me", origin: "https://discord.com", hostname: "discord.com", host: "discord.com", protocol: "https:", pathname: "/channels/@me", reload: () => equicord.native.relaunch?.() };
const random = size => Uint8Array.from(atob(equicord.native.randomBytes(size)), c => c.charCodeAt(0));
export const crypto = {
    subtle,
    getRandomValues(view) { new Uint8Array(view.buffer, view.byteOffset, view.byteLength).set(random(view.byteLength)); return view; },
    randomUUID() { const b = random(16); b[6] = b[6] & 15 | 64; b[8] = b[8] & 63 | 128; const hex = [...b].map(n => n.toString(16).padStart(2, "0")).join(""); return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`; },
};
export class Blob {
    constructor(parts = [], { type = "" } = {}) {
        const chunks = parts.map(part => typeof part === "string" ? new TextEncoder().encode(part) : part instanceof Blob ? part.$bytes : part instanceof ArrayBuffer ? new Uint8Array(part) : new Uint8Array(part.buffer, part.byteOffset, part.byteLength));
        this.$bytes = new Uint8Array(chunks.reduce((sum, chunk) => sum + chunk.length, 0));
        let at = 0;
        for (const chunk of chunks) { this.$bytes.set(chunk, at); at += chunk.length; }
        this.type = type;
    }
    get size() { return this.$bytes.length; }
    async arrayBuffer() { return this.$bytes.slice().buffer; }
    async text() { return new TextDecoder().decode(this.$bytes); }
    slice(from, to, type) { return new Blob([this.$bytes.slice(from, to)], { type }); }
}
export class File extends Blob { constructor(parts, name, options) { super(parts, options); this.name = name; this.lastModified = options?.lastModified ?? Date.now(); } }
/** Phoenix's requests carry only JSON. */
export class FormData { constructor() { throw new Error("Phoenix can't upload files from plugins"); } }
export class FileReader {
    #read(blob, make) { blob.arrayBuffer().then(data => { this.result = make(new Uint8Array(data)); this.onload?.({ target: this }); this.onloadend?.({ target: this }); }, error => { this.error = error; this.onerror?.({ target: this }); }); }
    readAsText(blob) { this.#read(blob, data => new TextDecoder().decode(data)); }
    readAsArrayBuffer(blob) { this.#read(blob, data => data.buffer); }
    readAsDataURL(blob) { this.#read(blob, data => { let text = ""; for (let i = 0; i < data.length; i += 8192) text += String.fromCharCode(...data.subarray(i, i + 8192)); return `data:${blob.type || "application/octet-stream"};base64,${btoa(text)}`; }); }
}
export class AbortController { signal = { aborted: false, reason: undefined, ...events(), throwIfAborted() { if (this.aborted) throw this.reason; } }; abort(reason = new Error("Aborted")) { if (this.signal.aborted) return; this.signal.aborted = true; this.signal.reason = reason; this.signal.onabort?.({ type: "abort" }); this.signal.dispatchEvent({ type: "abort" }); } }
export const AbortSignal = { timeout: ms => { const controller = new AbortController(); setTimeout(() => controller.abort(new Error("Timed out")), ms); return controller.signal; } };
export class MutationObserver { observe() { } disconnect() { } takeRecords() { return []; } }
export const ResizeObserver = MutationObserver, IntersectionObserver = MutationObserver;
export class PerformanceObserver extends MutationObserver { static supportedEntryTypes = []; }
export class CustomEvent { constructor(type, init) { this.type = type; this.detail = init?.detail; } }
export const Event = CustomEvent;
export class Audio {
    #player; volume = 1; loop = false; muted = false; paused = true; currentTime = 0;
    constructor(src = "") { this.src = src; }
    async play() { this.#player?.delete(); this.paused = false; this.#player = equicord.audio.createAudioPlayer(this.src, { volume: Math.round(this.volume * 100), onEnded: () => { this.paused = true; if (this.loop) this.play(); else this.onended?.(); }, onError: err => this.onerror?.(err) }); this.#player.play(); }
    pause() { this.paused = true; this.#player?.stop(); } load() { } remove() { this.pause(); } addEventListener(type, call) { this[`on${type}`] = call; } removeEventListener(type) { this[`on${type}`] = undefined; } setSinkId = async () => { };
}
export class EventTarget { constructor() { Object.assign(this, events()); } }
export class DOMException extends Error { constructor(message, name = "Error") { super(message); this.name = name; } }
export const process = { platform: "win32", env: {}, versions: {}, arch: "x64" };
const globals = { performance, requestAnimationFrame, cancelAnimationFrame, localStorage, sessionStorage, document, navigator, location, crypto, Blob, File, FileReader, AbortController, MutationObserver, ResizeObserver, CustomEvent, Audio, queueMicrotask, structuredClone };
export const window = { ...events(), ...globals, setTimeout: (call, ms, ...args) => setTimeout(() => call(...args), ms), clearTimeout: id => clearTimeout(id), setInterval: (call, ms) => setInterval(call, ms), clearInterval: id => clearInterval(id), fetch: (...args) => fetch(...args), innerWidth: 1280, innerHeight: 800, devicePixelRatio: 1, open: url => { equicord.native.openExternal(String(url)); return null; }, getComputedStyle: () => ({ getPropertyValue: () => "" }), matchMedia: () => ({ matches: false, addEventListener() { }, removeEventListener() { } }), GLOBAL_ENV: { CDN_HOST: "cdn.discordapp.com", MEDIA_PROXY_ENDPOINT: "//media.discordapp.net", API_ENDPOINT: "//discord.com/api" }, confirm: () => true, scrollBy() { }, atob, btoa };
window.window = window;
export const DiscordNative = undefined, IS_WEB = false, IS_DISCORD_DESKTOP = true, IS_VESKTOP = false, IS_EQUIBOP = false, IS_DEV = false, IS_REPORTER = false, IS_STANDALONE = true, IS_UPDATER_DISABLED = true, IS_EXTENSION = false, IS_USERSCRIPT = false, IS_COMPANION_TEST = false, IS_ANTI_CRASH_TEST = false, VERSION = "1.0.0";
