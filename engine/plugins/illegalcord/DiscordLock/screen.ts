/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The lock screen of the original's innerHTML and CSS, as boxes over Phoenix's window. Its sizes, colors and timings are the
// CSS's. Phoenix can't blur what is under a box, so the background is dark instead, which hides more than the blur did.

export interface LockState {
    avatarUrl: string;
    username: string;
    hint?: string;
    value: string;
    error: string;
    errorAt: number;
    shownAt: number;
    leftAt: number;
    hovered: boolean;
}

type Box = Equicord.OverlayBox;

const icon = (width: number, path: string) => {
    const scale = 24 / Math.max(width, 512);
    return `<g transform="translate(${(24 - width * scale) / 2} 0) scale(${scale})"><path d="${path}"/></g>`;
};
const LOCK = icon(448, "M144 144v48H304V144c0-44.2-35.8-80-80-80s-80 35.8-80 80zM80 192V144C80 64.5 144.5 0 224 0s144 64.5 144 144v48h16c35.3 0 64 28.7 64 64V448c0 35.3-28.7 64-64 64H64c-35.3 0-64-28.7-64-64V256c0-35.3 28.7-64 64-64H80z");
const ARROW = icon(448, "M438.6 278.6c12.5-12.5 12.5-32.8 0-45.3l-160-160c-12.5-12.5-32.8-12.5-45.3 0s-12.5 32.8 0 45.3L338.8 224 32 224c-17.7 0-32 14.3-32 32s14.3 32 32 32l306.7 0L233.4 393.4c-12.5 12.5-12.5 32.8 0 45.3s32.8 12.5 45.3 0l160-160z");
const WARNING = icon(512, "M256 512A256 256 0 1 0 256 0a256 256 0 1 0 0 512zm0-384c13.3 0 24 10.7 24 24V264c0 13.3-10.7 24-24 24s-24-10.7-24-24V152c0-13.3 10.7-24 24-24zM224 352a32 32 0 1 1 64 0 32 32 0 1 1 -64 0z");
const BULB = icon(384, "M297.2 248.9C311.6 228.3 320 203.2 320 176c0-70.7-57.3-128-128-128S64 105.3 64 176c0 27.2 8.4 52.3 22.8 72.9c3.7 5.3 8.1 11.3 12.8 17.7c12.9 17.7 28.3 38.9 39.8 59.8c10.4 19 15.7 38.8 18.3 57.5H109c-2.2-12-5.9-23.7-11.8-34.5c-9.9-18-22.2-34.9-34.5-51.8c-5.2-7.1-10.4-14.2-15.4-21.4C27.6 247.9 16 213.3 16 176C16 78.8 94.8 0 192 0s176 78.8 176 176c0 37.3-11.6 71.9-31.4 100.3c-5 7.2-10.2 14.3-15.4 21.4c-12.3 16.8-24.6 33.7-34.5 51.8c-5.9 10.8-9.6 22.5-11.8 34.5H226.4c2.6-18.7 7.9-38.6 18.3-57.5c11.5-20.9 26.9-42.1 39.8-59.8c4.7-6.4 9-12.4 12.7-17.7zM192 128c-26.5 0-48 21.5-48 48c0 8.8-7.2 16-16 16s-16-7.2-16-16c0-44.2 35.8-80 80-80c8.8 0 16 7.2 16 16s-7.2 16-16 16zm0 384c-44.2 0-80-35.8-80-80V416H272v16c0 44.2-35.8 80-80 80z");

const white = (alpha: number) => `rgba(255,255,255,${alpha})`;
const WIDTH = 280;
const INPUT = 45;

/** cubic-bezier(0.22, 1, 0.36, 1), and `ease` for the rest */
function bezier(x1: number, y1: number, x2: number, y2: number, x: number) {
    if (x <= 0 || x >= 1) return Math.min(1, Math.max(0, x));
    const at = (a: number, b: number, t: number) => 3 * a * t * (1 - t) ** 2 + 3 * b * t * t * (1 - t) + t ** 3;
    let [low, high] = [0, 1];
    for (let i = 0; i < 20; i++) {
        const middle = (low + high) / 2;
        if (at(x1, x2, middle) < x) low = middle;
        else high = middle;
    }
    return at(y1, y2, low);
}

/** Where the column starts and what is in it. A flex column, centered in the window. */
function areas({ hint, error }: LockState, view: { width: number; height: number; }) {
    const height = 72 + 18 + 18 + 6 + 13 + 30 + INPUT + (error ? 10 + 13 : 0) + (hint ? 13 + 12 : 0);
    const x = Math.round((view.width - WIDTH) / 2);
    const top = Math.round((view.height - height) / 2);
    const input = top + 157;
    // The button's padding of 6 by 8 around its icon.
    return { x, top, input, arrow: { x: x + WIDTH - 10 - 26.5, y: input + INPUT / 2 - 12, width: 26.5, height: 24 } };
}

function text(x: number, middle: number, width: number, value: string, fontSize: number, color: string, more?: Partial<Box>): Box {
    const height = fontSize + 6;
    return { x, y: middle - height / 2, width, height, text: value, fontSize, color, ...more };
}

