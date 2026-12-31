/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { addGatewayListener, sendGatewayPayload } from "@api/Gateway";
import { draw, type OverlayPointer, viewport } from "@api/Overlay";
import { definePluginSettings, Settings } from "@api/Settings";
import { ChannelStore, GuildStore, MediaEngineStore, PresenceStore, RelationshipStore, UserStore, VoiceActions, VoiceStateStore } from "@api/Stores";
import { showToast } from "@utils/native";
import definePlugin, { OptionType } from "@utils/types";

import { type Action, type Frame, Island, type IslandNotification, IslandType, type Pointer, type Track, type WebTrack } from "./island";
import type { IslandColor } from "./style";

interface IslandPosition {
    x: number;
    y: number;
}

interface SwipeStart {
    action: Action | "summary" | null;
    dragging: boolean;
    position: IslandPosition | null;
    startedAt: number;
    x: number;
    y: number;
}

const NOTIFICATION_DURATION = 5000;
const SPOTIFY_IDLE_DURATION = 60_000;
const SWIPE_MIN_DISTANCE = 48;
const SWIPE_MIN_DURATION = 120;
const DRAG_HOLD_DURATION = 350;
const DRAG_MIN_DISTANCE = 6;
const LOOP_FRAME = 33;

const settings = definePluginSettings({
    islandColor: {
        description: "Choose the Dynamic Island color.",
        type: OptionType.SELECT,
        options: [
            { label: "Transparent", value: "transparent", default: true },
            { label: "Discord theme", value: "theme" },
            { label: "AMOLED", value: "amoled" },
            { label: "White", value: "white" },
            { label: "Light blue", value: "blue" },
            { label: "Pink", value: "pink" },
        ],
    },
    keepIslandVisible: {
        description: "Keep the Dynamic Island visible when no activity is active.",
        type: OptionType.BOOLEAN,
        default: false,
    },
    enableDrag: {
        description: "Hold the Island briefly, then drag to move it. Quick swipes still switch activities.",
        type: OptionType.BOOLEAN,
        default: true,
    },
    resetPosition: {
        description: "Reset the Dynamic Island's position",
        type: OptionType.COMPONENT,
        render(): Equicord.UiNode {
            return { type: "button", id: "island-reset-position", label: "Reset position", action: "reset" };
        },
        onAction(action: string) {
            if (action === "reset") settings.store.position = "";
        },
    },
    showSpotifyIsland: {
        description: "Show Spotify activity in the Dynamic Island.",
        type: OptionType.BOOLEAN,
        default: true,
    },
    showSoundCloudIsland: {
        description: "Show SoundCloud playback from the WebNowPlaying browser extension.",
        type: OptionType.BOOLEAN,
        default: true,
        onChange: watchSoundCloud,
    },
    soundCloudSetup: {
        description: "SoundCloud setup",
        type: OptionType.COMPONENT,
        render(): Equicord.UiNode {
            const paragraph = (text: string): Equicord.UiNode => ({ type: "text", text, size: 12, color: "muted" });
            return {
                type: "stack",
                gap: 6,
                children: [
                    paragraph("SoundCloud requires the WebNowPlaying browser extension, for Firefox / Waterfox or Chrome / Brave / Slap / Edge. Playback and controls are available in your Dynamic Island."),
                    paragraph("In WebNowPlaying settings, open Adapters and add an enabled custom adapter on port 8975. Keep Show SoundCloud Island enabled here, then play a track on SoundCloud. If you installed the extension while SoundCloud was open, reload that tab."),
                ],
            };
        },
    },
    showVoiceIsland: {
        description: "Show Discord call controls in the Dynamic Island.",
        type: OptionType.BOOLEAN,
        default: true,
    },
    showScreenShareIsland: {
        description: "Show screen sharing status, timer, and quick stop controls in the Dynamic Island.",
        type: OptionType.BOOLEAN,
        default: true,
    },
    morphNotifications: {
        description: "Temporarily morph the Dynamic Island for direct messages and mentions.",
        type: OptionType.BOOLEAN,
        default: false,
        onChange: () => setIslandNotification(null),
    },
    showSpotifyPanel: {
        description: "Show the Spotify player in the Discord user panel.",
        type: OptionType.BOOLEAN,
        default: false,
        onChange: showSpotifyPanel,
    },
    position: {
        description: "Where the Dynamic Island was dragged to",
        type: OptionType.STRING,
        default: "",
        hidden: true,
    },
});

