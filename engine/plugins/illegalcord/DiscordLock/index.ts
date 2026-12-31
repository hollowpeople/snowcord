/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { definePluginSettings } from "@api/Settings";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { OptionType } from "@utils/types";
import { ChannelStore, FluxDispatcher, IconUtils, UserStore } from "@webpack/common";

import { type LockState, lockScreen } from "./screen";


const settings = definePluginSettings({
    password: {
        type: OptionType.STRING,
        description: "Unlock password",
        default: "1337",
        restartNeeded: false,
    },
    autoLockMinutes: {
        type: OptionType.NUMBER,
        description: "Auto-lock after N minutes of inactivity (0 = disabled)",
        default: 5,
        restartNeeded: false,
    },
    hint: {
        type: OptionType.STRING,
        description: "Optional password hint shown on lock screen",
        default: "",
        restartNeeded: false,
    },
    lockedGuilds: {
        type: OptionType.STRING,
        description: "Lock when entering these servers — comma-separated server IDs",
        default: "",
        restartNeeded: false,
    },
    lockedChannels: {
        type: OptionType.STRING,
        description: "Lock when entering these channels — comma-separated channel IDs",
        default: "",
        restartNeeded: false,
    },
    lockedUsers: {
        type: OptionType.STRING,
        description: "Lock when opening DMs with these users — comma-separated user IDs",
        default: "",
        restartNeeded: false,
    },
    lockOncePerGuild: {
        type: OptionType.BOOLEAN,
        description: "Ask for password only once per session when entering a locked server (not on every channel switch)",
        default: true,
        restartNeeded: false,
    },
});

// ─── State ────────────────────────────────────────────────────────────

let overlay: LockState | null = null;
let animation: ReturnType<typeof setTimeout> | null = null;
let inactiveTimer: ReturnType<typeof setTimeout> | null = null;

// tracks what's already been unlocked this session
const unlockedGuilds = new Set<string>();
const unlockedChannels = new Set<string>();
const unlockedUsers = new Set<string>();

// what triggered the current lock (so we can mark it unlocked after)
let pendingGuildId: string | null = null;
let pendingChannelId: string | null = null;
let pendingUserId: string | null = null;

// ─── Activity ─────────────────────────────────────────────────────────

function onActivity() {
    if (overlay) return;
    if (inactiveTimer) clearTimeout(inactiveTimer);
    const mins = settings.store.autoLockMinutes;
    if (mins > 0) inactiveTimer = setTimeout(lockFull, mins * 60_000);
}

function unbindActivity() {
    if (inactiveTimer) { clearTimeout(inactiveTimer); inactiveTimer = null; }
}

// ─── Lock ─────────────────────────────────────────────────────────────

// full lock — clears session memory (startup / inactivity)
function lockFull() {
    unlockedGuilds.clear();
    unlockedChannels.clear();
    unlockedUsers.clear();
    pendingGuildId = pendingChannelId = pendingUserId = null;
    lock();
}

function lock() {
    unbindActivity();
    if (!overlay) createOverlay();
}

