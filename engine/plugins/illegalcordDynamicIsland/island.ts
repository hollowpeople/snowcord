/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The island's elements and style.css, laid out as boxes. Class names in comments are the ones in style.css.

import type { OverlayBox, OverlayShadow } from "@api/Overlay";

import { bounce, ease, easeInOut, easeOut, fade, lerp, linear, mix, spring, transform, Transitions } from "./css";
import { BRAND, GREEN, type IslandColor, RED, type Variables, variables, WHITE } from "./style";

export const IslandType = {
    ScreenShare: "screen-share",
    SoundCloud: "soundcloud",
    Spotify: "spotify",
    Voice: "voice"
} as const;

export type IslandType = typeof IslandType[keyof typeof IslandType];

export interface Track {
    id: string;
    name: string;
    artist: string;
    cover: string;
}

export interface WebTrack {
    title: string;
    artist: string;
    cover: string;
    playing: boolean;
}

export interface IslandNotification {
    avatarUrl: string;
    body: string;
    id: string;
    title: string;
}

export interface IslandState {
    color: IslandColor;
    theme: Record<string, string>;
    expanded: boolean;
    dragging: boolean;
    position: { x: number; y: number; } | null;
    notification: (IslandNotification & { shownAt: number; }) | null;
    islands: IslandType[];
    primary: IslandType | undefined;
    stream: { name: string; startedAt: number; viewers: number; } | null;
    track: Track | null;
    isPlaying: boolean;
    soundCloud: WebTrack | null;
    voice: { name: string; participants: number; muted: boolean; deafened: boolean; } | null;
}

export interface Pointer {
    x: number;
    y: number;
    inside: boolean;
    pressed: boolean;
}

export interface Frame {
    boxes: OverlayBox[];
    /** Where the island lies, for pointer hits. */
    bounds: { x: number; y: number; width: number; height: number; };
    /** Whether something moves, and whether only endless animations do. */
    moving: "no" | "loop" | "yes";
}

export type Action =
    | "stream-stop"
    | "spotify-previous" | "spotify-toggle" | "spotify-next"
    | "soundcloud-previous" | "soundcloud-toggle" | "soundcloud-next"
    | "voice-mute" | "voice-deafen" | "voice-disconnect";

interface Control {
    action: Action;
    label: string;
    glyph: string;
    active?: boolean;
    compact?: boolean;
    danger?: boolean;
    slashed?: boolean;
}

interface Hit {
    action: Action;
    label: string;
    x: number;
    y: number;
    size: number;
}

const GLYPHS = {
    island: "M12 3a9 9 0 1 0 9 9h-3a6 6 0 1 1-6-6V3Zm2 0v10.2a3 3 0 1 0 2 2.8V8h5V3h-7Z",
    screenShare: "M3 4h18a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2h-7v2h3v2H7v-2h3v-2H3a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Zm0 2v11h18V6H3Zm8 2 5 3.5-5 3.5V8Z",
    previous: "M6 5h2v14H6V5Zm3 7 9-7v14l-9-7Z",
    pause: "M6 5h4v14H6V5Zm8 0h4v14h-4V5Z",
    play: "M8 5v14l11-7L8 5Z",
    next: "M16 5h2v14h-2V5ZM6 5l9 7-9 7V5Z",
    stop: "M7 7h10v10H7V7Z",
    disconnect: "M5.5 12.5c4.3-2.2 8.7-2.2 13 0l-2 4-3-1v-2.1a9.8 9.8 0 0 0-3 0v2.1l-3 1-2-4ZM4 7.5A2.5 2.5 0 1 0 4 2.5a2.5 2.5 0 0 0 0 5Zm16 0a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z",
    microphone: "<path fill-rule=\"evenodd\" clip-rule=\"evenodd\" d=\"M14.99 11C14.99 12.66 13.66 14 12 14C10.34 14 9 12.66 9 11V5C9 3.34 10.34 2 12 2C13.66 2 15 3.34 15 5L14.99 11ZM12 16.1C14.76 16.1 17.3 14 17.3 11H19C19 14.42 16.28 17.24 13 17.72V21H11V17.72C7.72 17.23 5 14.41 5 11H6.7C6.7 14 9.24 16.1 12 16.1ZM12 4C11.2 4 11 4.66667 11 5V11C11 11.3333 11.2 12 12 12C12.8 12 13 11.3333 13 11V5C13 4.66667 12.8 4 12 4Z\"/><path fill-rule=\"evenodd\" clip-rule=\"evenodd\" d=\"M14.99 11C14.99 12.66 13.66 14 12 14C10.34 14 9 12.66 9 11V5C9 3.34 10.34 2 12 2C13.66 2 15 3.34 15 5L14.99 11ZM12 16.1C14.76 16.1 17.3 14 17.3 11H19C19 14.42 16.28 17.24 13 17.72V22H11V17.72C7.72 17.23 5 14.41 5 11H6.7C6.7 14 9.24 16.1 12 16.1Z\"/>",
    headphones: "M12 3a9 9 0 0 0-8.95 10h1.87a5 5 0 0 1 4.1 2.13l1.37 1.97a3.1 3.1 0 0 1-.17 3.78 2.85 2.85 0 0 1-3.55.74 11 11 0 1 1 10.66 0c-1.27.71-2.73.23-3.55-.74a3.1 3.1 0 0 1-.17-3.78l1.38-1.97a5 5 0 0 1 4.1-2.13h1.86A9 9 0 0 0 12 3Z",
};

