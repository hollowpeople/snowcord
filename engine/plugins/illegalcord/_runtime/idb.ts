// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The parts of idb the message log uses, kept in the plugin's own data store with one entry per record.

const at = (record, path) => Array.isArray(path) ? path.map(part => at(record, part)) : path.split(".").reduce((value, key) => value?.[key], record);
const compare = (a, b) => Array.isArray(a) ? a.reduce((found, value, i) => found || compare(value, b[i]), 0) : a < b ? -1 : a > b ? 1 : 0;
class Range {
    constructor(low, high, lowOpen, highOpen) { Object.assign(this, { low, high, lowOpen, highOpen }); }
    includes(key) { return this.has(key); }
    has(key) {
        if (this.low !== undefined) { const side = compare(key, this.low); if (side < 0 || side === 0 && this.lowOpen) return false; }
        if (this.high !== undefined) { const side = compare(key, this.high); if (side > 0 || side === 0 && this.highOpen) return false; }
        return true;
    }
}
export const IDBKeyRange = { bound: (low, high, lowOpen, highOpen) => new Range(low, high, lowOpen, highOpen), upperBound: (high, open) => new Range(undefined, high, false, open), lowerBound: (low, open) => new Range(low, undefined, open, false), only: value => new Range(value, value) };
const within = range => range === undefined || range === null ? () => true : range instanceof Range ? key => range.has(key) : key => compare(key, range) === 0;

export async function openDB(name, version, { upgrade }) {
    const stores = new Map();
    const setup = { createObjectStore(store, { keyPath }) { const made = { keyPath, indexes: {}, createIndex(index, path) { made.indexes[index] = path; } }; stores.set(store, made); return made; } };
    upgrade(setup, 0, version, { objectStore: store => stores.get(store) });
    for (const [store, made] of stores) {
        made.data = equicord.dataStore.createStore(name, store);
        made.records = new Map(await equicord.dataStore.entries(made.data));
    }
    const view = (made, path) => {
        const list = range => { const test = within(range); return [...made.records.values()].map(record => [at(record, path), record]).filter(([key]) => (Array.isArray(key) ? !key.includes(undefined) : key !== undefined) && test(key)).sort((a, b) => compare(a[0], b[0]) || compare(at(a[1], made.keyPath), at(b[1], made.keyPath))); };
        return {
            count: async range => list(range).length, getAll: async (range, limit) => list(range).slice(0, limit).map(([, record]) => record),
            async openCursor(range, direction) {
                const rows = list(range);
                if (direction === "prev") rows.reverse();
                const step = i => i < rows.length ? { key: rows[i][0], value: rows[i][1], continue: async () => step(i + 1), delete: async () => objects(made).delete(at(rows[i][1], made.keyPath)) } : null;
                return step(0);
            },
        };
    };
    const objects = made => ({
        ...view(made, made.keyPath), index: index => view(made, made.indexes[index]), get: async key => made.records.get(key),
        async put(record) { const key = at(record, made.keyPath); made.records.set(key, record); await equicord.dataStore.set(key, record, made.data); return key; },
        async delete(key) { if (made.records.delete(key)) await equicord.dataStore.del(key, made.data); },
        async clear() { made.records.clear(); await equicord.dataStore.clear(made.data); },
    });
    const store = name => objects(stores.get(name));
    return { transaction: name => ({ store: store(name), objectStore: store, done: Promise.resolve() }), get: (name, key) => store(name).get(key), put: (name, record) => store(name).put(record), delete: (name, key) => store(name).delete(key), getAll: name => store(name).getAll(), count: (name, range) => store(name).count(range), clear: name => store(name).clear(), close() { } };
}
