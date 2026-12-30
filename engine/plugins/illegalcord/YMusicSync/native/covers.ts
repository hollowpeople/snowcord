/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { COVER_SIZE, COVER_SIZE_PLACEHOLDER } from "../constants";
import { COVER_HOSTS } from "./constants";
import { errorMessage, log } from "./state";

function withCoverSize(url: URL): URL {
    const href = url.href.replace(COVER_SIZE_PLACEHOLDER, COVER_SIZE);

    try {
        return new URL(href);
    } catch (error) {
        log(`Keeping the original cover url: ${errorMessage(error)}`);
        return url;
    }
}

function parseAllowedUrl(value: string | null): URL | null {
    if (!value) return null;

    let url: URL;
    try {
        url = new URL(value);
    } catch (error) {
        log(`Ignoring an unparsable cover url: ${errorMessage(error)}`);
        return null;
    }

    if (url.protocol !== "https:" || url.username || url.password) return null;
    if (url.port && url.port !== "443") return null;
    if (!COVER_HOSTS.has(url.hostname.toLowerCase())) return null;
    return withCoverSize(url);
}

/** Phoenix loads and keeps pictures itself, from an address that is one of Yandex's covers. */
export const resolveCoverDataUrl = async (rawUrl: string) => parseAllowedUrl(String(rawUrl ?? ""))?.href ?? "";
