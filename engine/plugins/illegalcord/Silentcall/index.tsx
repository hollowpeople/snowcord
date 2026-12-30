/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/*
 * SilentGroupCall — start DM/group calls without ringing the other members.
 *
 * When you start a call, Discord's client sends a separate
 * `POST /channels/{id}/call/ring` request to notify the other members. This
 * plugin looks at Phoenix's requests before they go out and skips that one request when the call is
 * in scope. You stay connected and the call is still joinable; nobody gets buzzed.
 *
 * Only the call button's *automatic* ring is silenced: a ring is dropped only if
 * it comes shortly after you join that channel's call (VOICE_CHANNEL_SELECT) and
 * isn't aimed at specific users. Right-click "Ring to Call" and in-call ring
 * buttons later on go through untouched.
 */

import { definePluginSettings } from "@api/Settings";
import { EquicordDevs } from "@utils/constants";
import { Logger } from "@utils/Logger";
import definePlugin, { OptionType } from "@utils/types";
import { ChannelStore, FluxDispatcher } from "@webpack/common";

// 1 = DM (1-on-1), 3 = GROUP_DM. Stable, documented Discord API values.
const CHANNEL_TYPE_DM = 1;
const CHANNEL_TYPE_GROUP_DM = 3;

// Matches the ring endpoint, with or without the API base / version prefix.
const RING_URL = /\/channels\/(\d+)\/call\/ring(?:$|[?#])/;

const settings = definePluginSettings({
    silenceGroupCalls: {
        type: OptionType.BOOLEAN,
        description: "Don't ring members when you start a group call",
        default: true,
    },
    silenceDMCalls: {
        type: OptionType.BOOLEAN,
        description: "Don't ring the other person when you start a 1-on-1 DM call",
        default: false,
    },
    disableOnCanary: {
        type: OptionType.BOOLEAN,
        description: "Do nothing when running in Discord Canary (settings are shared between clients)",
        default: false,
        restartNeeded: true,
    },
    debugLogs: {
        type: OptionType.BOOLEAN,
        description: "Log plugin activity to the console (DevTools → Console, filter 'SilentGroupCall')",
        default: false,
    },
});

const logger = new Logger("SilentGroupCall");
const debug = (...args: any[]) => {
    if (settings.store.debugLogs) logger.info(...args);
};

// channelId -> when you joined its call. The automatic ring can follow an async
// check (1-on-1 DMs ask whether the user is ringable first), hence a window.
const AUTO_RING_WINDOW_MS = 15_000;
const pendingAutoRings = new Map<string, number>();

// channelId -> who to ring, chosen in the call button's right-click picker.
// Applies to that channel's next automatic ring, within the same window.
// "all" means let Discord's ring-everyone through untouched.
type Picks = string[] | "all";
const pendingPicks = new Map<string, { recipients: Picks; at: number; }>();

function onVoiceChannelSelect({ channelId }: { channelId?: string | null; }) {
    if (channelId) pendingAutoRings.set(channelId, Date.now());
}

/** Consume this channel's join mark; true if it was still fresh. */
function takePendingAutoRing(channelId: string): boolean {
    const t = pendingAutoRings.get(channelId);
    if (t === undefined) return false;
    pendingAutoRings.delete(channelId);
    return Date.now() - t <= AUTO_RING_WINDOW_MS;
}

/** Consume this channel's picker choice; null if there is none or it's stale. */
function takePendingPicks(channelId: string): Picks | null {
    const p = pendingPicks.get(channelId);
    if (p === undefined) return null;
    pendingPicks.delete(channelId);
    return Date.now() - p.at <= AUTO_RING_WINDOW_MS ? p.recipients : null;
}

/** A ring naming specific users ("Ring to Call") is always deliberate. */
function isTargetedRing(req: unknown): boolean {
    const recipients = (req as any)?.body?.recipients;
    return Array.isArray(recipients) && recipients.length > 0;
}

let active = false;

function getUrl(req: unknown): string | undefined {
    if (typeof req === "string") return req;
    if (req && typeof req === "object" && typeof (req as any).url === "string") return (req as any).url;
    return undefined;
}

type RingDecision =
    | { action: "pass"; }
    | { action: "drop"; }
    | { action: "rewrite"; recipients: string[]; };

function decideRing(channelId: string, req: unknown): RingDecision {
    const targeted = isTargetedRing(req);
    // Always consume both marks, so stale ones can't affect a later manual ring.
    const joined = takePendingAutoRing(channelId);
    const picks = takePendingPicks(channelId);
    const auto = (joined || picks !== null) && !targeted;

    let channel: any;
    try {
        channel = ChannelStore.getChannel(channelId);
    } catch {
        channel = undefined;
    }

    const inScope =
        channel?.type === CHANNEL_TYPE_GROUP_DM ? settings.store.silenceGroupCalls :
        channel?.type === CHANNEL_TYPE_DM ? settings.store.silenceDMCalls :
        false;

    // An explicit picker choice wins over the silence settings.
    const decision: RingDecision =
        !auto || picks === "all" ? { action: "pass" } :
        picks?.length ? { action: "rewrite", recipients: picks } :
        picks || inScope ? { action: "drop" } :
        { action: "pass" };

    debug("ring request", {
        channelId,
        type: channel?.type,
        auto,
        targeted,
        picks,
        silenceGroupCalls: settings.store.silenceGroupCalls,
        silenceDMCalls: settings.store.silenceDMCalls,
        decision: decision.action === "rewrite" ? `ringing only ${(picks as string[]).join(", ")}` :
            decision.action === "drop" ? "silencing" :
            picks === "all" ? "ringing everyone (picker)" :
            auto ? "ringing normally" : "ringing normally (manual ring)",
    });

    return decision;
}

function attachListeners() {
    FluxDispatcher.subscribe("VOICE_CHANNEL_SELECT", onVoiceChannelSelect);
}

function detachListeners() {
    FluxDispatcher.unsubscribe("VOICE_CHANNEL_SELECT", onVoiceChannelSelect);
}

export default definePlugin({
    name: "SilentGroupCall",
    description: "Start DM and group calls without ringing the other members — they can still see and join the call, they just don't get the incoming-call notification.",
    authors: [EquicordDevs.gandhistyle],
    settings,

    phoenix: {
        onBeforeRestRequest(request: { method: string; url: string; body: any; }) {
            const match = active && request.method === "POST" && getUrl(request)?.match(RING_URL);
            if (!match) return;
            const decision = decideRing(match[1], request);
            if (decision.action === "drop") return { cancel: true };
            if (decision.action === "rewrite") request.body = { ...request.body, recipients: decision.recipients };
        }
    },

    start() {
        if (settings.store.disableOnCanary && (window as any).GLOBAL_ENV?.RELEASE_CHANNEL === "canary") {
            logger.info("running in Discord Canary — staying inactive");
            return;
        }

        active = true;
        attachListeners();
        logger.info("intercepting call ring requests");
    },

    stop() {
        active = false;
        pendingAutoRings.clear();
        pendingPicks.clear();
        detachListeners();
        logger.info("stopped intercepting call ring requests");
    },
});
