/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { pickInto } from "./dom";
// The part of React that Illegalcord's plugins use. A Root renders elements to plain host nodes, which nodes.ts turns
// into the boxes Phoenix draws.

export const Fragment = Symbol("Fragment");
export const Suspense = Fragment;
export const StrictMode = Fragment;

export interface Element { $el: true; type: any; props: any; key: any; }
export interface Host { tag: string; props: any; children: (Host | string)[]; parent?: Host; path: string; style?: any; pseudo?: string; }

export function createElement(type: any, props?: any, ...children: any[]): Element {
    const { key, ...rest } = props ?? {};
    if (children.length) rest.children = children.length === 1 ? children[0] : children;
    return { $el: true, type, props: rest, key };
}
export const isValidElement = (value: any): value is Element => value?.$el === true;
export const cloneElement = (element: Element, props?: any, ...children: any[]) =>
    createElement(element.type, { key: element.key, ...element.props, ...props }, ...children);

class Instance {
    hooks: any[] = [];
    children = new Map<string, Instance>();
    seen = 0;
    object?: any;
    constructor(readonly type: any) { }
}

/** A short name for a place in the tree. A component's output starts a new one, so no two elements share a path. */
function shortened(path: string) {
    let a = 0xdeadbeef, b = 0x41c6ce57;
    for (let i = 0; i < path.length; i++) {
        const code = path.charCodeAt(i);
        a = Math.imul(a ^ code, 2654435761);
        b = Math.imul(b ^ code, 1597334677);
    }
    a = Math.imul(a ^ a >>> 16, 2246822507) ^ Math.imul(b ^ b >>> 13, 3266489909);
    b = Math.imul(b ^ b >>> 16, 2246822507) ^ Math.imul(a ^ a >>> 13, 3266489909);
    return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36);
}

let roots = 0;
let root: Root | null = null;
let current: Instance | null = null;
let index = 0;
const contexts = new Map<any, any[]>();

/** False in a menu patch, which runs once each time the menu opens. */
export const inComponent = () => !!current;

function hook<T>(make: () => T): T {
    if (!current) throw new Error("Hooks only work inside a component");
    return current.hooks[index++] ??= make() as any;
}

export function useReducer(reducer: any, initial?: any, init?: any): [any, any] {
    const owner = root!;
    const cell = hook(() => {
        const cell: any = { value: init ? init(initial) : initial };
        cell.dispatch = (action: any) => {
            const next = cell.reducer(cell.value, action);
            if (Object.is(next, cell.value)) return;
            cell.value = next;
            owner.schedule();
        };
        return cell;
    });
    cell.reducer = reducer;
    return [cell.value, cell.dispatch];
}
const basic = (value: any, action: any) => typeof action === "function" ? action(value) : action;
export const useState = (initial?: any): [any, any] =>
    useReducer(basic, undefined, () => typeof initial === "function" ? initial() : initial);
export const useRef = (initial: any = null) => hook(() => ({ current: initial }));
const same = (a?: any[], b?: any[]) => !!a && !!b && a.length === b.length && a.every((value, i) => Object.is(value, b[i]));
export function useMemo(make: () => any, deps?: any[]) {
    const cell = hook<any>(() => ({}));
    if (!("value" in cell) || !same(cell.deps, deps)) {
        cell.value = make();
        cell.deps = deps;
    }
    return cell.value;
}
export const useCallback = (fn: any, deps?: any[]) => useMemo(() => fn, deps);
export function useEffect(effect: () => any, deps?: any[]) {
    const cell = hook<any>(() => ({ effect: true }));
    if (cell.ran && same(cell.deps, deps)) return;
    cell.deps = deps;
    cell.ran = true;
    root!.effects.push(() => {
        cell.cleanup?.();
        const cleanup = effect();
        cell.cleanup = typeof cleanup === "function" ? cleanup : undefined;
    });
}
export const useLayoutEffect = useEffect;
export const useInsertionEffect = useEffect;
let ids = 0;
export const useId = () => hook(() => `:r${ids++}:`);
export const useDebugValue = () => { };
export const useDeferredValue = (value: any) => value;
export const startTransition = (run: () => void) => run();
export const useTransition = () => [false, startTransition];
export function useImperativeHandle(ref: any, make: () => any, deps?: any[]) {
    useEffect(() => { setRef(ref, make()); }, deps);
}
export function useSyncExternalStore(subscribe: any, get: () => any) {
    const [, update] = useReducer((n: number) => n + 1, 0);
    useEffect(() => subscribe(update), [subscribe]);
    return get();
}
/** Asks `get` again twice a second, as Phoenix has no change events for most stores. */
export function usePolled(get: () => any, equal = Object.is, deps?: any[], stores: any[] = []) {
    const owner = root!;
    const cell = hook<any>(() => ({}));
    if (!("value" in cell) || !deps || !same(cell.deps, deps)) {
        const next = get();
        if (!("value" in cell) || !equal(cell.value, next)) cell.value = next;
        cell.deps = deps;
    }
    cell.poll = () => {
        const next = get();
        if (equal(cell.value, next)) return;
        cell.value = next;
        owner.schedule();
    };
    useEffect(() => {
        const poll = () => cell.poll();
        owner.watch(poll);
        stores.forEach(store => store?.addChangeListener?.(poll));
        return () => {
            owner.unwatch(poll);
            stores.forEach(store => store?.removeChangeListener?.(poll));
        };
    }, []);
    return cell.value;
}