/** vcl-up: 12 px up and in, after a delay */
function rise(now: number, shownAt: number, delay: number, box: Box): Box {
    const share = bezier(0.22, 1, 0.36, 1, (now - shownAt - delay) / 420);
    return share === 1 ? box : { ...box, y: box.y + 12 * (1 - share), opacity: share };
}

export function lockScreen(state: LockState, view: { width: number; height: number; }, now: number): Box[] {
    const leaving = state.leftAt ? bezier(0.25, 0.1, 0.25, 1, (now - state.leftAt) / 280) : 0;
    // Larger than any window, so a window that grows shows nothing before the next frame.
    const root: Box = { x: 0, y: 0, width: 16_384, height: 16_384, background: "#0b0b0d", mouse: true, opacity: 1 - leaving, children: [] };
    if (!view.width) return [root];

    const { x, top, input, arrow } = areas(state, view);
    const up = (delay: number, ...boxes: Box[]) => root.children!.push(...boxes.map(box => rise(now, state.shownAt, delay, box)));

    const middle = Math.round(view.width / 2);
    up(0,
        { x: middle - 36, y: top, width: 72, height: 72, radius: 36, shadow: [{ color: "rgba(0,0,0,0.45)", y: 8, blur: 32 }] },
        { x: middle - 36, y: top, width: 72, height: 72, radius: 36, background: white(0.05), clip: true, ...state.avatarUrl ? { image: state.avatarUrl } : {} },
        { x: middle - 36, y: top, width: 72, height: 72, radius: 36, borderWidth: 1.5, borderColor: white(0.15) });
    up(50, text(0, top + 99, view.width, state.username, 18, white(0.92), { fontWeight: 600, center: true }));
    up(90, text(0, top + 120.5, view.width, "Enter password to unlock", 13, white(0.32), { center: true }));

    const wrong = !!state.error;
    const shake = wrong ? shaken((now - state.errorAt) / 340) : 0;
    const inner: Box[] = [
        { x: 15, y: INPUT / 2 - 5.75, width: 11.5, height: 11.5, path: LOCK, color: white(0.48) },
        { x: arrow.x - x, y: arrow.y - input, width: arrow.width, height: arrow.height, radius: 8, ...state.hovered ? { background: white(0.07) } : {} },
        { x: arrow.x - x + 7.25, y: INPUT / 2 - 6, width: 12, height: 12, path: ARROW, color: white(state.hovered ? 0.7 : 0.25) },
    ];
    const room = WIDTH - 41 - 45;
    if (state.value) inner.push({ x: 41, y: 0, width: room, height: INPUT, clip: true, children: dots(state.value, room) });
    else inner.push(text(41, INPUT / 2, room, "Password", 14, white(0.2)));
    const caret = state.value ? Math.min(room - 2, [...state.value].length * 9) : 0;
    if ((now - state.shownAt) % 1060 < 530) inner.push({ x: 41 + caret, y: INPUT / 2 - 8.5, width: 1, height: 17, background: white(0.7) });

    up(130,
        {
            x: x + shake, y: input, width: WIDTH, height: INPUT, radius: 14,
            shadow: wrong
                ? [{ color: "rgba(255,80,80,0.08)", spread: 3 }]
                : [{ color: white(0.05), spread: 3 }, { color: "rgba(0,0,0,0.3)", y: 8, blur: 28 }]
        },
        {
            x: x + shake, y: input, width: WIDTH, height: INPUT, radius: 14, background: white(0.1), borderWidth: 1,
            borderColor: wrong ? "rgba(255,100,100,0.5)" : white(0.26), children: inner
        });

    let below = input + INPUT;
    if (wrong) {
        const color = "rgba(255,120,120,0.9)";
        root.children!.push(
            { x, y: below + 10, width: 12.5, height: 12.5, path: WARNING, color },
            text(x + 18.5, below + 16.25, WIDTH - 18.5, state.error, 12.5, color));
        below += 23;
    }
    if (state.hint) {
        up(170,
            { x, y: below + 13, width: 12, height: 12, path: BULB, color: white(0.38) },
            text(x + 18, below + 19, WIDTH - 18, state.hint, 12, white(0.38)));
    }
    return [root];
}
lockScreen.areas = areas;

/** The dots a password input shows, the last ones when there are too many. */
function dots(value: string, room: number): Box[] {
    const count = [...value].length;
    const shift = Math.max(0, count * 9 - (room - 4));
    const first = Math.floor(shift / 9);
    return Array.from({ length: Math.min(count - first, 26) }, (_, i) => ({
        x: (first + i) * 9 - shift + 1, y: INPUT / 2 - 3, width: 6, height: 6, radius: 3, background: white(0.9)
    }));
}

/** vcl-shake: 6 px to both sides */
function shaken(share: number) {
    if (share <= 0 || share >= 1) return 0;
    const steps = [0, -6, 6, -6, 6, 0];
    const at = Math.floor(share * 5);
    const part = bezier(0.25, 0.1, 0.25, 1, share * 5 - at);
    return Math.round((steps[at] + (steps[at + 1] - steps[at]) * part) * 10) / 10;
}
