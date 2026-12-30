import { definePluginSettings } from "@api/Settings";
import { RelationshipStore, UserStore } from "@api/Stores";
import { addUserAreaButton, updateUserAreaButton } from "@api/UserArea";
import { Devs, EquicordDevs } from "@utils/constants";
import { openModal } from "@utils/modal";
import { openUserProfile } from "@utils/native";
import definePlugin, { OptionType } from "@utils/types";

const settings = definePluginSettings({
    showPanel: {
        description: "Show spectators under screenshare panel",
        type: OptionType.BOOLEAN,
        default: true,
        onChange: refresh,
    },
});

interface Stream {
    stream_key: string;
    viewer_ids?: string[];
}

const button = "stream-viewers";
let facesShown = false;
let removeButton: (() => void) | undefined;
let panel: Equicord.CustomModalHandle | undefined;
let streamKey = "";
let viewers: string[] = [];

function spectators() {
    return viewers.flatMap(id => {
        const user = UserStore.getUser(id);
        if (!user) return [];
        const name = RelationshipStore.getRelationship(id)?.nickname || user.global_name || user.username;
        return [{ id, name }];
    });
}

function render(): Equicord.UiNode {
    if (!viewers.length) return { type: "text", text: "No spectators", color: "muted" };
    const users = spectators();
    const missing = viewers.length - users.length;
    return {
        type: "scroll", id: button, maxHeight: 360, gap: 6,
        children: [
            { type: "text", text: `Spectators (${viewers.length})` },
            ...users.map(({ id, name }): Equicord.UiNode => ({
                type: "row", gap: 6, action: id, hover: true, children: [
                    { type: "avatar", userId: id, name, size: 28 },
                    { type: "text", text: name },
                ],
            })),
            ...(missing ? [{ type: "text" as const, text: "+" + missing, color: "muted" }] : []),
        ],
    };
}

function openViewers() {
    if (panel || !streamKey) return;
    const modal = openModal({
        title: "Stream Spectators",
        body: render(),
        onAction(id) {
            if (viewers.includes(id)) openUserProfile?.(id);
        },
        onClose() {
            if (panel === modal) panel = undefined;
        },
    });
    if (modal.native) panel = modal;
}

/** The names and faces above the voice panel, up to 12 as on Electron. */
function faces(): Equicord.UiNode {
    const users = spectators();
    const shown = users.slice(0, users.length > 12 ? 11 : 12);
    const more = viewers.length - shown.length;
    return {
        type: "box", column: true, padding: [8], rowGap: 6, children: [
            { type: "text", text: `Spectators (${viewers.length})`, size: 12, weight: 600 },
            viewers.length ? {
                type: "row", gap: 4, wrap: true, align: "center", children: [
                    ...shown.map(({ id, name }): Equicord.UiNode => ({
                        type: "row", action: id, hover: true, tooltip: name, children: [{ type: "avatar", userId: id, name, size: 24 }],
                    })),
                    ...(more ? [{ type: "row" as const, action: "all", hover: true, children: [{ type: "text" as const, text: "+" + more, color: "muted" }] }] : []),
                ],
            } : { type: "text", text: "No spectators", color: "muted" },
        ],
    };
}

function showFaces() {
    const slot = equicord.ui.userPanel;
    if (!streamKey || !settings.store.showPanel) {
        if (facesShown) slot.remove(button);
        facesShown = false;
        return;
    }
    const meta = {
        node: faces(),
        onClick({ action }: { action?: string; }) {
            if (action === "all") openViewers();
            else if (action && viewers.includes(action)) openUserProfile?.(action);
        },
    };
    if (facesShown) slot.update(button, meta);
    else slot.add(button, meta);
    facesShown = true;
}

function refresh() {
    showFaces();
    if (!streamKey) return;
    const names = spectators().map(user => user.name);
    if (names.length < viewers.length) names.push("+" + (viewers.length - names.length));
    const meta = {
        label: String(viewers.length), showLabel: settings.store.showPanel,
        icon: "icons/Eye.svg", tooltip: viewers.length ? [`Spectators (${viewers.length})`, ...names].join("\n") : "No spectators",
        onClick: openViewers,
    };
    if (removeButton) updateUserAreaButton(button, meta);
    else removeButton = addUserAreaButton(button, meta);
    panel?.update({ body: render() });
}

function clear() {
    streamKey = "";
    viewers = [];
    showFaces();
    removeButton?.();
    removeButton = undefined;
    panel?.close();
    panel = undefined;
}

function update({ stream_key, viewer_ids }: Stream) {
    const self = UserStore.getCurrentUser()?.id;
    if (!self || typeof stream_key !== "string" || stream_key.split(":").at(-1) !== self) return;
    if (streamKey !== stream_key) {
        clear();
        streamKey = stream_key;
    }
    if (Array.isArray(viewer_ids)) viewers = [...new Set(viewer_ids.filter(id => /^\d+$/.test(id) && id !== self))];
    refresh();
}

definePlugin({
    name: "WhosWatching",
    description: "See who is watching your screen share from the user area.",
    tags: ["Activity"],
    authors: [EquicordDevs.Fres, Devs.thororen],
    settings,
    gateway: {
        READY: clear,
        USER_UPDATE: refresh,
        RELATIONSHIP_ADD: refresh,
        RELATIONSHIP_UPDATE: refresh,
        RELATIONSHIP_REMOVE: refresh,
        STREAM_CREATE: update,
        STREAM_UPDATE: update,
        STREAM_DELETE({ stream_key }: Stream) {
            if (stream_key === streamKey) clear();
        },
        VOICE_STATE_UPDATE({ user_id, channel_id, self_stream }) {
            if (user_id === UserStore.getCurrentUser()?.id && (!channel_id || self_stream === false)) clear();
        },
    },
    stop: clear,
});
