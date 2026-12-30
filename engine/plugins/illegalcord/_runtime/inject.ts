// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Names plugins use without importing them.
export { default as React, Fragment as JSXFragment } from "./react";
export { performance, requestAnimationFrame, cancelAnimationFrame, queueMicrotask, structuredClone, localStorage, sessionStorage, document, navigator, location, crypto, Blob, File, FormData, FileReader, AbortController, AbortSignal, MutationObserver, ResizeObserver, IntersectionObserver, PerformanceObserver, CustomEvent, Event, Audio, window, DiscordNative, IS_WEB, IS_DISCORD_DESKTOP, IS_VESKTOP, IS_EQUIBOP, IS_DEV, IS_REPORTER, IS_STANDALONE, IS_UPDATER_DISABLED, IS_EXTENSION, IS_USERSCRIPT, IS_COMPANION_TEST, IS_ANTI_CRASH_TEST, VERSION, EventTarget, DOMException, process } from "./dom";
export { URL } from "./pictures";
export { prompt } from "./prompt";
export { Vencord } from "./webpack";
export { Buffer, fetch } from "./node";
export { VencordNative } from "./native";
export { IDBKeyRange } from "./idb";
export { IDBRequest, IDBTransaction } from "./api/DataStore";