function unlock() {
    // mark whatever triggered this lock as unlocked for the session
    if (pendingGuildId) { unlockedGuilds.add(pendingGuildId); pendingGuildId = null; }
    if (pendingChannelId) { unlockedChannels.add(pendingChannelId); pendingChannelId = null; }
    if (pendingUserId) { unlockedUsers.add(pendingUserId); pendingUserId = null; }

    if (overlay) {
        overlay.leftAt = Date.now();
        stir();
        setTimeout(() => {
            removeOverlay();
            onActivity();
        }, 300);
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────

function parseIds(raw: string): Set<string> {
    return new Set(raw.split(",").map(s => s.trim()).filter(Boolean));
}

// ─── Channel select handler ───────────────────────────────────────────

function onChannelSelect({ guildId, channelId }: { guildId?: string; channelId?: string; }) {
    if (overlay) return;

    const once = settings.store.lockOncePerGuild;

    // channel lock
    if (channelId && parseIds(settings.store.lockedChannels).has(channelId)) {
        if (once && unlockedChannels.has(channelId)) return;
        pendingChannelId = channelId;
        lock();
        return;
    }

    // guild lock
    if (guildId && parseIds(settings.store.lockedGuilds).has(guildId)) {
        if (once && unlockedGuilds.has(guildId)) return;
        pendingGuildId = guildId;
        lock();
        return;
    }

    // DM lock
    if (!guildId && channelId) {
        const channel = ChannelStore.getChannel(channelId);

        if (channel?.isDM?.() || channel?.isGroupDM?.()) {
            const recipientId = channel.recipients?.[0];
            if (recipientId && parseIds(settings.store.lockedUsers).has(recipientId)) {
                if (once && unlockedUsers.has(recipientId)) return;
                pendingUserId = recipientId;
                lock();
            }
        }
    }
}

// ─── User ─────────────────────────────────────────────────────────────

function getUserAssets() {
    const user = UserStore.getCurrentUser();
    if (!user) return { avatarUrl: "", username: "User" };

    const avatarUrl = IconUtils.getUserAvatarURL(user, false, 128);

    return { avatarUrl, username: user.globalName || user.username || "User" };
}

// ─── Overlay ──────────────────────────────────────────────────────────
// Phoenix has no page to put an input in, so the screen is drawn over its window and the keys are kept from it.

function createOverlay() {
    const { avatarUrl, username } = getUserAssets();
    // Switching the plugin on locks at once, before anyone could have picked a password.
    const hint = settings.store.hint?.trim() || (settings.store.password === "1337" ? "The password is 1337 until you change it" : "");
    overlay = {
        avatarUrl, username, hint, value: "", error: "", errorAt: 0, shownAt: Date.now(), leftAt: 0,
        hovered: false
    };
    attempts = 0;
    lockUntil = 0;
    draw(true);
    stir();
}

function removeOverlay() {
    overlay = null;
    if (animation) { clearTimeout(animation); animation = null; }
    equicord.ui.overlay.draw([]);
}

/** Draws at the speed of a screen for a second after something happened. Then only the caret blinks, every 530 ms. */
function stir() {
    movedAt = Date.now();
    animate();
}

function animate() {
    if (animation) clearTimeout(animation);
    animation = setTimeout(() => {
        animation = null;
        if (!overlay) return;
        draw();
        animate();
    }, Date.now() - movedAt < 1500 ? 16 : 106);
}

let movedAt = 0;
let view = { width: 0, height: 0 };
let drawn = "";

function draw(force = false) {
    if (!overlay) return;
    // Null while another window is in front. What was drawn last stays.
    const seen = equicord.ui.overlay.viewport();
    if (seen) view = seen;
    if (overlay.username === "User" && UserStore.getCurrentUser()) Object.assign(overlay, getUserAssets());

    const boxes = lockScreen(overlay, view, Date.now());
    const text = JSON.stringify(boxes);
    if (!force && text === drawn) return;
    drawn = text;
    equicord.ui.overlay.draw(boxes);
}

let attempts = 0;
let lockUntil = 0;

function showError(msg: string) {
    if (!overlay) return;
    const shown = overlay;
    shown.error = msg;
    const at = shown.errorAt = Date.now();
    stir();
    setTimeout(() => {
        if (shown.errorAt !== at) return;
        shown.error = "";
        shown.value = "";
    }, 2800);
}

function tryUnlock() {
    if (!overlay || overlay.leftAt) return;
    const now = Date.now();
    if (now < lockUntil) {
        showError(`Too many attempts — wait ${Math.ceil((lockUntil - now) / 1000)}s`);
        return;
    }
    if (overlay.value === settings.store.password) { unlock(); return; }
    attempts++;
    if (attempts >= 5) {
        lockUntil = Date.now() + 15_000;
        attempts = 0;
        showError("Too many attempts — locked for 15s");
    } else {
        showError(`Wrong password  (${attempts} / 5)`);
    }
}

function typeKey({ key, keyChar, ctrl, meta, alt }: Equicord.KeyEvent) {
    if (!overlay) return;
    if (key === "enter") tryUnlock();
    else if (key === "backspace") overlay.value = ctrl ? "" : [...overlay.value].slice(0, -1).join("");
    else if (key === "v" && ctrl) overlay.value += equicord.native.readClipboard?.()?.replace(/[\r\n]/g, "") ?? "";
    else if (keyChar && (!ctrl && !meta || alt) && keyChar >= " ") overlay.value += keyChar;
    overlay.value = overlay.value.slice(0, 256);
    stir();
}

function onPointer({ type, x, y }: Equicord.OverlayPointer) {
    if (!overlay) return;
    const { arrow } = lockScreen.areas(overlay, view);
    const over = type !== "leave" && x >= arrow.x && x < arrow.x + arrow.width && y >= arrow.y && y < arrow.y + arrow.height;
    if (overlay.hovered !== over) stir();
    overlay.hovered = over;
    if (over && type === "down") tryUnlock();
}

// ─── Plugin ───────────────────────────────────────────────────────────

export default definePlugin({
    name: "DiscordLock",
    description: "Locks Discord on startup, on inactivity, and on specified servers/channels/DMs.",
    tags: ["Privacy", "Utility"],
    authors: [EquicordDevs.vejcowski],
    settings,

    start() {
        FluxDispatcher.subscribe("CHANNEL_SELECT", onChannelSelect);
        lockFull();
    },

    stop() {
        FluxDispatcher.unsubscribe("CHANNEL_SELECT", onChannelSelect);
        unbindActivity();
        removeOverlay();
    },

    phoenix: {
        gatewayBefore: {
            "equicord:keydown"(event: Equicord.KeyEvent) {
                if (!overlay) return;
                typeKey(event);
                // While it is locked, no key reaches Discord.
                return false;
            }
        },
        gateway: {
            "equicord:keydown": onActivity,
            "equicord:mouseup": onActivity,
            "equicord:wheel": onActivity,
            "equicord:overlay-pointer": onPointer
        }
    }
});