export function createContext(value?: any) {
    const context: any = { value };
    context.Provider = (props: any) => props.children;
    context.Provider.$context = context;
    context.Consumer = (props: any) => props.children(useContext(context));
    return context;
}
export const useContext = (context: any) => contexts.get(context)?.at(-1) ?? context.value;
export const memo = (type: any) => type;
export const forwardRef = (render: any) => (props: any) => render(props, props.ref ?? null);
export function lazy(load: () => Promise<any>) {
    let type: any;
    let loading: any;
    return (props: any) => {
        const [, update] = useReducer((n: number) => n + 1, 0);
        useEffect(() => { if (!type) (loading ??= load()).then((module: any) => { type = module.default ?? module; update(); }); }, []);
        return type ? createElement(type, props) : null;
    };
}
export class Component {
    static isReactComponent = true;
    state: any = {};
    $update?: () => void;
    constructor(public props: any = {}) { }
    setState(next: any, done?: () => void) {
        const patch = typeof next === "function" ? next(this.state, this.props) : next;
        this.state = { ...this.state, ...patch };
        this.$update?.();
        done?.();
    }
    forceUpdate() { this.$update?.(); }
    render(): any { return null; }
}
export const PureComponent = Component;
export const Children = {
    toArray: (children: any): any[] => [children].flat(Infinity).filter(child => child != null && typeof child !== "boolean"),
    map: (children: any, fn: any) => Children.toArray(children).map(fn),
    forEach: (children: any, fn: any) => Children.toArray(children).forEach(fn),
    count: (children: any) => Children.toArray(children).length,
    only: (children: any) => children,
};

function setRef(ref: any, value: any) {
    if (typeof ref === "function") ref(value);
    else if (ref) ref.current = value;
}

/** What a ref to a host element gives: enough of a DOM element for plugins that measure, focus or scroll. */
function fakeElement(host: Host) {
    const box = { x: 0, y: 0, left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 };
    return {
        get value() { return host.props.value ?? ""; },
        set value(value) { host.props.value = value; },
        style: {}, dataset: {}, classList: { add() { }, remove() { }, toggle() { }, contains: () => false },
        scrollTop: 0, scrollHeight: 0, clientHeight: 0, clientWidth: 0, offsetWidth: 0, offsetHeight: 0, isConnected: true,
        focus() { }, blur() { }, select() { }, click() {
            if (host.tag !== "input" || host.props.type !== "file") return void host.props.onClick?.(fakeEvent(host));
            pickInto(host.props).then(files => { if (files) host.props.onChange?.({ ...fakeEvent(host), target: { files, value: "" }, currentTarget: { files, value: "" } }); });
        }, scrollIntoView() { }, scrollTo() { },
        getBoundingClientRect: () => box, contains: () => true, closest: () => null, matches: () => false,
        querySelector: () => null, querySelectorAll: () => [], addEventListener() { }, removeEventListener() { },
    };
}

export function fakeEvent(host: Host | null, value?: any, checked?: boolean): any {
    const target = { value, checked, valueAsNumber: Number(value), matches: () => false, closest: () => null, ...host?.props["data-target"] };
    const event: any = {
        target, currentTarget: target, type: "click", button: 0, clientX: 0, clientY: 0, pageX: 0, pageY: 0,
        ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, defaultPrevented: false, stopped: false,
        preventDefault() { event.defaultPrevented = true; }, stopPropagation() { event.stopped = true; }, persist() { },
        isDefaultPrevented: () => event.defaultPrevented, isPropagationStopped: () => event.stopped,
    };
    event.nativeEvent = event;
    return event;
}

function unmount(instance: Instance) {
    instance.children.forEach(unmount);
    for (const cell of instance.hooks) if (cell?.effect) cell.cleanup?.();
    instance.object?.componentWillUnmount?.();
}

/** The roots with something to poll. They share one timer, and there is none while nothing needs it. */
const polling = new Set<Root>();
let poller: number | undefined;
function keepPolling() {
    if (polling.size) poller ??= setInterval(() => [...polling].forEach(one => one.poll()), 500);
    else if (poller !== undefined) {
        clearInterval(poller);
        poller = undefined;
    }
}
/** Drawn at least this often to see that it is still open. Phoenix does not tell when a page closes. */
const CHECK_OPEN = 10_000;
const GONE = 2_000;

