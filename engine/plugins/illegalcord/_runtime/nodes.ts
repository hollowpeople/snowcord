/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Turns rendered elements into the nodes Phoenix draws, and sends what is clicked or typed back to their handlers.

import { color, cssOn, layers, length, registerCss, shadows, split, type Style, styleOf, useThemeColors, useWidths, variables, pseudos, widths } from "./css";
import { servePicture } from "./pictures";
import { fakeEvent, type Host, Root } from "./react";

type Handler = (value?: string) => void;
type Sides = (number | string)[];
interface Drawing { actions: Map<string, Handler>; hosts: Map<string, Host>; }

const INLINE = /^inline$/;
const VOID_TAGS = /^(br|script|style|template|option|source|track|title|defs|canvas|audio|video|head|meta)$/;
const SHAPES = /^(path|circle|rect|ellipse|line|polyline|polygon|g|defs|clipPath|mask|use|linearGradient|radialGradient|stop|text|tspan)$/;

const isHidden = (style: Style) => style.display === "none" || style.visibility === "hidden" || style.visibility === "collapse";
const px = (style: Style, name: string) => length(style[name], Number.parseFloat(style["font-size"]));

function size(style: Style, name: string): number | string | undefined {
    const value = style[name];
    if (!value) return undefined;
    if (/^-?[\d.]+%$/.test(value)) return value;
    if (/^(100(vw|vh|dvh)|-webkit-fill-available|stretch)$/.test(value)) return "100%";
    const both = /^min\((.*)\)$/.exec(value);
    if (both && value.includes("%")) return "100%";
    return px(style, name);
}

function sides(style: Style, prefix: string, suffix = ""): Sides | undefined {
    const found = ["top", "right", "bottom", "left"].map(side => {
        const name = prefix ? `${prefix}-${side}${suffix}` : side;
        return /%$/.test(style[name] ?? "") && !suffix ? style[name] : px(style, name) ?? 0;
    });
    return found.some(side => side !== 0) ? found : undefined;
}

/** An element's children with what its stylesheet draws before and after them. */
function kids(host: Host): (Host | string)[] {
    if (!pseudos || host.pseudo) return host.children;
    const { display = "" } = styleOf(host);
    const extra = ["before", "after"].map(pseudo => {
        const made: Host = { tag: "span", props: {}, children: [], parent: host, path: `${host.path}:${pseudo}`, pseudo };
        const style = styleOf(made);
        const content = /^"([^"]*)"|^'([^']*)'|^attr\(([\w-]+)\)/.exec(style.content ?? "");
        if (!content) return [];
        const text = content[3] ? String(host.props[content[3]] ?? "") : (content[1] ?? content[2]).replace(/\\([\da-f]{1,6}) ?/gi, (_, code) => String.fromCodePoint(parseInt(code, 16)));
        if (text) made.children.push(text);
        if (/flex|grid/.test(display) || /absolute|fixed/.test(style.position ?? "")) style.display = "block";
        return text || !INLINE.test(style.display ?? "") ? [made] : [];
    });
    return [...extra[0], ...host.children, ...extra[1]];
}

const outer = new WeakMap<Host, number | false>();
/** How wide an element ends up, where that can be told before Phoenix lays it out. */
function widthOf(host: Host): number | undefined {
    const known = outer.get(host);
    if (known !== undefined) return known || undefined;
    outer.set(host, false);
    const style = styleOf(host);
    const find = (): number | undefined => {
        const own = px(style, "width");
        if (own !== undefined) return own;
        if (!host.parent) return widths.container;
        const inside = innerWidth(host.parent);
        if (inside === undefined || /absolute|fixed/.test(style.position ?? "")) return undefined;
        if (/%$/.test(style.width ?? "")) return inside * Number.parseFloat(style.width) / 100;
        const above = styleOf(host.parent), em = Number.parseFloat(above["font-size"]);
        const others = host.parent.children.filter(child => typeof child === "object" && child !== host && !isHidden(styleOf(child))) as Host[];
        if (/grid/.test(above.display ?? "")) {
            const tracks = columns(above, inside, others.length + 1);
            if (!tracks || tracks.length < 2 || /1\s*\/\s*-1/.test(style["grid-column"] ?? "")) return inside;
            const fixed = tracks.map(track => /fr/.test(track) ? 0 : trackWidth(track));
            if (fixed.includes(undefined)) return undefined;
            const shares = tracks.map(track => /fr/.test(track) ? Number(/([\d.]*)fr/.exec(track)![1] || 1) : 0);
            const at = host.parent.children.filter(child => typeof child === "object").indexOf(host) % tracks.length;
            const free = inside - (length(above["column-gap"], em) ?? 0) * (tracks.length - 1) - fixed.reduce((sum, one) => sum! + one!, 0)!;
            return fixed[at] || free * shares[at] / shares.reduce((sum, one) => sum + one, 0);
        }
        if (/flex/.test(above.display ?? "") && !above["flex-direction"]?.startsWith("column")) {
            if (!(Number(style["flex-grow"]) > 0)) return px(style, "flex-basis");
            const taken = others.map(other => { const its = styleOf(other); return Number(its["flex-grow"]) > 0 ? undefined : px(its, "width") ?? px(its, "flex-basis"); });
            return taken.includes(undefined) ? undefined : inside - taken.reduce((sum, one) => sum! + one!, 0)! - (length(above["column-gap"], em) ?? 0) * others.length;
        }
        if (INLINE.test(style.display ?? "") || /^(center|flex-start|flex-end|start|end)$/.test(/flex/.test(above.display ?? "") ? above["align-items"] ?? "" : "")) return undefined;
        return inside - (px(style, "margin-left") ?? 0) - (px(style, "margin-right") ?? 0);
    };
    const most = px(style, "max-width");
    let found = find();
    if (found !== undefined && most !== undefined) found = Math.min(found, most);
    outer.set(host, found ?? false);
    return found;
}
function innerWidth(host: Host): number | undefined {
    const whole = widthOf(host), style = styleOf(host);
    return whole === undefined ? undefined : whole - ["padding-left", "padding-right", "border-left-width", "border-right-width"].reduce((sum, name) => sum + (px(style, name) ?? 0), 0);
}

