/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// What the browser does for style.css: timing functions, transitions, keyframes, colours and transforms.

import type { OverlayBox } from "@api/Overlay";

export type Ease = (progress: number) => number;

export function cubicBezier(x1: number, y1: number, x2: number, y2: number): Ease {
    const at = (a: number, b: number, t: number) => ((1 - 3 * b + 3 * a) * t + (3 * b - 6 * a)) * t * t + 3 * a * t;
    return progress => {
        if (progress <= 0) return 0;
        if (progress >= 1) return 1;
        let low = 0, high = 1, t = progress;
        for (let i = 0; i < 24; i++) {
            const x = at(x1, x2, t);
            if (Math.abs(x - progress) < 1e-5) break;
            if (x < progress) low = t;
            else high = t;
            t = (low + high) / 2;
        }
        return at(y1, y2, t);
    };
}

export const linear: Ease = progress => Math.min(1, Math.max(0, progress));
export const ease = cubicBezier(0.25, 0.1, 0.25, 1);
export const easeOut = cubicBezier(0, 0, 0.58, 1);
export const easeInOut = cubicBezier(0.42, 0, 0.58, 1);
export const spring = cubicBezier(0.16, 1, 0.3, 1);
export const bounce = cubicBezier(0.34, 1.56, 0.64, 1);

export const lerp = (from: number, to: number, progress: number) => from + (to - from) * progress;

/** `transition` on a set of numbers. The value starts moving when the target it is asked for changes. */
export class Transitions {
    private readonly values = new Map<string, { from: number; to: number; start: number; duration: number; timing: Ease; }>();
    running = false;

    constructor(private readonly clock: () => number) { }

    get(key: string, target: number, duration: number, timing: Ease, delay = 0): number {
        const now = this.clock();
        let value = this.values.get(key);
        if (!value) {
            value = { from: target, to: target, start: now, duration: 0, timing };
            this.values.set(key, value);
            return target;
        }
        const read = () => now >= value!.start + value!.duration ? value!.to
            : now <= value!.start ? value!.from
                : lerp(value!.from, value!.to, value!.timing((now - value!.start) / value!.duration));
        const current = read();
        if (value.to !== target) {
            value.from = current;
            value.to = target;
            value.start = now + delay;
            value.duration = duration;
            value.timing = timing;
            this.running ||= current !== target;
            return current;
        }
        this.running ||= now < value.start + value.duration;
        return current;
    }

    forget(prefix: string) {
        for (const key of [...this.values.keys()]) if (key.startsWith(prefix)) this.values.delete(key);
    }
}

type Rgba = [number, number, number, number];

function parse(color: string): Rgba {
    const hex = color.slice(1).padEnd(8, "f");
    return [0, 2, 4, 6].map(at => parseInt(hex.slice(at, at + 2), 16)) as Rgba;
}

const format = (color: number[]) => "#" + color.map(channel => Math.round(Math.min(255, Math.max(0, channel))).toString(16).padStart(2, "0")).join("");

/** `color-mix(in srgb, a share%, b)` */
export function mix(a: string, share: number, b: string): string {
    const [from, to] = [parse(b), parse(a)];
    const alpha = lerp(from[3], to[3], share);
    if (alpha === 0) return "#00000000";
    return format([0, 1, 2].map(i => (to[i] * to[3] * share + from[i] * from[3] * (1 - share)) / alpha).concat(alpha));
}

/** `rgb(... / alpha)` of an opaque or see-through colour, like mixing it with `transparent`. */
export function fade(color: string, alpha: number): string {
    const [r, g, b, a] = parse(color);
    return format([r, g, b, a * alpha]);
}

/** `transform: translate(x, y) scale(s)` around a point of the box, given in shares of its size. */
export function transform(box: OverlayBox, x: number, y: number, scale: number, originX = 0.5, originY = 0.5): OverlayBox {
    if (scale === 1) return { ...box, x: box.x + x, y: box.y + y };
    const grown = grow(box, scale);
    grown.x = box.x + x + box.width * (1 - scale) * originX;
    grown.y = box.y + y + box.height * (1 - scale) * originY;
    return grown;
}

function grow(box: OverlayBox, scale: number): OverlayBox {
    const grown: OverlayBox = { ...box, x: box.x * scale, y: box.y * scale, width: box.width * scale, height: box.height * scale };
    if (box.radius) grown.radius = box.shadow || box.cover ? box.radius : box.radius * scale;
    if (box.shadow) grown.drawnHeight = box.drawnHeight ?? box.height;
    if (box.fontSize) grown.fontSize = box.fontSize * scale;
    if (box.children) grown.children = box.children.map(child => grow(child, scale));
    return grown;
}