const island = new Island();
const pointer: Pointer = { x: -1, y: -1, inside: false, pressed: false };
let expanded = false;
let primaryIsland: IslandType = IslandType.ScreenShare;
let notification: (IslandNotification & { shownAt: number; }) | null = null;
let browserTrack: WebTrack | null = null;
let spotifyTrack: Track | null = null;
let isPlaying = false;
let pausedAt = 0;
let stream: { key: string; startedAt: number; viewers: number; } | null = null;
let swipeStart: SwipeStart | null = null;
let dragPosition: IslandPosition | null = null;
let activeIslands: IslandType[] = [];
let frame: Frame | null = null;
let view = { width: 0, height: 0 };
let theme: Record<string, string> = {};
let dirty = true;
let running = false;
let drawnAt = 0;
let checkedAt = 0;

const update = () => {
    dirty = true;
    wake(0);
};

function savedPosition(): IslandPosition | null {
    const [x, y] = String(settings.store.position || "").split(",").map(Number);
    return Number.isFinite(x) && Number.isFinite(y) ? { x, y } : null;
}

function showSpotifyPanel(value: boolean) {
    if (Settings.plugins.MusicControls) Settings.plugins.MusicControls.showSpotifyControls = value;
}

function setIslandNotification(next: IslandNotification | null) {
    notification = next && { ...next, shownAt: Date.now() };
    update();
}

function watchSoundCloud() {
    browserTrack = null;
    const track = equicord.native.webNowPlaying?.(settings.store.showSoundCloudIsland, "island");
    if (settings.store.showSoundCloudIsland) browserTrack = track ?? null;
    update();
}

function controlSoundCloud(action: "play" | "pause" | "previous" | "next") {
    if (!equicord.native.controlWebNowPlaying?.(action)) showToast?.("SoundCloud is no longer connected.", "critical");
}

function controlSpotify(action: "playpause" | "previous" | "next") {
    if (!equicord.native.controlSpotify?.(action)) showToast?.("Open the Spotify app on this computer to control it from here.", "critical");
}

/** Phoenix keeps no Spotify player state, so the track is the one in your own activity, which Spotify clears on pause. */
function readSpotify() {
    const activities: Record<string, any>[] = PresenceStore.getStatus()?.activities ?? [];
    const activity = Array.isArray(activities) ? activities.find(a => Number(a?.type) === 2 && /^spotify$/i.test(String(a.name ?? ""))) : undefined;
    if (!activity) {
        if (isPlaying) {
            isPlaying = false;
            pausedAt = Date.now();
            update();
        }
        return;
    }
    const art = String(activity.assets?.large_image ?? "");
    const track: Track = {
        id: String(activity.sync_id ?? `${activity.state}:${activity.details}`),
        name: String(activity.details ?? ""),
        artist: String(activity.state ?? "").replaceAll("; ", ", "),
        cover: art.startsWith("spotify:") ? `https://i.scdn.co/image/${art.slice(8)}` : "",
    };
    if (isPlaying && track.id === spotifyTrack?.id && track.cover === spotifyTrack.cover) return;
    spotifyTrack = track;
    isPlaying = true;
    update();
}

function streamOwner(key: unknown): string | null {
    return typeof key === "string" ? key.split(":").at(-1) ?? null : null;
}

function stopScreenShare() {
    if (stream) sendGatewayPayload(19, { stream_key: stream.key });
}

function disconnect() {
    sendGatewayPayload(4, { guild_id: null, channel_id: null, self_mute: MediaEngineStore.isSelfMute(), self_deaf: MediaEngineStore.isSelfDeaf() });
}

function run(action: Action) {
    switch (action) {
        case "stream-stop": return stopScreenShare();
        case "spotify-previous": return controlSpotify("previous");
        case "spotify-next": return controlSpotify("next");
        case "spotify-toggle": return controlSpotify("playpause");
        case "soundcloud-previous": return controlSoundCloud("previous");
        case "soundcloud-next": return controlSoundCloud("next");
        case "soundcloud-toggle": return controlSoundCloud(browserTrack?.playing ? "pause" : "play");
        case "voice-mute": return void VoiceActions.toggleSelfMute();
        case "voice-deafen": return void VoiceActions.toggleSelfDeaf();
        case "voice-disconnect": return disconnect();
    }
}

function cyclePrimary(direction: 1 | -1) {
    const primary = currentPrimary();
    if (activeIslands.length < 2 || !primary) return;
    primaryIsland = activeIslands[(activeIslands.indexOf(primary) + direction + activeIslands.length) % activeIslands.length];
}

const currentPrimary = () => activeIslands.includes(primaryIsland) ? primaryIsland : activeIslands[0];

function beginSwipe({ x, y }: OverlayPointer) {
    if (!frame) return;
    const { bounds } = frame;
    const state = readState();
    const action = island.hit(x, y, bounds, state ? island.summaryHeight(state) : 0);
    swipeStart = {
        action,
        dragging: false,
        position: settings.store.enableDrag && action === "summary" ? { x: bounds.x + bounds.width / 2, y: bounds.y } : null,
        startedAt: Date.now(),
        x,
        y,
    };
}