const ALIGN: Record<string, string> = {
    "flex-start": "start", "start": "start", "left": "start", "flex-end": "end", "end": "end", "right": "end", "center": "center", "stretch": "stretch", "normal": "stretch",
    "baseline": "baseline", "space-between": "between", "space-around": "around", "space-evenly": "evenly",
};

/** How far down a box was moved, which its margins then hold. */
const moved = new WeakMap<object, number>();

function shell(host: Host, style: Style): any {
    const node: any = {};
    const set = (key: string, value: any) => { if (value !== undefined) node[key] = value; };
    set("width", size(style, "width"));
    set("height", size(style, "height"));
    const ratio = /^([\d.]+)(?:\s*\/\s*([\d.]+))?$/.exec(style["aspect-ratio"] ?? "");
    if (ratio) {
        const share = Number(ratio[1]) / Number(ratio[2] ?? 1);
        const wide = typeof node.width === "number" ? node.width : widthOf(host);
        if (typeof node.height === "number") node.width ??= node.height * share;
        else if (wide) Object.assign(node, { height: wide / share, shrink: 0 });
    }
    const least = /^min\(.*\)$/.test(style.width ?? "") && style.width.includes("%") ? px(style, "width") : undefined;
    if (least !== undefined) Object.assign(node, { width: "100%", maxWidth: least });
    set("minWidth", size(style, "min-width"));
    set("minHeight", size(style, "min-height"));
    set("maxWidth", size(style, "max-width"));
    set("maxHeight", size(style, "max-height"));
    set("padding", sides(style, "padding"));
    set("margin", sides(style, "margin"));
    set("alignSelf", ALIGN[style["align-self"]]);
    if (style["flex-grow"]) node.grow = Number(style["flex-grow"]);
    if (style["flex-shrink"] && !ratio) node.shrink = Number(style["flex-shrink"]);
    if (style["flex-basis"] && style["flex-basis"] !== "auto") set("basis", /%$/.test(style["flex-basis"]) ? Number.parseFloat(style["flex-basis"]) ? style["flex-basis"] : 0 : px(style, "flex-basis"));
    const radius = split(style["border-radius"] ?? "", " ")[0];
    if (radius) set("radius", radius === "50%" ? 999 : length(radius));
    const corners = node.radius ? { radius: node.radius } : {};
    const cover = { type: "box", absolute: true, inset: [0, 0, 0, 0], ...corners, children: [] };
    const behind: any[] = [];
    for (const layer of [...layers(style["background-color"], style.color), ...layers(style["background-gradient"], style.color)]) {
        const bare = !behind.length && !node.gradient;
        if ("color" in layer) bare && !node.background ? node.background = layer.color : behind.push({ ...cover, background: layer.color });
        else if ("gradient" in layer) bare && !node.background ? node.gradient = layer.gradient : behind.push({ ...cover, gradient: layer.gradient });
        else if ("url" in layer) behind.push({ ...cover, type: "picture", src: servePicture(layer.url), width: "100%", height: "100%", children: undefined });
        else {
            node.background = layer.rest;
            const side = typeof node.width === "number" ? node.width : 0, turn = layer.share * Math.PI * 2;
            const edge = `${50 + 50 * Math.sin(turn)} ${50 - 50 * Math.cos(turn)}`;
            const body = layer.share >= 0.999 ? '<circle cx="50" cy="50" r="50" fill="#fff"/>' : `<path d="M50 50V0A50 50 0 ${layer.share > 0.5 ? 1 : 0} 1 ${edge}Z" fill="#fff"/>`;
            if (side && layer.share > 0.001) behind.push({ type: "vector", absolute: true, inset: [0, 0, 0, 0], width: side, height: side, viewBox: "0 0 100 100", color: layer.pie, body });
        }
    }
    const border = sides(style, "border", "-width");
    if (border) {
        node.border = border;
        // Phoenix gives a box one border colour, so a side in another one is a strip of its own.
        const names = ["top", "right", "bottom", "left"];
        const tints = names.map((side, i) => border[i] ? color(style[`border-${side}-color`], style.color) ?? color(style.color) : undefined);
        const shown = tints.filter(tint => tint && !tint.endsWith("00"));
        const main = shown.toSorted((a, b) => shown.filter(tint => tint === b).length - shown.filter(tint => tint === a).length)[0] ?? "#00000000";
        node.borderColor = main;
        if (/dashed|dotted/.test(style["border-line"] ?? "")) node.dashed = true;
        tints.forEach((tint, i) => {
            const thick = Number(border[i]);
            if (!thick || tint === main) return;
            const padding = node.padding ??= [0, 0, 0, 0], round = Math.min(Number(node.radius ?? 0), 24);
            const bend = Math.max(0, round - Math.sqrt(Math.max(0, round * round - (round - thick) ** 2)));
            border[i] = 0;
            if (typeof padding[i] === "number") padding[i] += thick;
            if (tint && !tint.endsWith("00")) behind.push({ type: "box", absolute: true, ...i % 2 ? { inset: [bend, i === 1 ? 0 : null, bend, i === 3 ? 0 : null], width: thick } : { inset: [i === 0 ? 0 : null, bend, i === 2 ? 0 : null, bend], height: thick }, radius: bend ? thick / 2 : 0, background: tint, children: [] });
        });
    }
    const move = /translate(X|Y|3d)?\(\s*([^,)]+)(?:,\s*([^,)]+))?/.exec(style.transform ?? "");
    if (move) {
        const step = (value: string | undefined, side: any) => /%$/.test(value ?? "") ? typeof side === "number" ? side * Number.parseFloat(value!) / 100 : 0 : length(value, Number.parseFloat(style["font-size"])) ?? 0;
        const x = move[1] === "Y" ? 0 : step(move[2], node.width), y = move[1] === "Y" ? step(move[2], node.height) : step(move[3], node.height);
        // Moving a box leaves the space it takes where it was.
        const shift = (list: any[], signs: number[]) => list.map((side, i) => typeof side === "number" ? side + signs[i] : side);
        if (x || y) node.absolute ? node.inset = shift(node.inset ?? [0, null, null, 0], [y, -x, -y, x]) : moved.set(node.margin = shift(node.margin ?? [0, 0, 0, 0], [y, -x, -y, x]), y);
    }
    const shade = shadows(style["box-shadow"], style.color);
    if (shade) node.shadow = shade;
    if (behind.length) node.behind = behind;
    if (/hidden|clip/.test(style["overflow-x"] ?? "") || /hidden|clip/.test(style["overflow-y"] ?? "")) node.clip = true;
    const opacity = Number(style.opacity ?? 1);
    if (opacity < 1) node.opacity = Math.max(0, opacity);
    if (style.position === "absolute" || style.position === "fixed") {
        node.absolute = true;
        const inset = sides(style, "") ?? [0, 0, 0, 0];
        node.inset = ["top", "right", "bottom", "left"].map((side, i) => style[side] === undefined || style[side] === "auto" ? null : inset[i]);
    }
    return node;
}

