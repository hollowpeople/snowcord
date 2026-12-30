// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export const SYM_LAZY_GET = Symbol.for("vencord.lazy.get"), SYM_LAZY_CACHED = Symbol.for("vencord.lazy.cached");
export const makeLazy = make => { let value, made = false; return () => made ? value : (made = true, value = make()); };
export const proxyLazy = make => { const get = makeLazy(make); return new Proxy(function () { }, { get: (_, key) => key === SYM_LAZY_GET ? get : Reflect.get(get(), key), set: (_, key, value) => Reflect.set(get(), key, value), has: (_, key) => key in get(), apply: (_, self, args) => get().apply(self, args), construct: (_, args) => new (get())(...args) }); };
