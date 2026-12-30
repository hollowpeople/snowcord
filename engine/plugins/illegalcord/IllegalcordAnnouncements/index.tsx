/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import "./styles.css";

import { definePluginSettings } from "@api/Settings";
import { BaseText } from "@components/BaseText";
import { Button } from "@components/Button";
import ErrorBoundary from "@components/ErrorBoundary";
import { GithubIcon, OpenExternalIcon } from "@components/Icons";
import { EquicordDevs } from "@utils/constants";
import { classNameFactory } from "@utils/css";
import definePlugin, { OptionType } from "@utils/types";
import type { RenderModalProps } from "@vencord/discord-types";
import { closeModal, Modal, openModal } from "@webpack/common";

const RELEASES_URL = "https://github.com/hollowpeople/snowcord/releases";
const GITHUB_URL = "https://github.com/hollowpeople/snowcord";
const cl = classNameFactory("vc-illegalcord-announcements-");
const DISCORD_LOCK_UNLOCKED_EVENT = "vencord-discordlock-unlocked";

let hasOpened = false;
let pendingOpen = false;
let pendingForceOpen = false;

const settings = definePluginSettings({
    hideFromToolbox: {
        type: OptionType.BOOLEAN,
        description: "Hide this plugin from Equicord Toolbox.",
        default: true
    },
    showStartupModal: {
        type: OptionType.BOOLEAN,
        description: "Show the Snowcord announcements popup on startup.",
        default: true
    }
});

interface AnnouncementModalProps {
    modalProps: RenderModalProps;
}

function openExternal(url: string) {
    VencordNative.native.openExternal(url);
}

function isDiscordLockActive() {
    return document.documentElement.dataset.discordLockActive === "true" || document.getElementById("vcl-overlay") != null;
}

function deferUntilDiscordUnlock(force: boolean) {
    pendingForceOpen ||= force;
    if (pendingOpen) return;

    pendingOpen = true;
    window.addEventListener(DISCORD_LOCK_UNLOCKED_EVENT, () => {
        const forceOpen = pendingForceOpen;
        pendingOpen = false;
        pendingForceOpen = false;
        openSnowcordAnnouncementModal(forceOpen);
    }, { once: true });
}

function SnowcordAnnouncementModal({ modalProps }: AnnouncementModalProps) {
    const dismissForever = () => {
        settings.store.showStartupModal = false;
        modalProps.onClose();
    };

    return (
        <Modal
            {...modalProps}
            size="md"
            title={<BaseText tag="h2" size="lg" weight="semibold" className={cl("title")}>Snowcord Updates</BaseText>}
            subtitle="See what is new, download the latest version, and tell us when something does not work."
            actions={[
                {
                    text: "Do not show again",
                    variant: "secondary",
                    onClick: dismissForever
                },
                {
                    text: "Continue",
                    variant: "primary",
                    onClick: modalProps.onClose
                }
            ]}
        >
            <div className={cl("modal")}>
            <div className={cl("content")}>
                <div className={cl("actions")}>
                    <section className={cl("action")}>
                        <div>
                            <BaseText size="md" weight="semibold">New versions</BaseText>
                            <BaseText tag="p" size="sm" color="text-muted">
                                Every update and what changed in it lives here.
                            </BaseText>
                        </div>
                        <Button onClick={() => openExternal(RELEASES_URL)} className={cl("action-button")}>
                            See updates
                            <OpenExternalIcon height={16} width={16} />
                        </Button>
                    </section>

                    <section className={cl("action")}>
                        <div>
                            <BaseText size="md" weight="semibold">Source code</BaseText>
                            <BaseText tag="p" size="sm" color="text-muted">
                                Star the GitHub repository if Snowcord is useful to you.
                            </BaseText>
                        </div>
                        <Button variant="secondary" onClick={() => openExternal(GITHUB_URL)} className={cl("action-button")}>
                            Star on GitHub
                            <GithubIcon height={16} width={16} />
                        </Button>
                    </section>
                </div>
            </div>
            </div>
        </Modal>
    );
}

const SafeSnowcordAnnouncementModal = ErrorBoundary.wrap(SnowcordAnnouncementModal, { noop: true });

function SnowcordAnnouncementSettings() {
    return (
        <div className={cl("settings")}>
            <BaseText tag="p" size="sm" color="text-muted">
                You can reopen the announcement popup here whenever you want.
            </BaseText>
            <Button size="small" onClick={() => openSnowcordAnnouncementModal(true)}>
                Open popup
            </Button>
        </div>
    );
}

const SafeSnowcordAnnouncementSettings = ErrorBoundary.wrap(SnowcordAnnouncementSettings, { noop: true });

export function openSnowcordAnnouncementModal(force = false) {
    if (!force && (!settings.store.showStartupModal || hasOpened)) return;
    if (isDiscordLockActive()) {
        deferUntilDiscordUnlock(force);
        return;
    }

    hasOpened = true;
    const modalKey = openModal(modalProps => (
        <ErrorBoundary noop onError={() => closeModal(modalKey)}>
            <SafeSnowcordAnnouncementModal modalProps={modalProps} />
        </ErrorBoundary>
    ));
}

export default definePlugin({
    name: "SnowcordAnnouncements",
    description: "Shows where to find Snowcord updates and its GitHub page.",
    tags: ["Utility"],
    authors: [EquicordDevs.irritably],
    required: true,
    enabledByDefault: true,
    settings,
    settingsAboutComponent: SafeSnowcordAnnouncementSettings,
    get toolboxActions(): Record<string, () => void> {
        if (settings.store.hideFromToolbox) return {};

        return {
            "Open Snowcord popup": () => openSnowcordAnnouncementModal(true)
        };
    },
    flux: {
        POST_CONNECTION_OPEN() {
            openSnowcordAnnouncementModal();
        }
    }
});