function label(text: string, style: Style): any {
    const size = Number.parseFloat(style["font-size"]);
    const upper = style["text-transform"];
    const shown = upper === "uppercase" ? text.toUpperCase() : upper === "lowercase" ? text.toLowerCase() : upper === "capitalize" ? text.replace(/(^|\s)\S/g, c => c.toUpperCase()) : text;
    const weight = style["font-weight"] === "bold" ? 700 : Number(style["font-weight"]) || 400;
    const height = style["line-height"];
    const line = !height || height === "normal" ? undefined : /^[\d.]+$/.test(height) ? Number(height) * size : /%$/.test(height) ? Number.parseFloat(height) / 100 * size : length(height, size);
    return {
        type: "label", text: shown, size, weight, color: color(style.color) ?? "text",
        ...line ? { lineHeight: line } : {},
        ...style["white-space"] === "nowrap" ? { nowrap: true } : {},
        ...style["text-overflow"] === "ellipsis" ? { ellipsis: true, nowrap: true } : {},
        ...style["font-family"]?.match(/mono|code|consol/i) ? { mono: true } : {},
    };
}

function columns(style: Style, inside?: number, count = 1): string[] | undefined {
    const template = style["grid-template-columns"];
    if (!template || template === "none") return undefined;
    const repeat = /^repeat\(\s*(\d+|auto-fit|auto-fill)\s*,\s*(.*)\)$/.exec(template);
    if (repeat) {
        if (/^\d+$/.test(repeat[1])) return Array.from({ length: Number(repeat[1]) }, () => repeat[2]);
        const least = /minmax\(\s*(min\([^)]*\)|[^,]+)/.exec(repeat[2])?.[1] ?? repeat[2];
        const size = length(least) ?? (/([\d.]+)px/.exec(least) ? Number(/([\d.]+)px/.exec(least)![1]) : 200);
        const gap = length(style["column-gap"], Number.parseFloat(style["font-size"])) ?? 0;
        const fit = Math.max(1, Math.floor(((inside ?? widths.container) + gap) / (size + gap)));
        return Array.from({ length: repeat[1] === "auto-fit" ? Math.min(fit, Math.max(1, count)) : fit }, () => /minmax\(.*,\s*([^,]+)\)$/.exec(repeat[2])?.[1] ?? repeat[2]);
    }
    return split(template, " ");
}

/** A column's own width: `minmax(200px, 260px)` grows to its second one when there is room. */
const trackWidth = (value: string) => length(value) ?? length(/^minmax\([^,]+,\s*([^)]+)\)$/.exec(value)?.[1]);

