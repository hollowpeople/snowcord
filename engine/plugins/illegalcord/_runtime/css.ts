/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Enough CSS to work out how Illegalcord's stylesheets lay out and colour a host node.

import type { Host } from "./react";

interface Compound { tag?: string; classes: string[]; id?: string; tests: ((host: Host) => boolean)[]; weight: number; never?: boolean; pseudo?: string; }
interface Rule { parts: Compound[]; joins: string[]; weight: number; order: number; body: Record<string, string>; }
export type Style = Record<string, string>;

const rules: Rule[] = [];
const byClass = new Map<string, Rule[]>();
const loose: Rule[] = [];
const sheets = new Map<string, { css: string; on: boolean; shared: boolean; }>();
let stale = false;

/** Discord's dark theme, for the names plugins read. */
const TOKENS: Record<string, string> = {
    "white": "#ffffff", "white-500": "#ffffff", "black": "#000000", "black-500": "#000000", "primary-800": "#111214",
    "text-default": "#dfe0e2", "text-normal": "#dfe0e2", "text-muted": "#94959c", "text-strong": "#fbfbfb", "text-subtle": "#aaaab1", "text-link": "#7da7ff", "text-brand": "#a9bbff",
    "header-primary": "#fbfbfb", "header-secondary": "#aaaab1", "text-warning": "#f0b132", "text-danger": "#f57976", "text-positive": "#4bbd6b",
    "text-feedback-warning": "#e6a23c", "text-feedback-critical": "#f57976", "text-feedback-positive": "#4bbd6b", "text-feedback-info": "#7da7ff",
    "icon-feedback-warning": "#e0a43a", "icon-feedback-critical": "#e2474b", "icon-feedback-positive": "#3aa55c", "icon-feedback-info": "#5b83f0",
    "interactive-normal": "#aaaab1", "interactive-hover": "#fbfbfb", "interactive-active": "#fbfbfb", "interactive-muted": "#5d5e66",
    "interactive-icon-default": "#aaaab1", "interactive-icon-hover": "#fbfbfb", "interactive-icon-active": "#fbfbfb", "interactive-text-default": "#aaaab1", "interactive-text-active": "#fbfbfb",
    "icon-default": "#c4c5c9", "icon-muted": "#7a7b83", "icon-strong": "#fbfbfb",
    "background-primary": "#202024", "background-secondary": "#1a1a1e", "background-secondary-alt": "#17171a", "background-tertiary": "#121214", "background-floating": "#28282d", "background-accent": "#4e4f57",
    "background-base-low": "#1a1a1e", "background-base-lower": "#1a1a1e", "background-base-lowest": "#121214", "background-surface-high": "#242429", "background-surface-higher": "#28282d", "background-surface-highest": "#2c2d32",
    "background-mod-subtle": "#97979f14", "background-mod-normal": "#97979f1f", "background-mod-strong": "#97979f33", "background-modifier-hover": "#97979f1f", "background-modifier-selected": "#97979f33", "background-modifier-active": "#97979f29", "background-modifier-accent": "#97979f1f",
    "background-feedback-warning": "#6b4c0f", "background-feedback-critical": "#7c2427", "background-feedback-positive": "#1f5a34", "background-feedback-info": "#24407f",
    "background-feedback-mod-warning": "#e0a43a1f", "background-feedback-mod-critical": "#e2474b1f", "background-feedback-mod-positive": "#3aa55c1f", "background-feedback-mod-info": "#5b83f01f",
    "background-brand": "#5865f2", "modal-background": "#242429", "card-background-default": "#28282d", "card-primary-bg": "#28282d", "input-background": "#17171a", "input-background-default": "#17171a",
    "border-subtle": "#97979f1f", "border-normal": "#97979f33", "border-strong": "#97979f70", "border-focus": "#5197ed", "focus-primary": "#5197ed", "divider-subtle": "#97979f1f",
    "brand-500": "#5865f2", "brand-360": "#949cf7", "brand-560": "#4752c4", "green-330": "#3ba55d", "green-360": "#23a55a", "green-360-20a": "#23a55a33", "red-400": "#f23f43", "red-500": "#da373c", "yellow-300": "#f0b232", "orange-345": "#ee7e4a",
    "status-positive": "#23a55a", "status-positive-text": "#ffffff", "status-warning": "#f0b232", "status-warning-background": "#f0b232", "status-warning-text": "#000000", "status-danger": "#f23f43", "status-danger-text": "#ffffff", "status-danger-background": "#f23f43", "status-online": "#23a55a", "status-idle": "#f0b232", "status-dnd": "#f23f43", "status-offline": "#80848e",
    "button-filled-brand-background": "#5865f2", "button-secondary-background": "#97979f1f", "button-danger-background": "#d22d39", "button-positive-background": "#00863a",
    "control-primary-background-default": "#5865f2", "control-primary-text-default": "#ffffff", "control-primary-border-default": "#ffffff14", "control-primary-icon-default": "#ffffff",
    "control-secondary-background-default": "#97979f1f", "control-secondary-text-default": "#fbfbfb", "control-secondary-border-default": "#97979f0a", "control-secondary-icon-default": "#fbfbfb",
    "control-critical-primary-background-default": "#d22d39", "control-critical-primary-text-default": "#ffffff", "control-critical-primary-border-default": "#ffffff14",
    "control-critical-secondary-background-default": "#d22d3926", "control-critical-secondary-text-default": "#f57976", "control-critical-secondary-border-default": "#d22d3933",
    "control-connected-background-default": "#00863a", "control-connected-text-default": "#ffffff", "control-connected-border-default": "#ffffff14",
    "control-overlay-primary-background-default": "#ffffff", "control-overlay-primary-text-default": "#000000", "control-overlay-primary-border-default": "#00000000",
    "switch-background-default": "#97979f1f", "switch-border-default": "#97979f70", "switch-background-selected-default": "#5865f2", "switch-border-selected-default": "#ffffff14",
    "switch-thumb-background-default": "#fbfbfb", "switch-thumb-background-selected-default": "#ffffff", "switch-thumb-icon-active": "#5865f2", "switch-thumb-icon-default": "#4e4f57",
    "control-icon-only-icon-default": "#aaaab1", "control-text-primary-default": "#fbfbfb", "control-text-critical-secondary-default": "#f57976", "text-invert": "#000000",
    "text-status-online": "#23a55a", "text-status-idle": "#f0b232", "text-status-dnd": "#f23f43", "text-status-offline": "#80848e", "shadow-high": "0 12px 24px 0 #0000003d", "elevation-high": "0 8px 16px #0000003d",
    "radius-xs": "4px", "radius-sm": "8px", "radius-md": "12px", "radius-lg": "16px", "radius-xl": "24px", "radius-round": "999px", "radius-none": "0px",
    "font-weight-normal": "400", "font-weight-medium": "500", "font-weight-semibold": "600", "font-weight-bold": "700", "font-weight-extrabold": "800",
    "font-code": "monospace", "font-primary": "sans-serif", "font-display": "sans-serif", "custom-button-button-sm-height": "32px",
};
const NAMED: Record<string, string> = { white: "#ffffff", black: "#000000", transparent: "#00000000", red: "#ff0000", green: "#008000", blue: "#0000ff", gray: "#808080", grey: "#808080", orange: "#ffa500", yellow: "#ffff00", pink: "#ffc0cb", purple: "#800080", gold: "#ffd700", crimson: "#dc143c", tomato: "#ff6347", limegreen: "#32cd32" };
const INHERITED = ["color", "font-size", "font-weight", "font-family", "text-transform", "white-space", "text-align", "line-height", "visibility"];