/** `--shadow-high` */
const SHADOW_HIGH: OverlayShadow = { color: "#0000003d", y: 12, blur: 24 };
const SEE_THROUGH = "#00000000";

export function formatDurationMs(ms: number): string {
    const seconds = Math.max(0, Math.floor(ms / 1000));
    const parts = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60];
    if (!parts[0]) parts.shift();
    return parts.map((part, i) => i ? String(part).padStart(2, "0") : String(part)).join(":");
}

export function streamTimer(state: IslandState, now: number): string {
    return formatDurationMs(now - (state.stream?.startedAt ?? now));
}

/** About how wide a line of Discord's font is, for boxes that wrap their text. */
function textWidth(text: string, size: number): number {
    let units = 0;
    for (const char of text) units += "iIl.,:;'!|".includes(char) ? 0.27 : "mwMW@".includes(char) ? 0.87 : /[A-Z0-9]/.test(char) ? 0.63 : char === " " ? 0.25 : 0.54;
    return units * size;
}

export class Island {
    private now = 0;
    private readonly css = new Transitions(() => this.now);
    /** When each element with an entry animation last mounted, by key. */
    private readonly mounted = new Map<string, { id: string; at: number; }>();
    private hits: Hit[] = [];
    private hoveredAt = 0;
    private expandedAt = 0;
    private equalizerAt = 0;
    private equalizerTime = 0;
    private looping = false;
    private animating = false;

    /** What a press at a point does: a button, the summary's own click, or nothing on the panel. */
    hit(x: number, y: number, bounds: Frame["bounds"], summary: number): Action | "summary" | null {
        const button = this.hits.find(hit => Math.hypot(x - hit.x, y - hit.y) <= hit.size / 2);
        if (button) return button.action;
        const inside = x >= bounds.x && x < bounds.x + bounds.width && y >= bounds.y;
        return inside && y < bounds.y + summary ? "summary" : null;
    }

    hide() {
        this.css.forget("");
        this.mounted.clear();
        this.hits = [];
    }

    summaryHeight(state: IslandState): number {
        return (state.notification ? 46 : state.expanded ? 44 : 38) + 1;
    }

    private entered(element: string, id: string, duration: number): number {
        let entry = this.mounted.get(element);
        if (entry?.id !== id) {
            entry = { id, at: this.now };
            this.mounted.set(element, entry);
        }
        const age = this.now - entry.at;
        this.animating ||= age < duration;
        return age;
    }

    private loop(period: number, since: number, delay = 0): number {
        this.looping = true;
        return ((this.now - since - delay) % period + period) % period / period;
    }

    /** `box-shadow 400ms ease` between the shadows of two states. */
    private shadows(key: string, states: Record<string, OverlayShadow[]>, current: string, box: OverlayBox, duration: number, timing = ease): OverlayBox[] {
        return Object.keys(states).flatMap(name => {
            const opacity = this.css.get(`${key}/shadow/${name}`, name === current ? 1 : 0, duration, timing);
            return opacity > 0.002 && states[name].length ? [{ ...box, shadow: states[name], opacity }] : [];
        });
    }

