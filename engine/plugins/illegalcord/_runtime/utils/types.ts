// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export const { OptionType } = equicord;
export { default } from "../plugin";
export const defineDefault = value => value, makeRange = (start, end, step = 1) => { const ranges = []; for (let value = start; value <= end; value += step) ranges.push(Math.round(value * 100) / 100); return ranges; };
export const StartAt = { Init: "Init", DOMContentLoaded: "DOMContentLoaded", WebpackReady: "WebpackReady" }, ReporterTestable = { None: 0, Start: 2, Patches: 4, FluxEvents: 8 };
export const IconProps = undefined;
