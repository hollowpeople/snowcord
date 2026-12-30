/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { useEffect, useRef, useState } from "@webpack/common";

interface SliderProps {
    initialValue: number;
    minValue: number;
    maxValue: number;
    disabled?: boolean;
    /** The seek bar is thinner and has no handle until it is pointed at. */
    seek?: boolean;
    onValueChange(value: number): void;
}

/** Discord's small slider, drawn here because Phoenix's own has marks and is as tall as a settings row. */
export function Slider({ initialValue, minValue, maxValue, disabled, seek, onValueChange }: SliderProps) {
    const [dragged, setDragged] = useState<number | null>(null);
    const timer = useRef<number | undefined>(undefined);
    useEffect(() => () => window.clearTimeout(timer.current), []);

    const share = maxValue > minValue ? Math.min(1, Math.max(0, ((dragged ?? initialValue) - minValue) / (maxValue - minValue))) : 0;
    const height = seek ? 3 : 8;
    const slide = (fraction: number) => {
        const value = minValue + fraction * (maxValue - minValue);
        setDragged(value);
        // Moves come for as long as the button is held, and the last one is what counts.
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => {
            setDragged(null);
            onValueChange(value);
        }, 150);
    };

    return (
        <div
            {...{ onSlide: disabled ? undefined : slide }}
            style={{ position: "relative", height: seek ? 12 : 24, width: "100%", display: "flex", alignItems: "center", opacity: disabled ? 0.6 : 1 }}
        >
            <div style={{ height, width: "100%", borderRadius: height / 2, overflow: "hidden", background: "var(--background-mod-strong)", display: "flex" }}>
                <div style={{ height, width: `${share * 100}%`, borderRadius: height / 2, background: seek ? "var(--interactive-icon-active)" : "var(--brand-500)" }} />
            </div>
            {!seek && (
                <div style={{ position: "absolute", top: 4, left: 0, width: "100%", height: 16, display: "flex", alignItems: "center" }}>
                    <div style={{ flexGrow: share, flexBasis: 0 }} />
                    <div style={{ width: 16, height: 16, borderRadius: 8, flexShrink: 0, background: "#ffffff" }} />
                    <div style={{ flexGrow: 1 - share, flexBasis: 0 }} />
                </div>
            )}
        </div>
    );
}
