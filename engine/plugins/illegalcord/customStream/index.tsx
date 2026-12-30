/*
 * Vencord, a Discord client mod
 * Copyright (c) 2024 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { findGroupChildrenByChildId, NavContextMenuPatchCallback } from "@api/ContextMenu";
import { migratePluginSettings } from "@api/Settings";
import ErrorBoundary from "@components/ErrorBoundary";
import { ImageIcon } from "@components/Icons";
import { EquicordDevs } from "@utils/constants";
import definePlugin from "@utils/types";
import { closeModal, Menu, openModal, UserStore } from "@webpack/common";

import { GalleryModal } from "./components/GalleryModal";
import { StreamPreviewPanelButton } from "./components/PanelButton";
import { markPatched } from "./health";
import { registerHotkey, unregisterHotkey } from "./hotkey";
import { OLD_PLUGIN_NAMES, T } from "./i18n";
import { getActiveProfile, getProfiles, loadLibrary, unloadLibrary } from "./library";
import {
    ensureCustomThumbnail,
    isOwnStreamEvent,
    onStreamEnded,
    onUploaderStarted,
    onUploadDone,
    onUploaderStopped,
    onVideoStateChanged,
    startOnAir,
    stopOnAir,
    pickThumbnail,
    streamKeyOf
} from "./onAir";
import { DEFAULT_HOTKEY, PLUGIN_NAME, settings, unwatchSettings, watchSettings } from "./settings";
import managedStyle from "./style.css?managed";
import { forgetAllThumbs } from "./thumbs";
import { logger } from "./utils";

migratePluginSettings(PLUGIN_NAME, ...OLD_PLUGIN_NAMES);

const GALLERY_MODAL_KEY = "custom-stream-preview-gallery";
let galleryOpen = false;
let generation = 0;

function openGallery() {
    if (galleryOpen) return;
    galleryOpen = true;
    openModal(props => <GalleryModal rootProps={props} />, {
        modalKey: GALLERY_MODAL_KEY,
        onCloseCallback: () => { galleryOpen = false; }
    });
}

function toggleGallery() {
    if (!galleryOpen) {
        openGallery();
        return;
    }
    closeModal(GALLERY_MODAL_KEY);
    galleryOpen = false;
}

const streamContextMenuPatch: NavContextMenuPatchCallback = (children, { stream }: { stream?: { ownerId: string; }; }) => {
    if (!stream || stream.ownerId !== UserStore.getCurrentUser()?.id) return;

    const item = (
        <Menu.MenuItem
            id="custom-stream-preview"
            label={T.contextMenuItem}
            icon={ImageIcon}
            action={openGallery}
        />
    );

    const group = findGroupChildrenByChildId(["fullscreen", "popout"], children);
    if (group) group.push(item);
    else children.push(<Menu.MenuSeparator />, item);
};

const PanelButton = ErrorBoundary.wrap(
    (props: { nameplate?: unknown; }) => <StreamPreviewPanelButton nameplate={props?.nameplate} onOpen={openGallery} />,
    { noop: true }
);

export default definePlugin({
    name: "CustomStream-Preview",
    description: "Replace your stream preview with your own images, with profiles and a slideshow.",
    authors: [EquicordDevs.TopQ],
    settings,
    managedStyle,

    phoenix: {
        // The preview Phoenix sends for your own stream.
        onBeforeRestRequest(request: { method: string; url: string; body: any; }) {
            const key = request.method === "POST" && /\/streams\/([^/?]+)\/preview/.exec(request.url)?.[1];
            if (!key || !request.body?.thumbnail) return;
            onUploaderStarted(decodeURIComponent(key));
            const original = request.body.thumbnail;
            request.body = { ...request.body, thumbnail: ensureCustomThumbnail(pickThumbnail(() => original)) };
            onUploadDone();
        }
    },

    userAreaButton: {
        icon: ImageIcon,
        render: PanelButton
    },

    flux: {
        RTC_CONNECTION_VIDEO(event: { guildId?: string | null; channelId: string; userId: string; streamId?: string | null; context?: string; }) {
            if (event.context !== "stream" || event.streamId == null || event.userId !== UserStore.getCurrentUser()?.id) return;
            onUploaderStarted(streamKeyOf(event.guildId, event.channelId, event.userId));
        },
        STREAM_DELETE(event: { streamKey?: string; }) {
            if (isOwnStreamEvent(event)) onStreamEnded();
        },
        STREAM_STOP(event: { streamKey?: string; }) {
            if (isOwnStreamEvent(event)) onStreamEnded();
        },
        CONNECTION_OPEN: onUploaderStopped,
        LOGOUT: onStreamEnded,
        MEDIA_ENGINE_VIDEO_STATE_CHANGED({ videoState }: { videoState?: string; }) {
            onVideoStateChanged(videoState === "paused");
        }
    },

    contextMenus: {
        "stream-context": streamContextMenuPatch
    },

    toolboxActions() {
        return <Menu.MenuItem id="custom-stream-gallery" label={T.toolboxOpen} action={openGallery} />;
    },


    async start() {
        // Both are places Phoenix itself has, so nothing has to be found in a page first.
        markPatched("thumbnail");
        markPatched("upload");
        const run = ++generation;
        registerHotkey(() => settings.store.hotkey || DEFAULT_HOTKEY, toggleGallery);
        watchSettings();

        await loadLibrary();
        if (run !== generation) return;
        await startOnAir();
        if (run !== generation) return;

        const active = getActiveProfile();
        logger.info(`Loaded ${getProfiles().length} profiles, "${active.name}" is active with ${active.images.length} images`);

    },

    stop() {
        generation++;
        unregisterHotkey();
        unwatchSettings();
        stopOnAir();
        unloadLibrary();
        forgetAllThumbs();
        closeModal(GALLERY_MODAL_KEY);
        galleryOpen = false;
    }
});