export class Root {
    effects: (() => void)[] = [];
    /** Whether it is on a page that can close without a word. */
    page = false;
    private polls = new Set<() => void>();
    private drawnAt = 0;
    private askedAt = 0;
    private top = new Instance(null);
    private pass = 0;
    private queued = false;
    private closed = false;
    private readonly start = `${(++roots).toString(36)}`;

    constructor(public element: any, private readonly changed: () => void) { }

    schedule() {
        if (this.queued || this.closed) return;
        this.queued = true;
        setTimeout(() => {
            this.queued = false;
            this.ask();
        }, 0);
    }

    private ask() {
        if (this.closed) return;
        this.askedAt ||= Date.now();
        this.changed();
    }

    watch(poll: () => void) {
        this.polls.add(poll);
        polling.add(this);
        keepPolling();
    }

    unwatch(poll: () => void) {
        this.polls.delete(poll);
        if (!this.polls.size) this.rest();
    }

    private rest() {
        polling.delete(this);
        keepPolling();
    }

    poll() {
        const now = Date.now();
        // It asked to be drawn and was not, so nobody sees it. Drawing it again wakes it.
        if (this.askedAt && now - this.askedAt > GONE) return this.rest();
        this.polls.forEach(poll => poll());
        if (this.page && !this.askedAt && now - this.drawnAt > CHECK_OPEN) this.ask();
    }

    render(): Host {
        if (this.polls.size && !polling.has(this)) {
            this.polls.forEach(poll => poll());
            polling.add(this);
            keepPolling();
        }
        this.askedAt = 0;
        this.drawnAt = Date.now();
        const host: Host = { tag: "div", props: {}, children: [], path: "" };
        const outer = root;
        root = this;
        this.pass++;
        try {
            this.expand(this.element, this.top, host, this.start);
            this.sweep(this.top);
        } finally {
            root = outer;
        }
        const effects = this.effects.splice(0);
        if (effects.length) setTimeout(() => {
            if (this.closed) return;
            for (const effect of effects) {
                try { effect(); } catch (err) { console.error(err); }
            }
        }, 0);
        return host;
    }

    close() {
        if (this.closed) return;
        this.closed = true;
        unmount(this.top);
        this.polls.clear();
        this.rest();
    }

    private sweep(instance: Instance) {
        for (const [key, child] of instance.children) {
            if (child.seen === this.pass) this.sweep(child);
            else {
                unmount(child);
                instance.children.delete(key);
            }
        }
    }

    private expand(node: any, owner: Instance, into: Host, path: string) {
        if (node == null || typeof node === "boolean") return;
        if (Array.isArray(node)) {
            node.forEach((child, i) => this.expand(child, owner, into, `${path}.${child?.key ?? i}`));
            return;
        }
        if (typeof node !== "object") {
            const text = String(node);
            if (text) into.children.push(text);
            return;
        }
        if (!isValidElement(node)) return;
        const { type, props } = node;
        if (type === Fragment) return this.expand(props.children, owner, into, path);
        if (typeof type === "string") {
            const host: Host = { tag: type, props, children: [], parent: into, path };
            into.children.push(host);
            this.expand(props.children, owner, host, path);
            if (props.ref) setRef(props.ref, fakeElement(host));
            return;
        }
        if (typeof type !== "function") return;
        let instance = owner.children.get(path);
        if (instance && instance.type !== type) {
            unmount(instance);
            instance = undefined;
        }
        if (!instance) owner.children.set(path, instance = new Instance(type));
        instance.seen = this.pass;
        const context = type.$context;
        if (context) contexts.set(context, [...contexts.get(context) ?? [], props.value]);
        const outer = [current, index] as const;
        current = instance;
        index = 0;
        let output: any;
        try {
            if (type.isReactComponent) {
                const object = instance.object ??= new type(props);
                object.props = props;
                object.$update = () => this.schedule();
                output = object.render();
                if (!object.$mounted) {
                    object.$mounted = true;
                    this.effects.push(() => object.componentDidMount?.());
                }
            } else {
                output = type(props);
            }
        } catch (err) {
            console.error(`${type.displayName ?? type.name ?? "Component"} failed to render`, err);
            output = null;
        } finally {
            [current, index] = outer;
        }
        this.expand(output, instance, into, shortened(`${path}>`));
        if (context) contexts.get(context)!.pop();
    }
}

const React = {
    Fragment, Suspense, StrictMode, createElement, isValidElement, cloneElement, useReducer, useState, useRef, useMemo, useCallback,
    useEffect, useLayoutEffect, useInsertionEffect, useId, useDebugValue, useDeferredValue, startTransition, useTransition,
    useImperativeHandle, useSyncExternalStore, createContext, useContext, memo, forwardRef, lazy, Component, PureComponent, Children,
};
export default React;