function moveIsland({ x, y }: OverlayPointer) {
    const start = swipeStart;
    if (!start?.position || !frame) return;
    const distanceX = x - start.x;
    const distanceY = y - start.y;
    if (!start.dragging) {
        if (Math.hypot(distanceX, distanceY) < DRAG_MIN_DISTANCE) return;
        if (Date.now() - start.startedAt < DRAG_HOLD_DURATION) {
            start.position = null;
            return;
        }
        start.dragging = true;
    }
    const { width, height } = frame.bounds;
    dragPosition = {
        x: Math.max(width / 2 + 8, Math.min(view.width - width / 2 - 8, start.position.x + distanceX)),
        y: Math.max(8, Math.min(view.height - height - 8, start.position.y + distanceY)),
    };
}

function finishSwipe({ x, y }: OverlayPointer) {
    const start = swipeStart;
    swipeStart = null;
    if (!start || !frame) return;
    if (start.dragging) {
        if (dragPosition) settings.store.position = `${Math.round(dragPosition.x)},${Math.round(dragPosition.y)}`;
        dragPosition = null;
        return;
    }
    const state = readState();
    const over = state && island.hit(x, y, frame.bounds, island.summaryHeight(state));
    if (start.action !== "summary") {
        if (start.action && over === start.action) run(start.action);
        return;
    }
    const distanceX = x - start.x;
    const distanceY = y - start.y;
    if (Date.now() - start.startedAt >= SWIPE_MIN_DURATION && Math.abs(distanceX) >= SWIPE_MIN_DISTANCE && Math.abs(distanceX) > Math.abs(distanceY)) {
        cyclePrimary(distanceX > 0 ? 1 : -1);
        return;
    }
    if (over !== "summary") return;
    setIslandNotification(null);
    expanded = !expanded;
}

function onPointer(event: OverlayPointer) {
    if (!frame) return;
    const { bounds } = frame;
    pointer.x = event.x;
    pointer.y = event.y;
    pointer.inside = event.type !== "leave" && event.x >= bounds.x && event.x < bounds.x + bounds.width && event.y >= bounds.y && event.y < bounds.y + bounds.height;
    if (event.type === "down") {
        pointer.pressed = true;
        beginSwipe(event);
    } else if (event.type === "move") {
        moveIsland(event);
    } else if (event.type === "up") {
        pointer.pressed = false;
        finishSwipe(event);
    }
    const state = readState();
    const over = pointer.inside && state ? island.hit(event.x, event.y, bounds, island.summaryHeight(state)) : null;
    island.setHovered(over === "summary" ? null : over);
    update();
}

function readState() {
    const store = settings.store;
    const me = UserStore.getCurrentUser()?.id;
    const voice = store.showVoiceIsland && me ? VoiceStateStore.getVoiceStateForUser(me) : undefined;
    const channelId: string | undefined = voice?.channel_id || undefined;
    const channelName = (id: string | undefined) => String((id && ChannelStore.getChannel(id)?.name) ?? "");
    const idleTrack = !isPlaying && Date.now() - pausedAt >= SPOTIFY_IDLE_DURATION;
    const track = store.showSpotifyIsland && !idleTrack ? spotifyTrack : null;
    const soundCloud = store.showSoundCloudIsland ? browserTrack : null;
    const sharing = store.showScreenShareIsland ? stream : null;

    activeIslands = [];
    if (sharing) activeIslands.push(IslandType.ScreenShare);
    if (soundCloud) activeIslands.push(IslandType.SoundCloud);
    if (track) activeIslands.push(IslandType.Spotify);
    if (channelId) activeIslands.push(IslandType.Voice);
    const idle = !activeIslands.length;
    if (!idle || notification || store.keepIslandVisible) {
        return {
            color: store.islandColor as IslandColor,
            theme,
            expanded,
            dragging: dragPosition != null,
            position: dragPosition ?? savedPosition(),
            notification,
            islands: activeIslands,
            primary: currentPrimary(),
            stream: sharing && { name: channelName(sharing.key.split(":").at(-2)), startedAt: sharing.startedAt, viewers: sharing.viewers },
            track,
            isPlaying,
            soundCloud,
            voice: channelId ? {
                name: channelName(channelId),
                participants: VoiceStateStore.getVoiceStatesForChannel(channelId).length,
                muted: MediaEngineStore.isSelfMute(),
                deafened: MediaEngineStore.isSelfDeaf(),
            } : null,
        };
    }
    return null;
}

let timer: number | undefined;
let wakesAt = 0;
/** Runs `tick` in `ms` at the latest. */
function wake(ms: number) {
    const at = Date.now() + ms;
    if (!running || timer !== undefined && wakesAt <= at) return;
    clearTimeout(timer);
    wakesAt = at;
    timer = setTimeout(() => {
        timer = undefined;
        tick();
        // Only what moves is drawn at the speed of a screen.
        const { moving } = frame ?? {};
        wake(dirty || moving && moving !== "no" ? moving === "loop" ? LOOP_FRAME : 16 : 100);
    }, ms);
}