/** `shared` is a component's own look, which a plugin's stylesheet comes after and may change. */
export function registerCss(id: string, css: string, on = true, shared = false) {
    sheets.set(id, { css, on, shared });
    stale = true;
}
export function toggleCss(id: string, on: boolean): boolean {
    const sheet = sheets.get(id);
    if (!sheet) return false;
    sheet.on = on;
    stale = true;
    return true;
}
export const cssOn = (id: string) => sheets.get(id)?.on ?? false;

function split(text: string, at: string): string[] {
    const parts: string[] = [];
    let depth = 0, start = 0;
    for (let i = 0; i < text.length; i++) {
        const c = text[i];
        if (c === "(" || c === "[") depth++;
        else if (c === ")" || c === "]") depth--;
        else if (!depth && (at === " " ? /\s/.test(c) : c === at)) {
            if (at !== " " || i > start) parts.push(text.slice(start, i));
            start = i + 1;
        }
    }
    if (start < text.length) parts.push(text.slice(start));
    return parts.map(part => part.trim()).filter(Boolean);
}

function compound(text: string): Compound {
    const out: Compound = { classes: [], tests: [], weight: 0 };
    const siblings = (host: Host) => host.parent?.children.filter(child => typeof child === "object") as Host[] ?? [host];
    for (const [token] of text.matchAll(/::?[\w-]+(?:\((?:[^()]|\([^()]*\))*\))?|\.[\w-]+|#[\w-]+|\[[^\]]+\]|\*|[\w-]+/g)) {
        if (token[0] === ".") {
            out.classes.push(token.slice(1));
            out.weight += 100;
        } else if (token[0] === "#") {
            out.id = token.slice(1);
            out.weight += 10000;
        } else if (token[0] === "[") {
            const [, name, op, value] = /^\[([\w-]+)(?:([*^$~|]?=)["']?([^"'\]]*)["']?)?\]$/.exec(token) ?? [];
            out.weight += 100;
            out.tests.push(host => {
                const found = name === "class" ? host.props.className : host.props[name] ?? host.props[name?.replace(/-(\w)/g, (_, c) => c.toUpperCase())];
                if (!name || found == null || found === false) return false;
                if (!op) return true;
                const text = String(found);
                return op === "=" ? text === value : op === "^=" ? text.startsWith(value) : op === "$=" ? text.endsWith(value) : text.includes(value);
            });
        } else if (token[0] === ":") {
            const [, name, arg] = /^::?([\w-]+)(?:\((.*)\))?$/.exec(token)!;
            if (name === "before" || name === "after") out.pseudo = name;
            else if (token.startsWith("::")) out.never = true;
            else if (name === "not" || name === "is" || name === "where") {
                const inner = split(arg, ",").map(compound);
                if (name !== "where") out.weight += Math.max(0, ...inner.map(part => part.weight));
                out.tests.push(host => inner.some(part => fits(part, host)) !== (name === "not"));
            } else if (name === "first-child") out.tests.push(host => siblings(host)[0] === host);
            else if (name === "last-child") out.tests.push(host => siblings(host).at(-1) === host);
            else if (name === "only-child") out.tests.push(host => siblings(host).length === 1);
            else if (name === "nth-child" && /^\d+$/.test(arg)) out.tests.push(host => siblings(host)[Number(arg) - 1] === host);
            else if (name === "nth-child" && /^(odd|even)$/.test(arg)) out.tests.push(host => siblings(host).indexOf(host) % 2 === (arg === "odd" ? 0 : 1));
            else if (name === "disabled") out.tests.push(host => !!host.props.disabled);
            else if (name === "checked") out.tests.push(host => !!host.props.checked);
            else if (name === "empty") out.tests.push(host => !host.children.length);
            else if (name === "root") out.tests.push(host => !host.parent);
            else out.never = true;
        } else if (token !== "*") {
            out.tag = token;
            out.weight += 1;
        }
    }
    return out;
}

function fits(part: Compound, host: Host): boolean {
    if (part.never || part.tag && part.tag !== host.tag) return false;
    if (part.id && part.id !== host.props.id) return false;
    if (part.classes.length) {
        const own = classesOf(host);
        // Discord's own theme class sits on the page.
        if (!part.classes.every(name => own.has(name) || name === "theme-dark" && !host.parent)) return false;
    }
    return part.tests.every(test => test(host));
}

const classSets = new WeakMap<Host, Set<string>>();
function classesOf(host: Host): Set<string> {
    let set = classSets.get(host);
    if (!set) classSets.set(host, set = new Set(String(host.props.className ?? "").split(/\s+/).filter(Boolean)));
    return set;
}

function declarations(text: string): Record<string, string> {
    const body: Record<string, string> = {};
    for (const line of split(text, ";")) {
        const colon = line.indexOf(":");
        if (colon > 0) expand(body, line.slice(0, colon).trim().toLowerCase(), line.slice(colon + 1).trim().replace(/\s+/g, " "));
    }
    return body;
}

const SIDES = ["top", "right", "bottom", "left"];
function expand(body: Record<string, string>, name: string, raw: string) {
    const important = /\s*!important$/.test(raw);
    const value = raw.replace(/\s*!important$/, "");
    const set = (key: string, value: string) => { body[important ? `!${key}` : key] = value; };
    const sides = (make: (side: string) => string) => {
        const [a, b = a, c = a, d = b] = split(value, " ");
        [a, b, c, d].forEach((part, i) => set(make(SIDES[i]), part));
    };
    if (name === "padding" || name === "margin" || name === "inset") return sides(side => name === "inset" ? side : `${name}-${side}`);
    if (/^(padding|margin)-(inline|block)$/.test(name)) {
        const [start, end = start] = split(value, " ");
        const [first, last] = name.endsWith("inline") ? ["left", "right"] : ["top", "bottom"];
        const kind = name.split("-")[0];
        set(`${kind}-${first}`, start);
        return set(`${kind}-${last}`, end);
    }
    if (name === "border-width") return sides(side => `border-${side}-width`);
    if (name === "border-style") return value === "none" ? SIDES.forEach(side => set(`border-${side}-width`, "0")) : set("border-line", value);
    if (name === "border-color") return sides(side => `border-${side}-color`);
    const border = /^border(?:-(top|right|bottom|left))?$/.exec(name);
    if (border) {
        const parts = split(value, " ");
        const width = parts.includes("none") || value === "0" ? "0" : parts.find(part => /^[\d.]/.test(part)) ?? "1px";
        const color = parts.find(part => !/^[\d.]|^(solid|dashed|dotted|none|double)$/.test(part));
        (border[1] ? [border[1]] : SIDES).forEach(side => set(`border-${side}-width`, width));
        (border[1] ? [border[1]] : SIDES).forEach(side => set(`border-${side}-color`, color ?? "currentColor"));
        const line = parts.find(part => /^(solid|dashed|dotted)$/.test(part));
        if (line) set("border-line", line);
        return;
    }
    if (name === "background" || name === "background-image") {
        if (name === "background") set("background-gradient", "none");
        return set(name === "background" ? "background-color" : "background-gradient", value);
    }
    if (name === "flex") {
        const [grow, second, third] = split(value, " ");
        if (value === "none") { set("flex-grow", "0"); return set("flex-shrink", "0"); }
        if (value === "auto") return set("flex-grow", "1");
        if (/^[\d.]+$/.test(grow)) set("flex-grow", grow);
        const basis = third ?? (second && !/^[\d.]+$/.test(second) ? second : undefined);
        if (second && /^[\d.]+$/.test(second)) set("flex-shrink", second);
        set("flex-basis", basis ?? "0");
        return;
    }
    if (name === "gap" || name === "grid-gap") {
        const [row, column = row] = split(value, " ");
        set("row-gap", row);
        return set("column-gap", column);
    }
    if (name === "flex-flow") return split(value, " ").forEach(part => set(part.includes("wrap") ? "flex-wrap" : "flex-direction", part));
    if (name === "overflow") { set("overflow-x", split(value, " ")[0]); return set("overflow-y", split(value, " ").at(-1)!); }
    if (name === "place-items") { set("align-items", split(value, " ")[0]); return set("justify-items", split(value, " ").at(-1)!); }
    if (name === "place-content") { set("align-content", split(value, " ")[0]); return set("justify-content", split(value, " ").at(-1)!); }
    if (name === "font") {
        const size = /(?:^|\s)([\d.]+(?:px|em|rem))/.exec(value);
        if (size) set("font-size", size[1]);
        const weight = /(?:^|\s)([1-9]00|bold)\b/.exec(value);
        if (weight) set("font-weight", weight[1]);
        return;
    }
    set(name, value);
}

/** The window's width, and the width of the modal or page being drawn. */
export const widths = { media: 1280, container: 720, height: 800 };
export function useWidths(container: number, media = widths.media, height = widths.height) {
    widths.height = height;
    if (widths.container === container && widths.media === media) return;
    Object.assign(widths, { container, media });
    if ([...sheets.values()].some(sheet => sheet.on && /@(media|container)[^{]*width/.test(sheet.css))) stale = true;
}
function applies(header: string): boolean {
    const width = widths[header.startsWith("@media") ? "media" : "container"];
    return [...header.matchAll(/\(([^()]+)\)/g)].every(([, test]) => {
        const limit = /(min-|max-)?width\s*(<=|>=|<|>|:)\s*([\d.]+)px/.exec(test);
        if (limit) return limit[1] === "min-" || limit[2][0] === ">" ? width >= Number(limit[3]) : width <= Number(limit[3]);
        return /prefers-color-scheme:\s*dark|hover:\s*hover|pointer:\s*fine/.test(test);
    });
}

/** Whether a stylesheet draws anything before or after an element. */
export let pseudos = false;
let order = 0;
function read(text: string, parents: string[] = [""]) {
    let at = 0, own = "";
    while (at < text.length) {
        const open = text.indexOf("{", at);
        if (open < 0) {
            own += text.slice(at);
            break;
        }
        let depth = 1, end = open + 1;
        while (end < text.length && depth) {
            if (text[end] === "{") depth++;
            else if (text[end] === "}") depth--;
            end++;
        }
        const before = text.slice(at, open), cut = before.lastIndexOf(";");
        own += before.slice(0, cut + 1);
        const header = before.slice(cut + 1).trim(), body = text.slice(open + 1, end - 1);
        at = end;
        if (header[0] === "@") {
            if (/^@(supports|layer)/.test(header) || /^@(media|container)/.test(header) && applies(header)) read(body, parents);
            continue;
        }
        const selectors = split(header, ",").flatMap(selector => parents.map(parent => selector.includes("&") ? selector.replaceAll("&", parent) : `${parent} ${selector}`.trim()));
        read(body, selectors);
    }
    const body = declarations(own);
    if (!parents[0] || !Object.keys(body).length) return;
    for (const selector of parents) {
        const parts: Compound[] = [], joins: string[] = [];
        for (const token of split(selector.replace(/\s*([>+~])\s*(?![^(]*\))/g, " $1 "), " ")) {
            if (/^[>+~]$/.test(token)) joins[parts.length] = token;
            else parts.push(compound(token));
        }
        if (!parts.length || parts.some(part => part.never)) continue;
        const rule: Rule = { parts, joins, body, order: order++, weight: parts.reduce((sum, part) => sum + part.weight, 0) };
        const name = parts.at(-1)!.classes[0];
        if (rule.parts.at(-1)!.pseudo) pseudos = true;
        if (!name) loose.push(rule);
        else if (byClass.has(name)) byClass.get(name)!.push(rule);
        else byClass.set(name, [rule]);
    }
}

function reload() {
    stale = pseudos = false;
    rules.length = loose.length = order = 0;
    byClass.clear();
    for (const { css, on } of [...sheets.values()].sort((a, b) => Number(b.shared) - Number(a.shared))) if (on) read(css.replace(/\/\*[^]*?\*\//g, ""));
}

function matches(rule: Rule, host: Host, at = rule.parts.length - 1): boolean {
    if (at === rule.parts.length - 1) {
        const { pseudo } = rule.parts[at];
        if (pseudo !== host.pseudo) return false;
        if (pseudo) host = host.parent!;
    }
    if (!fits(rule.parts[at], host)) return false;
    if (!at) return true;
    const join = rule.joins[at];
    if (join === "+" || join === "~") {
        const siblings = (host.parent?.children.filter(child => typeof child === "object") ?? []) as Host[];
        const before = siblings.slice(0, siblings.indexOf(host));
        return (join === "+" ? before.slice(-1) : before).some(sibling => matches(rule, sibling, at - 1));
    }
    for (let parent = host.parent; parent; parent = parent.parent) {
        if (matches(rule, parent, at - 1)) return true;
        if (join === ">") return false;
    }
    return false;
}

const UNITLESS = /^(opacity|flex|flex-grow|flex-shrink|font-weight|line-height|z-index|order|zoom|--.*)$/;
const DEFAULTS: Record<string, Style> = {
    span: { display: "inline" }, strong: { display: "inline", "font-weight": "700" }, b: { display: "inline", "font-weight": "700" }, em: { display: "inline" }, i: { display: "inline" }, u: { display: "inline" }, s: { display: "inline" },
    small: { display: "inline", "font-size": "0.83em" }, code: { display: "inline", "font-family": "monospace" }, kbd: { display: "inline", "font-family": "monospace" }, a: { display: "inline", color: "var(--text-link)" }, label: { display: "inline" }, time: { display: "inline" },
    img: { display: "inline-block" }, svg: { display: "inline-block" }, button: { display: "inline-flex", "align-items": "center", "justify-content": "center", "font-size": "14px" }, input: { display: "inline-block" },
    h1: { "font-size": "24px", "font-weight": "700" }, h2: { "font-size": "20px", "font-weight": "700" }, h3: { "font-size": "20px", "font-weight": "600" }, h4: { "font-size": "16px", "font-weight": "600" }, h5: { "font-size": "16px", "font-weight": "500" }, h6: { "font-size": "14px", "font-weight": "500" },
    hr: { "margin-top": "8px", "margin-bottom": "8px" },
    pre: { "font-family": "monospace", "white-space": "pre-wrap" }, ul: { "padding-left": "16px" }, ol: { "padding-left": "16px" }, tr: { display: "flex", "column-gap": "8px" }, td: { "flex-grow": "1", "flex-basis": "0" }, th: { "flex-grow": "1", "flex-basis": "0", "font-weight": "700" },
};

export function styleOf(host: Host): Style {
    if (host.style) return host.style;
    if (stale) reload();
    const found: Rule[] = loose.filter(rule => matches(rule, host));
    for (const name of classesOf(host.pseudo ? host.parent! : host)) for (const rule of byClass.get(name) ?? []) if (matches(rule, host)) found.push(rule);
    found.sort((a, b) => a.weight - b.weight || a.order - b.order);
    const plain: Style = { ...DEFAULTS[host.tag] }, important: Style = {};
    const take = (body: Record<string, string>) => {
        for (const key in body) if (key[0] === "!") important[key.slice(1)] = body[key];
        else plain[key] = body[key];
    };
    for (const rule of found) take(rule.body);
    const inline: Record<string, string> = {};
    for (const [key, value] of Object.entries<any>(host.props.style ?? {})) {
        if (value == null || value === false) continue;
        const name = key.startsWith("--") ? key : key.replace(/[A-Z]/g, c => `-${c.toLowerCase()}`).replace(/^webkit/, "-webkit");
        expand(inline, name, typeof value === "number" && !UNITLESS.test(name) ? `${value}px` : String(value));
    }
    take(inline);
    const style: Style = Object.assign(plain, important);
    const parent = host.parent ? styleOf(host.parent) : { color: "var(--text-default)", "font-size": "16px", "font-weight": "400" } as Style;
    for (const key in parent) if (key.startsWith("--") && !(key in style)) style[key] = parent[key];
    for (const key in style) if (style[key].includes("var(")) style[key] = variables(style[key], style);
    if (/^(currentcolor|inherit)$/i.test(style.color ?? "")) delete style.color;
    for (const key of INHERITED) if ((!(key in style) || style[key] === "inherit") && key in parent) style[key] = parent[key];
    if (parent["font-size"]) style["font-size"] = `${length(style["font-size"], Number.parseFloat(parent["font-size"])) ?? 16}px`;
    return host.style = style;
}

let live: Record<string, string> = {};
export const useThemeColors = (colors: Record<string, string> | undefined) => { if (colors && Object.keys(colors).length) live = colors; };

export function variables(value: string, scope: Style, depth = 0): string {
    if (depth > 8) return "";
    return value.replace(/var\(\s*--([\w-]+)\s*(?:,((?:[^()]|\((?:[^()]|\([^()]*\))*\))*))?\)/g, (_, name, fallback) => {
        const own = scope[`--${name}`];
        const space = /^space-(\d+)$/.exec(name);
        const found = own ?? live[name] ?? TOKENS[name] ?? (space ? `${space[1]}px` : undefined) ?? fallback?.trim() ?? "";
        return found.includes("var(") ? variables(found, scope, depth + 1) : found;
    });
}

/** A length in pixels, undefined for auto, percentages and anything else that depends on the layout. */
export function length(value: string | undefined, em = 16): number | undefined {
    if (value == null) return undefined;
    const text = value.trim();
    const number = /^(-?[\d.]+)(px|rem|em|vh|vw|pt|ch)?$/.exec(text);
    if (number) {
        const n = Number(number[1]);
        switch (number[2]) {
            case "rem": return n * 16;
            case "em": return n * em;
            case "vh": return n * widths.height / 100;
            case "vw": return n * widths.media / 100;
            case "ch": return n * em * 0.55;
            case "pt": return n * 4 / 3;
            default: return n;
        }
    }
    const call = /^(min|max|clamp|calc)\((.*)\)$/.exec(text);
    if (!call) return undefined;
    const parts = split(call[2], ",").map(part => length(part, em)).filter(part => part !== undefined) as number[];
    if (call[1] === "calc") {
        const terms = call[2].match(/^(\S+)\s([-+*/])\s(\S+)$/);
        const [a, b] = terms ? [length(terms[1], em), length(terms[3], em)] : [];
        if (a === undefined || b === undefined) return undefined;
        return terms![2] === "+" ? a + b : terms![2] === "-" ? a - b : terms![2] === "*" ? a * b : a / b;
    }
    if (!parts.length) return undefined;
    return call[1] === "max" ? Math.max(...parts) : call[1] === "min" ? Math.min(...parts) : parts.length === 3 ? Math.min(Math.max(parts[0], parts[1]), parts[2]) : parts[0];
}

type Rgba = [number, number, number, number];
const hex = ([r, g, b, a]: Rgba) => "#" + [r, g, b, a * 255].map(n => Math.round(Math.min(255, Math.max(0, n))).toString(16).padStart(2, "0")).join("");

function rgba(value: string, current: string): Rgba | undefined {
    const text = value.trim().toLowerCase();
    if (text === "currentcolor") return rgba(current, "#dfe0e2") ?? [223, 224, 226, 1];
    if (NAMED[text]) return rgba(NAMED[text], current);
    if (text[0] === "#") {
        const digits = text.length < 6 ? [...text.slice(1)].map(c => c + c).join("") : text.slice(1);
        const parts = digits.match(/../g)?.map(pair => parseInt(pair, 16)) ?? [];
        return parts.length < 3 || parts.some(Number.isNaN) ? undefined : [parts[0], parts[1], parts[2], (parts[3] ?? 255) / 255];
    }
    const call = /^(rgba?|hsla?|color-mix)\((.*)\)$/.exec(text);
    if (!call) return undefined;
    if (call[1] === "color-mix") {
        const [, first, second] = split(call[2], ",");
        const read = (part = "") => {
            const share = /\s([\d.]+)%$/.exec(part);
            return { color: rgba(part.replace(/\s[\d.]+%$/, ""), current), share: share ? Number(share[1]) / 100 : undefined };
        };
        const a = read(first), b = read(second);
        if (!a.color || !b.color) return a.color ?? b.color;
        const share = a.share ?? (b.share === undefined ? 0.5 : 1 - b.share);
        const alpha = a.color[3] * share + b.color[3] * (1 - share);
        return alpha ? [0, 1, 2].map(i => (a.color![i] * a.color![3] * share + b.color![i] * b.color![3] * (1 - share)) / alpha).concat(alpha) as Rgba : [0, 0, 0, 0];
    }
    const parts = call[2].split(/[\s,/]+/).filter(Boolean);
    const part = (text: string, full: number) => text?.endsWith("%") ? Number(text.slice(0, -1)) / 100 * full : Number(text);
    const alpha = parts[3] === undefined ? 1 : part(parts[3], 1);
    if (call[1].startsWith("rgb")) return [part(parts[0], 255), part(parts[1], 255), part(parts[2], 255), alpha];
    const h = Number.parseFloat(parts[0]) / 30, s = part(parts[1], 1), l = part(parts[2], 1), spread = s * Math.min(l, 1 - l);
    const channel = (n: number) => { const k = (n + h) % 12; return (l - spread * Math.max(-1, Math.min(k - 3, 9 - k, 1))) * 255; };
    return [channel(0), channel(8), channel(4), alpha];
}

export interface Gradient { angle: number; from: string; to: string; fromAt: number; toAt: number; }
export type Layer = { color: string; } | { gradient: Gradient; } | { pie: string; rest: string; share: number; } | { url: string; };

/** What `background` paints, from the bottom up. Phoenix blends two colours, so a longer gradient keeps its first and last. */
export function layers(value: string | undefined, current?: string): Layer[] {
    if (!value || value === "none") return [];
    const out: Layer[] = [];
    for (const layer of split(value, ",").reverse()) {
        const url = /url\(\s*["']?(https:[^"')]+)/.exec(layer);
        const paint = /(linear|conic)-gradient\((.*)\)/s.exec(layer);
        if (url) out.push({ url: url[1] });
        else if (paint) {
            const parts = split(paint[2], ",");
            const turn = /^(?:from\s+)?(-?[\d.]+)(deg|turn)/.exec(parts[0]), way = /^to\s+(.+)$/.exec(parts[0])?.[1];
            if (turn || way || /^(from|at)\s/.test(parts[0])) parts.shift();
            const stops = parts.map(stop => {
                const [name, ...places] = split(stop, " ");
                return { rgba: rgba(name, current ?? "#dfe0e2"), at: places.map(place => Number.parseFloat(place) / 100)[0] };
            }).filter(stop => stop.rgba) as { rgba: Rgba; at?: number; }[];
            if (!stops.length) continue;
            const first = stops[0], last = stops.at(-1)!;
            if (paint[1] === "conic") {
                out.push({ pie: hex(first.rgba), rest: hex(last.rgba), share: Math.min(1, Math.max(0, first.at ?? 0)) });
                continue;
            }
            const clear = (stop: Rgba, other: Rgba): Rgba => stop[3] ? stop : [other[0], other[1], other[2], 0];
            const angle = turn ? Number(turn[1]) * (turn[2] === "turn" ? 360 : 1) : way ? ({ "top": 0, "right": 90, "bottom": 180, "left": 270, "top right": 45, "right top": 45, "bottom right": 135, "right bottom": 135, "bottom left": 225, "left bottom": 225, "top left": 315, "left top": 315 } as Record<string, number>)[way] ?? 180 : 180;
            out.push({ gradient: { angle: (angle % 360 + 360) % 360, from: hex(clear(first.rgba, last.rgba)), to: hex(clear(last.rgba, first.rgba)), fromAt: first.at ?? 0, toAt: last.at ?? 1 } });
        } else {
            const found = split(layer, " ").map(part => rgba(part, current ?? "#dfe0e2")).find(Boolean);
            if (found && found[3]) out.push({ color: hex(found) });
        }
    }
    return out;
}

export function shadows(value: string | undefined, current?: string): any[] | undefined {
    if (!value || value === "none") return undefined;
    const found = split(value, ",").map(layer => {
        const parts = split(layer, " ");
        const numbers = parts.map(part => length(part)).filter(part => part !== undefined) as number[];
        const tint = parts.map(part => /^-?[\d.]+(px|em|rem)?$|^inset$/.test(part) ? undefined : rgba(part, current ?? "#dfe0e2")).find(Boolean);
        return numbers.length < 2 || tint?.[3] === 0 ? undefined : { x: numbers[0], y: numbers[1], blur: numbers[2] ?? 0, spread: numbers[3] ?? 0, color: hex(tint ?? rgba(current ?? "#dfe0e2", "#ffffff")!), ...parts.includes("inset") ? { inset: true } : {} };
    }).filter(Boolean);
    return found.length ? found : undefined;
}

/** #rrggbbaa for a colour. A gradient gives the middle of its stops, as Phoenix fills a box with one colour. */
export function color(value: string | undefined, current = "#dfe0e2"): string | undefined {
    if (!value || value === "none" || value === "inherit") return undefined;
    const solid = rgba(value, current);
    if (solid) return hex(solid);
    if (!value.includes("gradient(")) return split(value, " ").map(part => rgba(part, current)).filter(Boolean).map(found => hex(found!))[0];
    const layers = split(value, ",").map(layer => /gradient\((.*)\)/.exec(layer)?.[1]).filter(Boolean) as string[];
    const stops = split(layers.at(-1) ?? "", ",").map(stop => rgba(stop.replace(/\s+[-\d.]+(%|px).*$/, ""), current)).filter(Boolean) as Rgba[];
    if (!stops.length) return undefined;
    return hex([0, 1, 2, 3].map(i => stops.reduce((sum, stop) => sum + stop[i], 0) / stops.length) as Rgba);
}

export { split };
