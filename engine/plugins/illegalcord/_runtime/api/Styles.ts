// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { cssOn, toggleCss } from "../css";
export { classNameFactory } from "../utils/css";
export const enableStyle = name => toggleCss(name, true), disableStyle = name => toggleCss(name, false), isStyleEnabled = name => cssOn(name), toggleStyle = name => toggleCss(name, !cssOn(name));
export const setStyleClassNames = () => { }, requireStyle = name => ({ name, source: "", classNames: {} }), compileStyle = style => style.source;