    render(state: IslandState, view: { width: number; height: number; }, pointer: Pointer, now: number): Frame {
        this.now = now;
        this.css.running = this.looping = this.animating = false;
        this.hits = [];
        const v = variables(state.color, state.theme);
        const { css } = this;
        const { expanded, notification } = state;
        const idle = !state.islands.length;

        // .root, .root-expanded, .root-notification and the 760px media query
        const target = view.width <= 760 ? Math.min(360, view.width - 24)
            : notification ? Math.min(420, view.width - 360)
                : expanded ? Math.min(440, view.width - 320)
                    : Math.min(340, view.width - 420);
        const width = css.get("root/width", Math.max(260, target), 560, spring);
        const radius = css.get("root/radius", notification ? 18 : expanded ? 20 : 24, 480, spring);
        const inner = width - 2;

        const summary = this.summary(state, v, inner, pointer);
        const panel = this.panel(state, v, inner, summary.height);
        const height = summary.height + panel.height + 2;

        const centre = state.position ? Math.min(Math.max(state.position.x, width / 2 + 8), view.width - width / 2 - 8) : view.width / 2;
        const top = state.position ? Math.max(8, Math.min(state.position.y, view.height - height - 8)) : 40;
        const bounds = { x: centre - width / 2, y: top, width, height };

        const hovered = pointer.inside;
        if (hovered && !this.hoveredAt) this.hoveredAt = now;
        if (!hovered) this.hoveredAt = 0;
        if (expanded && !this.expandedAt) this.expandedAt = now;
        if (!expanded) this.expandedAt = 0;

        const sharing = state.primary === IslandType.ScreenShare;
        const glow = (blur: number, share: number): OverlayShadow => ({ color: fade(BRAND, share), blur });
        // :hover and .root-expanded come before .root-notification and .root-sharing, which are as specific as the latter.
        const outline = hovered ? "hover" : sharing ? "sharing" : notification ? "notification" : expanded ? "hover" : "plain";
        const drawnRadius = Math.round(radius / 2) * 2;
        const settled = Math.abs(height - Math.round(height)) < 0.01 && !css.running && !panel.moving;
        const rootShadows = this.shadows("root", {
            plain: [SHADOW_HIGH],
            hover: [SHADOW_HIGH, { color: v.borderStrong, spread: 1 }],
            notification: [SHADOW_HIGH, glow(28, 0.28)],
            sharing: [SHADOW_HIGH, glow(24, 0.18)],
        }, outline, {
            x: 0, y: 0, width, height, radius: settled ? radius : drawnRadius,
            drawnHeight: settled ? height : Math.max(40, Math.round(height / 4) * 4),
        }, state.dragging ? 0 : 400);

        const border = sharing ? mix(BRAND, 0.55, v.borderSubtle) : notification ? mix(BRAND, 0.65, v.borderSubtle) : v.borderSubtle;
        const children: OverlayBox[] = [];

        // ::before, the turning conic gradient behind the content
        const aurora = css.get("root/aurora", expanded ? 0.55 : 0, 500, ease);
        if (aurora > 0.004) {
            const degrees = Math.round(this.loop(8000, this.expandedAt || now) * 120) * 3 % 360;
            const full = Math.round(summary.height + panel.full);
            const sweep = (degrees: number, opacity: number): OverlayBox => ({
                x: 0, y: 0, width: Math.round(inner), height: full, opacity, radius: Math.max(0, radius - 1),
                conic: { degrees, stops: [[SEE_THROUGH, 0], [SEE_THROUGH, 0.36], [fade(BRAND, 0.42), 0.45], [fade(GREEN, 0.35), 0.52], [SEE_THROUGH, 0.61], [SEE_THROUGH, 1]] },
            });
            const stretched = (box: OverlayBox): OverlayBox => ({ ...box, height: height - 2 });
            // The next step loads unseen, so it is there when its turn comes.
            children.push(expanded ? sweep((degrees + 3) % 360, 0.003) : stretched(sweep(degrees, 0.003)), sweep(degrees, aurora));
            for (const child of children) if (child.height > height - 2) child.height = height - 2;
        }

        children.push(...summary.boxes, ...panel.boxes);
        if (notification) children.push(...this.progress(notification.shownAt, inner, height - 2));

        // ::after, the shine that crosses the island when the pointer enters
        const shine = hovered ? (now - this.hoveredAt) / 900 : 1;
        if (shine < 1) {
            this.animating = true;
            const at = shine < 0.35 ? spring(shine / 0.35) : spring((shine - 0.35) / 0.65);
            const opacity = shine < 0.35 ? at : 1 - at;
            const wide = Math.round(inner), tall = Math.round(height - 2);
            children.push({
                x: lerp(-1.1, 1.1, spring(shine)) * inner, y: 0, width: wide, height: tall, opacity,
                linear: { degrees: 105, stops: [[fade(WHITE, 0), 0.18], [fade(WHITE, 0.12), 0.42], [fade(WHITE, 0), 0.62]] },
            });
        }

        // transitions on transform, and the arrive keyframes that override it
        const scale = css.get("root/scale", state.dragging ? 1 : hovered && pointer.pressed ? 0.992 : hovered ? 1.008 : 1, pointer.pressed ? 120 : 400, spring);
        const lift = css.get("root/lift", hovered && !pointer.pressed && !state.dragging ? -2 : 0, pointer.pressed ? 120 : 400, spring);
        const arrival = this.entered("root", notification ? "notification" : "root", 700);
        const arrived = spring(arrival / 700);
        const root: OverlayBox = {
            x: bounds.x, y: bounds.y, width, height, mouse: true, opacity: arrived,
            children: [
                ...rootShadows,
                {
                    x: 0, y: 0, width, height, radius, borderWidth: 1, borderColor: border,
                    background: state.color === "transparent" ? SEE_THROUGH : v.backgroundFloating,
                    children: [{ x: 0, y: 0, width: inner, height: height - 2, radius: Math.max(0, radius - 1), clip: true, children }],
                },
            ],
        };
        const boxes = [transform(root, 0, lerp(-18, lift, arrived), lerp(0.86, scale, arrived))];
        const placed = (x: number, y: number) => ({ x: bounds.x + 1 + x, y: bounds.y + 1 + y });
        for (const hit of this.hits) Object.assign(hit, placed(hit.x, hit.y));
        const tooltip = this.tooltip(v, pointer, view);
        if (tooltip) boxes.push(tooltip);
        if (idle) this.looping &&= expanded || aurora > 0.004;
        return { boxes, bounds, moving: css.running || this.animating || panel.moving ? "yes" : this.looping ? "loop" : "no" };
    }

