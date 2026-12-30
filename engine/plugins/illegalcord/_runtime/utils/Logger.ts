// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export class Logger {
    constructor(name) { this.name = name; }
    log(...args) { equicord.log.info(...args); } info(...args) { equicord.log.info(...args); } debug() { } warn(...args) { equicord.log.warn(...args); } error(...args) { equicord.log.error(...args); } errorCustomFmt(...args) { equicord.log.error(...args.slice(1)); }
}
