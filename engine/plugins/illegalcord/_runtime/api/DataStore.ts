// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// idb-keyval's calls on the plugin's data store. A store made here is also the function idb-keyval returns, which hands
// out an object store.
import { IDBKeyRange } from "../idb";

const { dataStore } = equicord;
export class IDBRequest {
    constructor(run) {
        Promise.resolve().then(run).then(result => { this.result = result; this.onsuccess?.({ target: this }); }, error => { this.error = error; this.onerror?.({ target: this }); }).finally(() => this.settled?.());
    }
}
export class IDBTransaction {
    pending = 0;
    track(run) {
        this.pending++;
        const request = new IDBRequest(run);
        const settle = () => setTimeout(() => { if (!--this.pending) { this.finished = true; this.oncomplete?.({ target: this }); } }, 0);
        // The request's own handler runs first and may add more work.
        request.settled = settle;
        return request;
    }
}
const real = store => store?.$real;
const ranged = async (store, range) => { const test = range === undefined || range === null ? () => true : range.has ? key => range.has(key) : key => key === range; return (await dataStore.entries(store)).filter(([key]) => test(key)); };
function objectStore(store) {
    const transaction = new IDBTransaction();
    const track = run => transaction.track(run);
    return {
        transaction, get: key => track(() => dataStore.get(key, store)), getAll: range => track(async () => (await ranged(store, range)).map(([, value]) => value)), getAllKeys: range => track(async () => (await ranged(store, range)).map(([key]) => key)),
        put: (value, key) => track(async () => { await dataStore.set(key, value, store); return key; }), count: range => track(async () => (await ranged(store, range)).length), clear: () => track(() => dataStore.clear(store)),
        delete: key => track(async () => { for (const [found] of await ranged(store, key)) await dataStore.del(found, store); }),
        openCursor(range) {
            const request = track(async () => {
                const rows = await ranged(store, range);
                const at = i => i < rows.length ? { key: rows[i][0], primaryKey: rows[i][0], value: rows[i][1], delete: () => track(() => dataStore.del(rows[i][0], store)), update: value => track(() => dataStore.set(rows[i][0], value, store)), continue() { transaction.pending++; setTimeout(() => { request.result = at(i + 1); request.onsuccess?.({ target: request }); if (!--transaction.pending) { transaction.finished = true; transaction.oncomplete?.({ target: transaction }); } }, 0); } } : null;
                return at(0);
            });
            return request;
        },
    };
}
export const createStore = (db, name) => Object.assign(async (_, callback) => callback(objectStore(createStore.cache[`${db}/${name}`])), { $real: createStore.cache[`${db}/${name}`] ??= dataStore.createStore(db, name) });
createStore.cache = {};
export const promisifyRequest = request => new Promise((resolve, reject) => {
    if (request instanceof IDBTransaction) {
        if (request.finished || !request.pending) return resolve(undefined);
        request.oncomplete = () => resolve(undefined);
        request.onabort = request.onerror = event => reject(event?.target?.error ?? request.error);
    } else if ("result" in request) resolve(request.result);
    else {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    }
});
export const get = (key, store) => dataStore.get(key, real(store)), set = (key, value, store) => dataStore.set(key, value, real(store)), del = (key, store) => dataStore.del(key, real(store)), update = (key, updater, store) => dataStore.update(key, updater, real(store));
export const getMany = (keys, store) => dataStore.getMany(keys, real(store)), setMany = (entries, store) => dataStore.setMany(entries, real(store)), delMany = (keys, store) => dataStore.delMany(keys, real(store)), clear = store => dataStore.clear(real(store));
export const keys = store => dataStore.keys(real(store)), values = store => dataStore.values(real(store)), entries = store => dataStore.entries(real(store));
void IDBKeyRange;