    private text(x: number, middle: number, width: number, text: string, size: number, weight: number, color: string): OverlayBox {
        // One line box of line-height 1, with two pixels more on both sides for descenders.
        const height = size + 4;
        return { x, y: middle - height / 2, width: Math.max(0, width), height, text, fontSize: size, fontWeight: weight, color };
    }

    /** .summary-copy and .copy: a strong line over muted ones */
    private copy(x: number, middle: number, width: number, title: string, lines: string[], v: Variables): OverlayBox[] {
        const top = middle - (13 + 11 * lines.length) / 2;
        return [
            this.text(x, top + 6.5, width, title, 13, 600, v.headerPrimary),
            ...lines.map((line, i) => this.text(x, top + 13 + 11 * i + 5.5, width, line, 11, 400, v.textMuted)),
        ];
    }

    private summary(state: IslandState, v: Variables, inner: number, pointer: Pointer): { boxes: OverlayBox[]; height: number; } {
        const { css } = this;
        const { expanded, notification, primary } = state;
        const shape = notification ? [46, 5, 10, 5, 6] : expanded ? [44, 5, 10, 3, 7] : [38, 3, 8, 3, 5];
        const [height, top, right, bottom, left] = shape.map((value, i) => css.get(`summary/${i}`, value, 450, spring));
        const middle = top + (height - top - bottom) / 2;
        const primaryTrack = primary === IslandType.Spotify ? state.track : null;
        const soundCloud = primary === IslandType.SoundCloud ? state.soundCloud : null;
        const stream = primary === IslandType.ScreenShare ? state.stream : null;
        const playing = primaryTrack ? state.isPlaying : soundCloud?.playing ?? false;
        const cover = soundCloud?.cover || primaryTrack?.cover;
        const boxes: OverlayBox[] = [];

        let size = 24;
        if (notification) {
            size = 34;
            boxes.push(...this.avatar(notification, left, middle));
        } else if (stream) {
            boxes.push(this.icon(left, middle, GLYPHS.screenShare, BRAND, mix(BRAND, 0.18, v.backgroundModSubtle), 9, expanded));
        } else if (cover) {
            size = 32;
            boxes.push(...this.summaryCover(cover, left, middle, expanded, expanded && playing));
        } else {
            boxes.push(this.icon(left, middle, GLYPHS.island, GREEN, v.backgroundModSubtle, 12, expanded));
        }

        // Everything right of the text, laid out from the right edge.
        let end = inner - right;
        const trailing: OverlayBox[] = [];
        if (!notification && state.islands.length > 1) {
            const dots = state.islands.map(type => {
                const on = type === primary;
                return { on, width: css.get(`page/${type}/width`, on ? 11 : 4, 350, spring), opacity: css.get(`page/${type}/opacity`, on ? 1 : 0.45, 250, ease) };
            });
            let x = end - dots.reduce((sum, dot) => sum + dot.width, 3 * (dots.length - 1));
            end = x - 8;
            for (const dot of dots) {
                trailing.push({ x, y: middle - 2, width: dot.width, height: 4, radius: 2, background: dot.on ? BRAND : v.textMuted, opacity: dot.opacity });
                x += dot.width + 3;
            }
        }
        if (!notification && primary === IslandType.Voice) {
            trailing.push(this.liveDot(end - 7, middle, expanded));
            end -= 15;
        }
        if (stream && !notification) {
            trailing.push(...this.control({ action: "stream-stop", label: "Stop sharing", glyph: GLYPHS.stop, danger: true, compact: true }, end - 28, middle, v, pointer));
            end -= 36;
        }
        if (!notification && !expanded && (primaryTrack || soundCloud)) {
            const service = primaryTrack ? "spotify" : "soundcloud";
            trailing.push(...this.controls(this.playback(service, playing, true), end, middle, v, pointer));
            end -= 100;
        }
        if (!notification && expanded && (primaryTrack || soundCloud)) {
            trailing.push(...this.visualizer(end - 15, middle, playing));
            end -= 23;
        }

        const title = notification?.title ?? (stream ? "You are sharing your screen"
            : soundCloud?.title ?? primaryTrack?.name ?? (primary === IslandType.Voice ? "Discord call" : "Illegalcord Dynamic Island"));
        const line = notification?.body ?? (stream ? `Live for ${streamTimer(state, this.now)}`
            : soundCloud ? `${soundCloud.artist || "SoundCloud"} · ${soundCloud.playing ? "SoundCloud" : "SoundCloud paused"}`
                : primaryTrack ? primaryTrack.artist
                    : primary === IslandType.Voice ? "Call controls available" : "Ready for your activities");
        const age = this.entered("copy", notification?.id ?? primary ?? "idle", 500);
        const shown = spring(age / 500);
        const from = left + size + 8;
        boxes.push({
            x: from + lerp(-8, 0, shown), y: 0, width: Math.max(0, end - from), height, opacity: shown,
            children: this.copy(0, middle, end - from, title, [line], v),
        }, ...trailing);
        return { boxes, height };
    }