function track(node: any, value: string) {
    const fraction = /([\d.]*)fr/.exec(value);
    if (fraction) return { ...node, grow: Number(fraction[1] || 1), shrink: 1, basis: 0, minWidth: node.minWidth ?? 0, width: undefined };
    const fixed = trackWidth(value);
    if (fixed !== undefined && value.startsWith("minmax")) return { ...node, width: fixed, minWidth: length(/\(([^,]+)/.exec(value)![1]) ?? 0, shrink: 1 };
    return fixed === undefined ? { ...node, shrink: node.shrink ?? 0 } : { ...node, width: fixed, shrink: 0 };
}

const escape = (value: any) => String(value).replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");
const SVG_NAMES: Record<string, string> = { fillRule: "fill-rule", clipRule: "clip-rule", strokeWidth: "stroke-width", strokeLinecap: "stroke-linecap", strokeLinejoin: "stroke-linejoin", strokeMiterlimit: "stroke-miterlimit", strokeDasharray: "stroke-dasharray", strokeDashoffset: "stroke-dashoffset", fillOpacity: "fill-opacity", strokeOpacity: "stroke-opacity" };
const SVG_KEPT = /^(d|cx|cy|r|rx|ry|x|y|x1|x2|y1|y2|width|height|points|transform|opacity|fill|stroke|fill-rule|clip-rule|stroke-width|stroke-linecap|stroke-linejoin|stroke-miterlimit|stroke-dasharray|stroke-dashoffset|fill-opacity|stroke-opacity)$/;

/** Phoenix tints a whole shape with one colour, so a drawing's own colours become that tint. */
function vector(host: Host, style: Style): any {
    let tint: string | undefined;
    const paint = (value: any) => {
        const text = variables(String(value), style);
        if (text === "none" || text === "transparent") return "none";
        if (text !== "currentColor") tint ??= color(text, style.color);
        return "#fff";
    };
    const attributes = (part: Host) => Object.entries(part.props).map(([key, value]) => {
        const name = SVG_NAMES[key] ?? key;
        if (!SVG_KEPT.test(name) || value == null || typeof value === "object") return "";
        return ` ${name}="${escape(name === "fill" || name === "stroke" ? paint(value) : value)}"`;
    }).join("");
    const draw = (part: Host | string): string => typeof part === "string" || !SHAPES.test(part.tag) || /^(defs|clipPath|mask|use|text|tspan|linearGradient|radialGradient|stop)$/.test(part.tag) ? "" :
        `<${part.tag}${attributes(part)}>${part.children.map(draw).join("")}</${part.tag}>`;
    const outer = ["fill", "stroke", "strokeWidth", "strokeLinecap", "strokeLinejoin"].filter(name => host.props[name] !== undefined)
        .map(name => ` ${SVG_NAMES[name] ?? name}="${escape(name === "fill" || name === "stroke" ? paint(host.props[name]) : host.props[name])}"`).join("");
    const body = `<g${outer}>${host.children.map(draw).join("")}</g>`;
    const em = Number.parseFloat(style["font-size"]);
    const width = px(style, "width") ?? length(String(host.props.width ?? ""), em) ?? 24;
    const height = px(style, "height") ?? length(String(host.props.height ?? ""), em) ?? width;
    return { ...shell(host, style), type: "vector", width, height, body, viewBox: host.props.viewBox ?? `0 0 ${width} ${height}`, color: tint ?? color(style.color) };
}

function textOf(node: Host | string): string {
    return typeof node === "string" ? node : node.tag === "br" ? "\n" : node.children.map(textOf).join("");
}

export class Surface {
    private root: Root;
    private drawing: Drawing = { actions: new Map(), hosts: new Map() };
    private last?: { host: Host; at: number; };

    constructor(element: any, changed: () => void) { this.root = new Root(element, changed); }

    set element(element: any) { this.root.element = element; }
    set page(page: boolean) { this.root.page = page; }

    render(width = 720): any {
        const window = (equicord as any).overlay?.viewport?.();
        useThemeColors(window?.colors);
        useWidths(width, window?.width, window?.height);
        const host = this.root.render();
        const drawing: Drawing = this.drawing = { actions: new Map(), hosts: new Map() };
        host.props = { style: { display: "flex", flexDirection: "column", width: "100%" } };
        const node = finish(draw(host, drawing));
        if (!node) return { type: "box", children: [] };
        narrowest(node);
        return node;
    }

    action(action: string, value?: string) {
        const { actions, hosts } = this.drawing;
        const handler = actions.get(action);
        const host = hosts.get(action);
        if (host && value === undefined) {
            // A press reaches the box and then the ones around it. The event below has already bubbled through those.
            if (this.last && Date.now() - this.last.at < 60) {
                for (let inner: Host | undefined = this.last.host.parent; inner; inner = inner.parent) if (inner.path === host.path && inner.tag === host.tag) return;
            }
            this.last = { host, at: Date.now() };
        }
        acting = this.root;
        try { handler?.(value); } catch (err) { console.error(err); } finally { acting = undefined; }
    }

    close() { this.root.close(); }
}

/**
 * How narrow a node can get, as CSS works it out: down to its longest word. Phoenix takes a whole line of text for that, so
 * what holds text that wraps is told here, or it would push its neighbours out of the box instead of wrapping.
 */
function narrowest(node: any): { least: number; wraps: boolean; } {
    const { type, padding, border } = node;
    const sides = [1, 3].reduce((sum, side) => sum + (typeof padding?.[side] === "number" ? padding[side] : 0) + (border?.[side] ?? 0), 0);
    let least = 0, wraps = false;
    if (type === "label") {
        const text = String(node.text ?? ""), wide = (part: string) => part.length * (node.size ?? 14) * 0.58;
        wraps = !node.nowrap && /\S\s+\S/.test(text);
        least = node.ellipsis ? 0 : wraps ? Math.max(...text.split(/\s+/).map(wide)) : wide(text);
    } else if (type === "box") {
        const row = !node.column && !node.wrap;
        const inside = (node.children ?? []).filter((child: any) => !child.absolute).map((child: any) => {
            const its = narrowest(child);
            wraps ||= its.wraps;
            // Without stretching, only its line of text would limit it.
            if (its.wraps && !row && child.width === undefined) child.maxWidth ??= "100%";
            return its.least + [1, 3].reduce((sum, side) => sum + (typeof child.margin?.[side] === "number" ? child.margin[side] : 0), 0);
        });
        least = row ? inside.reduce((sum: number, its: number) => sum + its, 0) + (node.columnGap ?? 0) * Math.max(0, inside.length - 1) : Math.max(0, ...inside);
    } else {
        node.children?.forEach(narrowest);
        return { least: typeof node.width === "number" ? node.width : type === "scroll" ? 0 : 60, wraps: type === "scroll" };
    }
    if (typeof node.width === "number") return { least: node.shrink === 0 ? node.width : Math.min(node.width, least + sides), wraps: false };
    least += sides;
    if (wraps && node.minWidth === undefined && node.shrink !== 0) node.minWidth = Math.ceil(Math.min(least, 480));
    return { least: typeof node.minWidth === "number" ? node.minWidth : least, wraps };
}

/** Puts what is painted behind a box's children in front of them in the list, once the children are settled. */
function finish(node: any): any {
    if (!node) return node;
    const { behind, ...rest } = node;
    const children = node.children?.map(finish);
    if (!behind) return children ? { ...rest, children } : rest;
    if (node.type === "box") return { ...rest, children: [...behind, ...children ?? []] };
    if (node.type === "label" || node.type === "vector" || node.type === "picture") return rest;
    return rest;
}

/** Runs onClick of the pressed element and then of each one around it. */
function press(host: Host) {
    const event = fakeEvent(host);
    for (let at: Host | undefined = host; at && !event.stopped; at = at.parent) {
        const { props } = at;
        if (props.disabled) break;
        event.currentTarget = at === host ? event.target : fakeEvent(at).target;
        props.onMouseDown?.(event);
        props.onClick?.(event);
        if (at.tag === "a" && props.href && !event.defaultPrevented) equicord.native.openExternal(String(props.href));
        const toggled = at.tag === "input" ? at : at.tag === "label" && !event.defaultPrevented ? toggle(at) : undefined;
        if (toggled) {
            flip(toggled);
            break;
        }
        if (at.tag === "summary") {
            const details = at.parent!;
            open.set(details.path, !(open.get(details.path) ?? !!details.props.open));
            acting?.schedule();
            details.props.onToggle?.({ ...fakeEvent(details), currentTarget: { open: open.get(details.path) }, target: { open: open.get(details.path) } });
            break;
        }
    }
}
const open = new Map<string, boolean>();
/** Whose press is being handled: opening a section has to draw it again. */
let acting: Root | undefined;

function toggle(host: Host): Host | undefined {
    for (const child of host.children) {
        if (typeof child === "string") continue;
        if (child.tag === "input" && /^(checkbox|radio)$/.test(child.props.type)) return child;
        const inner = toggle(child);
        if (inner) return inner;
    }
}

function flip(input: Host) {
    if (input.props.disabled) return;
    const checked = input.props.type === "radio" ? true : !input.props.checked;
    const event = fakeEvent(input, input.props.value, checked);
    event.type = "change";
    input.props.onChange?.(event);
}

function clickable(host: Host): boolean {
    const { props, tag } = host;
    if (props.disabled) return false;
    return !!(props.onClick || props.onMouseDown || tag === "summary" || tag === "a" && props.href || tag === "label" && toggle(host));
}

function draw(host: Host, drawing: Drawing): any {
    const { tag, props } = host;
    if (VOID_TAGS.test(tag)) return null;
    const style = styleOf(host);
    if (isHidden(style) || props.hidden) return null;
    if (tag === "svg") return withClick(vector(host, style), host, drawing);
    if (tag === "img") return withClick(picture(host, style), host, drawing);
    if (tag === "input" || tag === "textarea" || tag === "select") return field(host, style, drawing);
    if (tag.startsWith("phoenix-")) return { ...props.node, ...shell(host, style) };
    const node = { ...shell(host, style), type: "box" } as any;

    let children = kids(host);
    if (tag === "details") {
        const shown = open.get(host.path) ?? !!props.open;
        if (!shown) children = children.filter(child => typeof child === "object" && child.tag === "summary");
    }
    const display = style.display ?? "block";
    const flex = /flex/.test(display), grid = /grid/.test(display);
    const items: any[] = [], blocks = new Set<any>();
    let run: (Host | string)[] = [];
    const flush = () => {
        const drawn = inline(run, style, drawing);
        run = [];
        if (drawn) items.push(drawn);
    };
    for (const child of children) {
        if (typeof child === "string") {
            run.push(child);
            continue;
        }
        const inner = styleOf(child);
        if (!flex && !grid && !VOID_TAGS.test(child.tag) && INLINE.test(inner.display ?? "") || child.tag === "br") {
            run.push(child);
            continue;
        }
        flush();
        const drawn = draw(child, drawing);
        if (drawn) items.push(drawn);
        if (drawn && !flex && !grid && !drawn.absolute && !/^inline/.test(inner.display ?? "")) blocks.add(drawn);
    }
    flush();
    if (style["flex-direction"]?.endsWith("reverse")) items.reverse();

    const em = Number.parseFloat(style["font-size"]);
    const rowGap = length(style["row-gap"], em), columnGap = length(style["column-gap"], em);
    const line = !flex && !grid && items.length > 1 && children.every(child => typeof child === "string" || /^inline/.test(styleOf(child).display ?? ""));
    if (flex || line) {
        node.column = flex && !!style["flex-direction"]?.startsWith("column");
        node.align = line ? "center" : ALIGN[style["align-items"]] ?? "stretch";
        node.justify = ALIGN[style["justify-content"]] ?? (style["text-align"] === "center" && line ? "center" : "start");
        if (line || style["flex-wrap"]?.startsWith("wrap")) node.wrap = true;
        if (line) node.columnGap = 4;
        if (rowGap) node.rowGap = rowGap;
        if (columnGap) node.columnGap = columnGap;
        node.children = items;
    } else if (grid) {
        const tracks = columns(style, innerWidth(host), items.length);
        const align = ALIGN[style["align-items"]] ?? "stretch";
        if (tracks && tracks.length > 1) {
            const rows: any[] = [];
            const spans = children.filter(child => typeof child === "object").map(child => styleOf(child as Host)["grid-column"] ?? "");
            let row: any[] = [], used = 0;
            items.forEach((item, i) => {
                const span = /1\s*\/\s*-1/.test(spans[i] ?? "") ? tracks.length : Math.min(tracks.length, Number(/span (\d+)/.exec(spans[i] ?? "")?.[1] ?? 1));
                if (used + span > tracks.length) {
                    rows.push(row);
                    row = [];
                    used = 0;
                }
                row.push(span === tracks.length ? { ...item, grow: 1, basis: 0, minWidth: 0 } : track(item, tracks[used]));
                used += span;
            });
            // Empty cells keep the last row's columns in line with the ones above.
            while (rows.length && used < tracks.length) row.push(track({ type: "box", children: [] }, tracks[used++]));
            if (row.length) rows.push(row);
            Object.assign(node, { column: true, align: "stretch", rowGap });
            node.children = rows.map(children => ({ type: "box", align, columnGap, children }));
        } else {
            const center = ALIGN[style["justify-items"]] === "center";
            Object.assign(node, { column: true, align: center ? "center" : "stretch", justify: ALIGN[style["align-content"]] ?? (ALIGN[style["align-items"]] === "center" ? "center" : "start"), rowGap });
            node.children = items;
        }
    } else {
        node.column = true;
        const text = style["text-align"];
        node.align = text === "center" ? "center" : text === "right" || text === "end" ? "end" : "stretch";
        merge(host, style, node, items, blocks);
        node.children = items;
    }
    if (tag === "summary" && !/flex|grid|none/.test(`${display} ${style["list-style"] ?? ""} ${style["list-style-type"] ?? ""}`)) {
        const side = em * 0.75, down = open.get(host.parent!.path) ?? host.parent!.props.open;
        node.children = [{ type: "box", align: "center", columnGap: em * 0.35, children: [{ type: "vector", width: side, height: side, viewBox: "0 0 12 12", body: `<path d="${down ? "M1 2h10L6 10z" : "M2 1v10l8-5z"}" fill="#fff"/>`, color: color(style.color) }, ...node.children] }];
    }
    if (host.parent && props.width && node.width === undefined && /^\d+$/.test(String(props.width))) node.width = Number(props.width);

    // A box that scrolls is a scroll node inside its own shell.
    if (/auto|scroll/.test(style["overflow-y"] ?? "") && (node.maxHeight ?? node.height ?? style["flex-grow"]) !== undefined) {
        const tall = [node.maxHeight, node.height].find(value => typeof value === "number");
        const { children: inner, column, align, justify, rowGap, columnGap, wrap, padding, ...frame } = node;
        const content = { type: "box", column, align, justify, rowGap, columnGap, wrap, padding, children: inner };
        const scroll = { type: "scroll", id: host.path, gap: 0, ...tall ? { maxHeight: tall } : { maxHeight: 520 }, flexGrow: 1, children: [content] };
        return withClick({ ...frame, type: "box", column: true, align: "stretch", children: [scroll] }, host, drawing);
    }
    const turned = /rotate\((-?[\d.]+)deg\)/.exec(style.transform ?? "");
    if (turned && !node.children.length && node.border && typeof node.width === "number" && typeof node.height === "number") {
        // A turned corner made of two borders is an arrow.
        const { width, height, border, borderColor, background, padding, behind, ...rest } = node;
        const [w, h] = [width, height], thick = Math.max(...border), half = thick / 2;
        const lines = [`M${half} ${half}H${w - half}`, `M${w - half} ${half}V${h - half}`, `M${w - half} ${h - half}H${half}`, `M${half} ${h - half}V${half}`].filter((_, i) => border[i]);
        return withClick({ ...rest, type: "vector", width: w, height: h, viewBox: `0 0 ${w} ${h}`, color: borderColor, children: undefined, body: `<g transform="rotate(${turned[1]} ${w / 2} ${h / 2})" fill="none" stroke="#fff" stroke-width="${thick}" stroke-linecap="square">${lines.map(line => `<path d="${line}"/>`).join("")}</g>` }, host, drawing);
    }
    // What the page scrolls sideways is squeezed instead, as Phoenix's boxes only scroll down.
    if (/auto|scroll/.test(style["overflow-x"] ?? "")) {
        node.clip = true;
        const room = innerWidth(host);
        node.children = node.children.map((child: any) => typeof child.minWidth !== "number" ? child : room && child.minWidth > room ? { ...squeeze(child, room / child.minWidth), minWidth: 0, width: "100%" } : { ...child, minWidth: 0 });
    }
    // Plain wrappers with one child and no look of their own only add depth.
    if (tag !== "button" && node.children.length === 1 && Object.keys(node).every(key => /^(type|children|column|align|justify)$/.test(key)) && !clickable(host) && node.align !== "center" && node.align !== "end" && node.justify !== "center" && host.parent && node.column && !flex) return node.children[0];
    return withClick(node, host, drawing);
}

/** Margins that touch count once on a page: those of neighbours, and a box's own with its first and last child's. */
function merge(host: Host, style: Style, node: any, items: any[], blocks: Set<any>) {
    const flow = items.filter(item => !item.absolute);
    const shift = (item: any, side: number) => (moved.get(item.margin ?? item) ?? 0) * (side ? -1 : 1);
    const of = (item: any, side: number) => typeof item.margin?.[side] === "number" ? item.margin[side] - shift(item, side) : 0;
    const put = (item: any, side: number, value: number) => {
        const by = moved.get(item.margin ?? item);
        item.margin = (item.margin ?? [0, 0, 0, 0]).map((old: any, i: number) => i === side ? value + shift(item, side) : old);
        if (by) moved.set(item.margin, by);
    };
    for (let i = 1; i < flow.length; i++) {
        const [before, after] = [flow[i - 1], flow[i]];
        if (blocks.has(before) && blocks.has(after) && of(before, 2) > 0 && of(after, 0) > 0) put(after, 0, Math.max(0, of(after, 0) - of(before, 2)));
    }
    const outer = host.parent && styleOf(host.parent).display;
    if (!host.parent || /flex|grid/.test(outer ?? "") || /^inline|flow-root/.test(style.display ?? "") || node.absolute || node.clip || /auto|scroll/.test(`${style["overflow-x"]}${style["overflow-y"]}`)) return;
    for (const [side, item] of [[0, flow[0]], [2, flow.at(-1)]] as const) {
        if (!item || !blocks.has(item) || of(item, side) <= 0 || node.padding?.[side] || node.border?.[side] || side === 2 && node.height !== undefined) continue;
        put(node, side, Math.max(of(node, side), of(item, side)));
        put(item, side, 0);
    }
}

/** The same table with every column narrower by the same amount. */
function squeeze(node: any, by: number): any {
    const { children, width, minWidth, columnGap, ...rest } = node;
    const less = (value: any) => typeof value === "number" && value > 40 ? value * by : value;
    return { ...rest, ...width !== undefined && { width: less(width) }, ...minWidth !== undefined && { minWidth: less(minWidth) }, ...columnGap !== undefined && { columnGap: columnGap * by }, ...children && { children: children.map((child: any) => squeeze(child, by)) } };
}

function withClick(node: any, host: Host, drawing: Drawing) {
    if (host.props.onSlide) {
        // Where along the box the pointer is while it is held, from 0 to 1.
        node.slide = `s${drawing.actions.size}`;
        drawing.actions.set(node.slide, value => host.props.onSlide(Number(value)));
    }
    if (!clickable(host)) return node;
    const action = `p${host.path}|${host.tag}|${host.props.id ?? ""}`;
    let id = action;
    for (let i = 1; drawing.actions.has(id); i++) id = `${action}#${i}`;
    drawing.actions.set(id, () => press(host));
    drawing.hosts.set(id, host);
    node.action = id;
    node.hoverBackground = host.tag === "button" || host.props.role === "button" || host.props.className ? node.background && !node.background.startsWith("#97979f") ? shade(node.background) : "#97979f29" : undefined;
    return node;
}

/** The hover colour Discord gives a filled control: the same one, a step darker. */
function shade(hex: string) {
    const parts = hex.slice(1).match(/../g)!.map(pair => parseInt(pair, 16));
    return "#" + parts.map((part, i) => i === 3 ? part : Math.round(part * 0.86)).map(part => part.toString(16).padStart(2, "0")).join("");
}

function picture(host: Host, style: Style): any {
    const { src } = host.props;
    const node = shell(host, style);
    const width = px(style, "width") ?? (Number(host.props.width) || undefined);
    const height = px(style, "height") ?? (Number(host.props.height) || undefined);
    const side = width ?? height ?? 48;
    return { ...node, type: "picture", src: servePicture(String(src ?? "")), width: width ?? side, height: height ?? side, radius: Math.min(node.radius ?? 0, Math.max(width ?? side, height ?? side) / 2) };
}

/** Text and inline elements that share a line. One look gives one wrapping label, more give a wrapping row of words. */
function inline(run: (Host | string)[], style: Style, drawing: Drawing): any {
    const parts: any[] = [];
    let last = "", plain = true;
    const add = (text: string, style: Style, owner?: Host) => {
        if (!text) return;
        const node = label(text, style);
        const { text: shown, ...look } = node;
        const key = JSON.stringify(look) + (owner?.path ?? "");
        if (key === last && parts.length) parts.at(-1).text += shown;
        else parts.push(owner ? withClick(node, owner, drawing) : node);
        last = key;
    };
    const walk = (node: Host | string, style: Style, owner?: Host) => {
        if (typeof node === "string") return add(style["white-space"]?.startsWith("pre") ? node : node.replace(/\s+/g, " "), style, owner);
        if (node.tag === "br") return add("\n", style, owner);
        const inner = styleOf(node);
        if (isHidden(inner)) return;
        const pressed = clickable(node) ? node : owner;
        const boxed = inner["background-color"] || inner["background-gradient"] || sides(inner, "padding") || sides(inner, "border", "-width") || inner["border-radius"] || sides(inner, "margin");
        const complex = node.children.some(child => typeof child === "object" && !INLINE.test(styleOf(child).display ?? ""));
        if (boxed || complex) {
            last = "";
            plain = false;
            const saved = node.style!.display;
            node.style!.display = "inline-flex";
            if (!node.style!["align-items"]) node.style!["align-items"] = "center";
            const drawn = draw(node, drawing);
            node.style!.display = saved;
            if (drawn) parts.push(drawn);
            return;
        }
        for (const child of kids(node)) walk(child, inner, pressed);
    };
    for (const node of run) walk(node, style);
    if (plain) {
        while (parts.length && !parts[0].text.trim()) parts.shift();
        while (parts.length && !parts.at(-1).text.trim()) parts.pop();
        if (parts[0]) parts[0].text = parts[0].text.replace(/^[ \n]+/, "");
        if (parts.length) parts.at(-1).text = parts.at(-1).text.replace(/[ \n]+$/, "");
    } else {
        for (let i = parts.length - 1; i >= 0; i--) if (parts[i].type === "label" && !parts[i].text.trim()) parts.splice(i, 1);
    }
    if (!parts.length) return null;
    if (parts.length === 1) return lines(parts[0]);
    const words = parts.flatMap(part => part.type !== "label" || part.nowrap ? [part] : part.text.split(/(?<=\s)|(?=\n)/).filter((word: string) => word.trim()).map((word: string) => ({ ...part, text: word.trim() })));
    const shrunk = words.length > 160 ? parts : words;
    const size = Number.parseFloat(style["font-size"]);
    return { type: "box", wrap: true, align: "center", columnGap: size * 0.26, justify: style["text-align"] === "center" ? "center" : "start", children: shrunk };
}

const lines = (node: any) => node.type !== "label" || !node.text.includes("\n") ? node : {
    type: "box", column: true, align: "stretch", action: node.action,
    children: node.text.split("\n").slice(0, 400).map((text: string) => ({ ...node, action: undefined, text: text || " " })),
};

function field(host: Host, style: Style, drawing: Drawing): any {
    const { tag, props } = host;
    const type = props.type ?? "text";
    const action = `f${host.path}|${props.id ?? props.name ?? ""}`;
    const change = (value?: string) => {
        const event = fakeEvent(host, value ?? "");
        event.type = "change";
        props.onInput?.(event);
        props.onChange?.(event);
        props.onBlur?.(event);
    };
    const frame = { ...shell(host, style), padding: undefined, border: undefined, background: undefined, type: "box", align: "center" } as any;
    if (frame.width === undefined && !frame.grow) frame.width = "100%";
    if (tag === "select") {
        const options = host.children.flatMap(child => typeof child === "object" ? child.tag === "optgroup" ? child.children : [child] : []).filter(child => typeof child === "object") as Host[];
        drawing.actions.set(action, change);
        const above = host.parent && styleOf(host.parent);
        if (frame.width === "100%" && !style.width && /flex/.test(above?.display ?? "") && !above!["flex-direction"]?.startsWith("column")) {
            // Next to others it is as wide as its longest option.
            Object.assign(frame, { width: Math.min(260, Math.max(...options.map(option => textOf(option).length), 4) * 8 + 48), shrink: 0 });
        }
        return { ...frame, children: [{ type: "select", id: action, action, value: String(props.value ?? ""), disabled: !!props.disabled, options: options.map(option => ({ label: textOf(option), value: String(option.props.value ?? textOf(option)) })) }] };
    }
    if (type === "checkbox" || type === "radio") {
        // The original hides the real input under its own drawing.
        if (style.opacity === "0" || style.appearance === "none") return null;
        const on = !!props.checked;
        const node = {
            type: "box", width: 20, height: 20, shrink: 0, margin: sides(style, "margin") ?? (["margin-top", "margin-left"].some(side => side in style) ? undefined : [3, 3, 3, 4]), align: "center", justify: "center", radius: type === "radio" ? 10 : 4, border: [1, 1, 1, 1],
            borderColor: on ? "#5865f2" : "#97979f70", background: on ? "#5865f2" : "#00000001", children: on ? [type === "radio" ? { type: "box", width: 8, height: 8, radius: 4, background: "#ffffff", children: [] } :
                { type: "vector", width: 14, height: 14, body: "M21.7 5.3a1 1 0 0 1 0 1.4l-12 12a1 1 0 0 1-1.4 0l-6-6a1 1 0 1 1 1.4-1.4L9 16.58l11.3-11.3a1 1 0 0 1 1.4 0Z", color: "#ffffff" }] : [],
        } as any;
        drawing.actions.set(action, () => flip(host));
        drawing.hosts.set(action, host);
        if (!props.disabled) node.action = action;
        return node;
    }
    if (type === "file") return null;
    if (type === "range") {
        const min = Number(props.min ?? 0), max = Number(props.max ?? 100), step = Number(props.step ?? 1);
        const whole = step >= 1 && (max - min) / step <= 24;
        const markers = whole ? Array.from({ length: Math.floor((max - min) / step) + 1 }, (_, i) => min + i * step) : [min, max];
        drawing.actions.set(action, change);
        return { ...frame, children: [{ type: "slider", id: action, action, value: Number(props.value ?? min), markers, stickToMarkers: whole, disabled: !!props.disabled }] };
    }
    drawing.actions.set(action, value => {
        change(value);
        if (value?.includes("\n") && tag === "input") props.onKeyDown?.({ ...fakeEvent(host, value), key: "Enter" });
    });
    if (props.readOnly || props.disabled) return { ...shell(host, style), type: "box", width: frame.width, background: "#17171a", radius: 8, padding: [8, 12, 8, 12], children: [lines(label(String(props.value ?? props.placeholder ?? "") || " ", style))] };
    // The engine's shows the colour's code as well.
    if (type === "color") Object.assign(frame, { width: Math.max(typeof frame.width === "number" ? frame.width : 0, 150), height: undefined, shrink: 0 });
    return { ...frame, children: [{ type: type === "color" ? "color" : "input", id: action, action, value: String(props.value ?? props.defaultValue ?? ""), placeholder: props.placeholder, multiline: tag === "textarea", sensitive: type === "password" }] };
}

export { cssOn, registerCss };