function tick() {
    const now = Date.now();
    if (now - checkedAt >= 500) {
        checkedAt = now;
        readSpotify();
        // The timer counts seconds, and Phoenix tells no plugin about a new window size or theme.
        dirty = true;
    }
    if (notification && now - notification.shownAt >= NOTIFICATION_DURATION) setIslandNotification(null);
    const moving = frame?.moving ?? "no";
    if (!dirty && (moving === "no" || moving === "loop" && now - drawnAt < LOOP_FRAME)) return;

    const seen = viewport();
    if (seen) {
        view = seen;
        theme = seen.colors ?? {};
    }
    const wasIdle = !activeIslands.length;
    const state = view.width ? readState() : null;
    if (!activeIslands.length && !wasIdle) {
        expanded = false;
        if (state) state.expanded = false;
    }
    dirty = false;
    drawnAt = now;
    if (!state) {
        if (!frame) return;
        frame = null;
        expanded = false;
        island.hide();
        draw([]);
        return;
    }
    island.setPointer(pointer, frame?.bounds ?? null);
    frame = island.render(state, view, pointer, now);
    draw(frame.boxes);
}

const cleanups: (() => void)[] = [];

definePlugin({
    name: "SnowcordDynamicIsland",
    description: "Adds a Dynamic Island for Spotify, SoundCloud, calls, screen sharing, and notifications.",
    authors: [{ name: "irritably", id: "0" }],
    tags: ["Media", "Voice"],
    settings,

    start() {
        showSpotifyPanel(settings.store.showSpotifyPanel);
        watchSoundCloud();
        readSpotify();
        cleanups.push(
            addGatewayListener("equicord:overlay-pointer", onPointer),
            addGatewayListener("equicord:self-voice-state", update),
            addGatewayListener("equicord:web-now-playing", ({ track, error }: { track: WebTrack | null; error: string | null; }) => {
                if (!settings.store.showSoundCloudIsland) return;
                browserTrack = track;
                if (error) showToast?.(error, "critical");
                update();
            }),
        );
        running = true;
        wake(0);
    },

    stop() {
        running = false;
        clearTimeout(timer);
        timer = undefined;
        equicord.native.webNowPlaying?.(false, "island");
        for (const cleanup of cleanups.splice(0)) cleanup();
        setIslandNotification(null);
        draw([]);
    },

    gateway: {
        VOICE_STATE_UPDATE: update,
        CHANNEL_UPDATE: update,

        STREAM_CREATE(data: { stream_key?: string; viewer_ids?: string[]; }) {
            if (!data.stream_key || streamOwner(data.stream_key) !== UserStore.getCurrentUser()?.id) return;
            stream = { key: data.stream_key, startedAt: Date.now(), viewers: data.viewer_ids?.length ?? 0 };
            update();
        },

        STREAM_UPDATE(data: { stream_key?: string; viewer_ids?: string[]; }) {
            if (stream?.key !== data.stream_key || !stream || !data.viewer_ids) return;
            stream.viewers = data.viewer_ids.length;
            update();
        },

        STREAM_DELETE(data: { stream_key?: string; }) {
            if (stream?.key !== data.stream_key) return;
            stream = null;
            update();
        },

        MESSAGE_CREATE(message: Record<string, any>) {
            if (!settings.store.morphNotifications) return;
            const me = UserStore.getCurrentUser();
            if (!me || !message.author || message.author.id === me.id) return;
            const channel = ChannelStore.getChannel(message.channel_id);
            if (!channel || RelationshipStore.getRelationship(message.author.id)?.type === 2) return;

            const guildId = message.guild_id ?? channel.guild_id;
            if (guildId && !message.mentions?.some((mention: string | { id: string; }) => (typeof mention === "string" ? mention : mention.id) === me.id)
                && !message.mention_everyone) {
                const members: any[] = GuildStore.getGuildField(guildId, "members") ?? [];
                const roles: string[] | undefined = members.find(m => (m?.user?.id ?? m?.user_id) === me.id)?.roles;
                if (!roles || !message.mention_roles?.some((roleId: string) => roles.includes(roleId))) return;
            }

            const { author } = message;
            setIslandNotification({
                avatarUrl: author.avatar
                    ? `https://cdn.discordapp.com/avatars/${author.id}/${author.avatar}.webp?size=64`
                    : `https://cdn.discordapp.com/embed/avatars/${Number((BigInt(author.id) >> 22n) % 6n)}.png`,
                body: message.content?.trim() || (message.attachments?.length ? "Sent an attachment." : "Sent a message."),
                id: message.id,
                title: author.global_name ?? author.username,
            });
        },
    },
});