    /** .summary-icon and .stream-icon */
    private icon(x: number, middle: number, path: string, color: string, background: string, radius: number, expanded: boolean): OverlayBox {
        const breath = expanded ? this.pulse(3000) : 0;
        return transform({
            x, y: middle - 12, width: 24, height: 24, radius, background,
            children: [{ x: 4, y: 4, width: 16, height: 16, path, color }],
        }, 0, 0, 1 + 0.06 * breath);
    }

    /** Keyframes with only a 50% step and ease-in-out */
    private pulse(period: number, since = this.expandedAt): number {
        const at = this.loop(period, since || this.now) * 2;
        return at < 1 ? easeInOut(at) : 1 - easeInOut(at - 1);
    }

    private summaryCover(url: string, x: number, middle: number, expanded: boolean, playing: boolean): OverlayBox[] {
        const { css } = this;
        const radius = css.get("cover/radius", expanded ? 10 : 16, 450, spring);
        let scale = css.get("cover/scale", expanded ? 1.08 : 1, 450, spring);
        let degrees = css.get("cover/degrees", expanded ? -3 : 0, 450, spring);
        let opacity = 1, lift = 0;
        const age = this.entered("cover", url, 650);
        if (age < 650) {
            const at = spring(age / 650);
            opacity = at;
            scale = lerp(0.5, scale, at);
            degrees = lerp(-18, degrees, at);
        } else if (playing) {
            const at = this.pulse(4000);
            lift = -at;
            degrees = lerp(degrees, 2, at);
            scale = lerp(scale, 1.04, at);
        }
        const box = { x, y: middle - 16, width: 32, height: 32, radius: Math.round(radius) };
        // Coarser steps while it flies in, since each angle is its own picture.
        const turned = age < 650 && Math.abs(degrees) > 4 ? Math.round(degrees / 3) * 3 : Math.round(degrees);
        return [{
            ...transform({ ...box, children: [
                { ...box, x: 0, y: 0, shadow: [{ color: "#0000003d", y: 4, blur: 12 }] },
                turned ? { ...box, x: 0, y: 0, cover: { url, degrees: turned, size: 32 } } : { ...box, x: 0, y: 0, image: url },
            ] }, 0, lift, scale),
            opacity,
        }];
    }

    private avatar(notification: IslandNotification, x: number, middle: number): OverlayBox[] {
        const at = this.entered("avatar", notification.id, 700) / 700;
        const rise = spring(Math.min(1, at / 0.6)), rest = spring(Math.max(0, (at - 0.6) / 0.4));
        const scale = at < 0.6 ? lerp(0.3, 1.12, rise) : lerp(1.12, 1, rest);
        const degrees = Math.round((at < 0.6 ? lerp(-20, 3, rise) : lerp(3, 0, rest)) / 2) * 2;
        const url = notification.avatarUrl;
        const box = { x: 0, y: 0, width: 34, height: 34, radius: 17 };
        const picture = { x: 0, y: 0, width: 30, height: 30, radius: 15 };
        return [{
            ...transform({ x, y: middle - 17, width: 34, height: 34, children: [
                { ...box, shadow: [{ color: fade(BRAND, 0.42), blur: 16 }] },
                { ...box, borderWidth: 2, borderColor: mix(BRAND, 0.7, WHITE), children: [
                    degrees ? { ...picture, cover: { url, degrees, size: 30 } } : { ...picture, image: url },
                ] },
            ] }, 0, 0, scale),
            opacity: spring(Math.min(1, at)),
        }];
    }

    /** .notification-progress */
    private progress(shownAt: number, width: number, bottom: number): OverlayBox[] {
        this.animating = true;
        const left = width * (1 - linear((this.now - shownAt) / 5000));
        const box = { x: 0, y: bottom - 2, width: left, height: 2 };
        return left < 1 ? [] : [
            { ...box, shadow: [{ color: BRAND, blur: 8 }] },
            { ...box, children: [{ x: 0, y: 0, width: left, height: 2, background: BRAND }, ...this.gradient(left)] },
        ];
    }

    /** linear-gradient(90deg, brand, green), drawn once and stretched with the bar */
    private gradient(width: number): OverlayBox[] {
        const steps = 32;
        return Array.from({ length: steps }, (_, i) => ({
            x: width * i / steps, y: 0, width: width / steps + 0.5, height: 2, background: mix(GREEN, (i + 0.5) / steps, BRAND),
        }));
    }

    private liveDot(x: number, middle: number, expanded: boolean): OverlayBox {
        const beat = expanded ? this.pulse(1800) : 0;
        const box = { x: 0, y: 0, width: 7, height: 7, radius: 3.5 };
        return {
            ...transform({ ...box, x, y: middle - 3.5, children: [
                { ...box, shadow: [{ color: GREEN, blur: 8 }] },
                { ...box, background: GREEN },
            ] }, 0, 0, lerp(1, 0.72, beat)),
            opacity: lerp(1, 0.72, beat),
        };
    }

    private visualizer(x: number, middle: number, playing: boolean): OverlayBox[] {
        // animation-play-state: paused keeps the bars where they are.
        if (playing) {
            if (this.equalizerAt) this.equalizerTime += this.now - this.equalizerAt;
            this.equalizerAt = this.now;
            this.looping = true;
        } else {
            this.equalizerAt = 0;
        }
        return [[750, 0], [580, 520], [920, 260]].flatMap(([duration, ahead], i) => {
            const turn = (this.equalizerTime + ahead) / duration;
            const at = easeInOut(turn % 1);
            const height = 14 * lerp(0.22, 1, Math.floor(turn) % 2 ? 1 - at : at);
            const box = { x: x + 2.5 + i * 4, y: middle - height / 2, width: 2, height, radius: 1 };
            return [
                { ...box, drawnHeight: Math.max(2, Math.round(height / 2) * 2), shadow: [{ color: fade(GREEN, 0.6), blur: 5 }] },
                { ...box, background: GREEN },
            ];
        });
    }

    private playback(service: "spotify" | "soundcloud", playing: boolean, compact = false): Control[] {
        return [
            { action: `${service}-previous`, label: "Previous track", glyph: GLYPHS.previous, compact },
            { action: `${service}-toggle`, label: playing ? "Pause" : "Play", glyph: playing ? GLYPHS.pause : GLYPHS.play, active: playing, compact },
            { action: `${service}-next`, label: "Next track", glyph: GLYPHS.next, compact },
        ];
    }

    private controls(controls: Control[], end: number, middle: number, v: Variables, pointer: Pointer): OverlayBox[] {
        const size = controls[0].compact ? 28 : 32;
        const start = end - controls.length * size - (controls.length - 1) * 4;
        return controls.flatMap((control, i) => this.control(control, start + i * (size + 4), middle, v, pointer));
    }

    private hovered: Action | null = null;

    setHovered(action: Action | null) {
        this.hovered = action;
    }

    private control(control: Control, x: number, middle: number, v: Variables, pointer: Pointer): OverlayBox[] {
        const { css } = this;
        const key = `control/${control.action}/${control.compact ? "compact" : "panel"}`;
        const size = control.compact ? 28 : 32;
        const over = this.hovered === control.action, pressed = over && pointer.pressed;
        this.hits.push({ action: control.action, label: control.label, x: x + size / 2, y: middle, size });
        const time = pressed ? 100 : 200;
        const lit = css.get(`${key}/hover`, over ? 1 : 0, time, ease);
        const scale = css.get(`${key}/scale`, pressed ? 0.86 : over ? 1.1 : 1, pressed ? 100 : 400, spring);
        const lift = css.get(`${key}/lift`, over && !pressed ? -2 : 0, pressed ? 100 : 400, spring);
        const color = mix(v.interactiveHover, lit, control.danger ? RED : control.active ? GREEN : v.interactiveNormal);
        const background = mix(v.backgroundModifierHover, lit, v.backgroundModStrong);
        const box = { x: 0, y: 0, width: size, height: size, radius: size / 2 };
        const icon = { x: (size - 18) / 2, y: (size - 18) / 2, width: 18, height: 18, color };
        const resting: OverlayShadow[] = control.compact
            ? [{ color: fade(control.danger ? RED : control.active ? GREEN : v.interactiveNormal, 0.24), spread: 1, inset: true }] : [];
        return [transform({ ...box, x, y: middle - size / 2, children: [
            { ...box, background },
            ...this.shadows(key, { plain: resting, hover: [{ color: "#00000033", y: 6, blur: 16 }] }, over ? "hover" : "plain", box, pressed ? 100 : 250),
            { ...icon, path: control.glyph },
            ...control.slashed === undefined ? [] : this.slash(key, icon, control.slashed, color, v),
        ] }, 0, lift, scale)];
    }

    /** .slash in .voice-icon */
    private slash(key: string, icon: { x: number; y: number; }, slashed: boolean, color: string, v: Variables): OverlayBox[] {
        const opacity = this.css.get(`${key}/slash`, slashed ? 1 : 0, 160, ease);
        const scale = Math.round(this.css.get(`${key}/slash-scale`, slashed ? 1 : 0, 500, bounce) * 16) / 16;
        if (opacity < 0.004 || scale <= 0) return [];
        // The bar's middle sits at 9.25, 9 of the icon, and one unit of the view box is one pixel here.
        const box = { x: icon.x + 9.25 - 12, y: icon.y + 9 - 12, width: 24, height: 24, opacity };
        const bar = (grow: number, more = "") => `<g transform="rotate(45 12 12) translate(12 12) scale(1 ${scale})"><rect x="${-1.25 - grow}" y="${-11 - grow}" width="${2.5 + 2 * grow}" height="${22 + 2 * grow}" rx="${1.25 + grow}"${more}/></g>`;
        return [
            { ...box, path: `<filter id="b" x="-10" y="-1" width="21" height="3"><feGaussianBlur stdDeviation="4"/></filter>${bar(0, " filter=\"url(#b)\"")}`, color },
            { ...box, path: bar(1.5), color: v.backgroundModStrong },
            { ...box, path: bar(0), color },
        ];
    }

    private panel(state: IslandState, v: Variables, inner: number, top: number): { boxes: OverlayBox[]; height: number; full: number; moving: boolean; } {
        const { css } = this;
        const { expanded } = state;
        const width = inner - 16;
        const sections: ((middle: number) => OverlayBox[])[] = [];
        const end = width - 8;
        const section = (indicator: OverlayBox[], size: number, title: string, lines: string[], controls: Control[]) => (middle: number) => {
            const start = end - controls.length * 32 - (controls.length - 1) * 4 - 10;
            const from = 8 + size + 9;
            return [...indicator, ...this.copy(from, middle, start - from, title, lines, v), ...this.controls(controls, end, middle, v, this.pointerInPanel)];
        };
        const square = { x: 8, y: 8, width: 40, height: 40 };
        if (state.stream) {
            sections.push(section(this.streamIndicator(square, v, expanded), 40, state.stream.name || "Screen sharing",
                [`${streamTimer(state, this.now)} · ${state.stream.viewers} ${state.stream.viewers === 1 ? "viewer" : "viewers"}`],
                [{ action: "stream-stop", label: "Stop sharing", glyph: GLYPHS.stop, danger: true }]));
        }
        if (state.track) {
            sections.push(section(this.coverBox(square, state.track.cover, v, expanded), 40, state.track.name, [state.track.artist], this.playback("spotify", state.isPlaying)));
        }
        if (state.soundCloud) {
            const track = state.soundCloud;
            sections.push(section(this.coverBox(square, track.cover, v, expanded), track.cover ? 40 : 24, track.title,
                [track.artist || "SoundCloud", track.playing ? "Playing on SoundCloud" : "SoundCloud paused"], this.playback("soundcloud", track.playing)));
        }
        if (state.voice) {
            const { name, participants, muted, deafened } = state.voice;
            sections.push(section(this.callIndicator(square, expanded), 40, name || "Discord call",
                [`${participants} ${participants === 1 ? "participant" : "participants"}`], [
                    { action: "voice-mute", label: muted ? "Unmute" : "Mute", glyph: GLYPHS.microphone, danger: muted, slashed: muted },
                    { action: "voice-deafen", label: deafened ? "Undeafen" : "Deafen", glyph: GLYPHS.headphones, danger: deafened, slashed: deafened },
                    { action: "voice-disconnect", label: "Disconnect", glyph: GLYPHS.disconnect, danger: true },
                ]));
        }

        const empty = "Enable an Island type, play music, or join a call to show controls.";
        const lines = sections.length ? 0 : Math.max(1, Math.ceil(textWidth(empty, 11) / (width - 28)));
        // .panel has 4px above, 9px below and 6px between.
        const full = css.get("panel/full", 13 + (sections.length ? sections.length * 56 + (sections.length - 1) * 6 : 28 + 11 * lines), 0, linear);
        const time = expanded ? 620 : 560;
        const open = css.get("panel/open", expanded ? 1 : 0, time, spring);
        const opacity = css.get("panel/opacity", expanded ? 1 : 0, expanded ? 350 : 260, ease, expanded ? 80 : 0);
        const lift = css.get("panel/lift", expanded ? 0 : -8, time, spring);
        const scale = css.get("panel/scale", expanded ? 1 : 0.975, time, spring);
        const height = full * open;
        // Followed while the panel is closed too, so that opening it starts from their hidden state.
        const entries = sections.map((_, i) => {
            const late = i === 1 ? 70 : i === 2 ? 140 : 0;
            return {
                shown: css.get(`section/${i}/opacity`, expanded ? 1 : 0, expanded ? 420 : 250, ease, expanded ? 120 + late : 0),
                lift: css.get(`section/${i}/lift`, expanded ? 0 : -10, expanded ? 600 : 250, expanded ? spring : ease, expanded ? 80 + late : 0),
                scale: css.get(`section/${i}/scale`, expanded ? 1 : 0.96, expanded ? 600 : 250, expanded ? spring : ease, expanded ? 80 + late : 0),
            };
        });
        const sizing = open > 0.0005 && open < 0.9995;
        if (open <= 0.0005) {
            // visibility: hidden also takes the buttons out of reach.
            this.hits = this.hits.filter(hit => hit.size === 28);
            return { boxes: [], height: 0, full, moving: css.running };
        }

        const children: OverlayBox[] = [];
        if (!sections.length) {
            children.push({ x: 8 + 14, y: 4 + 14, width: width - 28, height: 11 * lines, text: empty, fontSize: 11, color: v.textMuted, center: true });
        }
        sections.forEach((build, i) => {
            const { shown, lift, scale } = entries[i];
            const y = 4 + i * 62;
            const over = expanded && this.pointer.x >= 8 && this.pointer.x < 8 + width && this.pointer.y >= top + y && this.pointer.y < top + y + 56;
            const lit = css.get(`section/${i}/hover`, over ? 1 : 0, 250, ease);
            const resting = state.stream && i === 0 ? mix(BRAND, 0.1, v.backgroundModSubtle) : v.backgroundModSubtle;
            // .screen-section comes after .section:hover's class but is less specific than it.
            const background = mix(v.backgroundModStrong, lit, resting);
            const box = { x: 0, y: 0, width, height: 56, radius: 14 };
            const before = this.hits.length;
            const content = build(28);
            for (const hit of this.hits.slice(before)) {
                hit.x += 8;
                hit.y += top + y;
            }
            children.push({
                ...transform({ ...box, x: 8, y, children: [
                    ...this.shadows(`section/${i}`, {
                        plain: [{ color: fade(WHITE, 0.05), y: 1, inset: true }],
                        hover: [{ color: fade(WHITE, 0.08), y: 1, inset: true }, { color: "#0000001f", y: 8, blur: 24 }],
                    }, over ? "hover" : "plain", box, 250),
                    { ...box, background },
                    ...content,
                ] }, 0, lift, scale),
                opacity: shown,
            });
        });
        const panel = transform({ x: 0, y: 0, width: inner, height: full, children }, 0, lift, scale, 0.5, 0);
        return {
            boxes: [{ x: 0, y: top, width: inner, height, clip: true, opacity, children: [panel] }],
            height, full, moving: sizing,
        };
    }

    /** The pointer inside the island's padding box. */
    private pointer: { x: number; y: number; } = { x: -1, y: -1 };
    private pointerInPanel: Pointer = { x: 0, y: 0, inside: false, pressed: false };

    setPointer(pointer: Pointer, bounds: Frame["bounds"] | null) {
        this.pointerInPanel = pointer;
        this.pointer = pointer.inside && bounds ? { x: pointer.x - bounds.x - 1, y: pointer.y - bounds.y - 1 } : { x: -1, y: -1 };
    }

    private coverBox(square: OverlayBox, url: string, v: Variables, expanded: boolean): OverlayBox[] {
        return url ? [{ ...square, radius: 20, image: url }] : [this.icon(8, 28, GLYPHS.island, GREEN, v.backgroundModSubtle, 12, expanded)];
    }

    private callIndicator(square: OverlayBox, expanded: boolean): OverlayBox[] {
        const waves = !expanded ? [] : [0, -1200].map(delay => {
            const at = easeOut(this.loop(2400, this.expandedAt || this.now, delay));
            const size = 28 * lerp(0.3, 1.35, at);
            return { x: 20 - size / 2, y: 20 - size / 2, width: size, height: size, radius: size / 2, borderWidth: lerp(0.3, 1.35, at), borderColor: GREEN, opacity: lerp(0.8, 0, at) };
        });
        const dot = { x: 14, y: 14, width: 12, height: 12, radius: 6 };
        return [{ ...square, radius: 20, background: fade(GREEN, 0.2), children: [
            ...waves,
            { ...dot, shadow: [{ color: GREEN, blur: 10 }] },
            { ...dot, background: GREEN },
        ] }];
    }

    private streamIndicator(square: OverlayBox, v: Variables, expanded: boolean): OverlayBox[] {
        const box = { ...square, radius: 12 };
        const children: OverlayBox[] = [{ x: 8.5, y: 8.5, width: 23, height: 23, path: GLYPHS.screenShare, color: BRAND }];
        if (expanded) {
            const at = this.pulse(2000);
            const line = { x: 4, y: 19.5 + lerp(-12, 12, at), width: 32, height: 1 };
            const opacity = lerp(0.2, 1, at);
            children.push({ ...line, opacity, shadow: [{ color: BRAND, blur: 7 }] }, { ...line, opacity, background: mix(BRAND, 0.75, WHITE) });
        }
        return [
            { ...box, shadow: [{ color: fade(BRAND, 0.3), spread: 1, inset: true }, { color: fade(BRAND, 0.16), blur: 18 }] },
            { ...box, background: mix(BRAND, 0.18, v.backgroundModStrong), clip: true, children },
        ];
    }

    /** Discord's own tooltip under the hovered button. */
    private tooltip(v: Variables, pointer: Pointer, view: { width: number; height: number; }): OverlayBox | null {
        const hit = pointer.inside && !pointer.pressed ? this.hits.find(hit => hit.action === this.hovered) : undefined;
        if (!hit) {
            this.mounted.delete("tooltip");
            return null;
        }
        const at = spring(this.entered("tooltip", hit.action, 200) / 200);
        const width = Math.round(textWidth(hit.label, 14)) + 26;
        const x = Math.max(8, Math.min(view.width - width - 8, hit.x - width / 2));
        const box = { x: 0, y: 0, width, height: 34, radius: 8 };
        return {
            ...transform({ ...box, x, y: hit.y + hit.size / 2 + 8, children: [
                { ...box, shadow: [SHADOW_HIGH] },
                { x: hit.x - x - 6, y: -6, width: 12, height: 12, path: "M12 2 2 14h20Z", color: v.backgroundFloating.slice(0, 7) },
                { ...box, background: v.backgroundFloating.slice(0, 7), borderWidth: 1, borderColor: v.borderSubtle },
                { ...box, text: hit.label, fontSize: 14, fontWeight: 500, color: v.textDefault, center: true },
            ] }, 0, 0, lerp(0.95, 1, at), 0.5, 0),
            opacity: at,
        };
    }
}
