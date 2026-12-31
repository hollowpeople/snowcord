/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Only the settings are here. The plugin itself is in Rust, in crates/equicord-loader/src/plugins/nitro_sniper.rs.

import { showNotification } from "@api/Notifications";
import { definePluginSettings } from "@api/Settings";
import { Button } from "@components/Button";
import { SniperLegalWarning } from "@illegalcordplugins/legalWarnings";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { OptionType } from "@utils/types";
import { showToast } from "@webpack/common";

import { job } from "../_runtime/node";

function TestWebhookButton() {
    const { webhookUrl } = settings.use(["webhookUrl"]);

    return (
        <Button
            disabled={webhookUrl.trim().length === 0}
            onClick={() => {
                void job("nitroSniperTestWebhook", webhookUrl)
                    .then(() => {
                        showToast({ text: "Test webhook sent successfully.", variant: "success" });
                    })
                    .catch((error: unknown) => {
                        showToast({ text: error instanceof Error ? error.message : "Failed to send test webhook.", variant: "critical" });
                    });
            }}
        >
            Send Test Webhook
        </Button>
    );
}

const settings = definePluginSettings({
    preCheckGiftCodes: {
        type: OptionType.BOOLEAN,
        description: "Skip gifts Discord already knows are unavailable without waiting for a network check.",
        default: true,
        restartNeeded: false
    },
    ignoreOwnGiftLinks: {
        type: OptionType.BOOLEAN,
        description: "Do not redeem Nitro gift links from messages sent by you.",
        default: false,
        restartNeeded: false
    },
    webhookUrl: {
        type: OptionType.STRING,
        description: "Discord webhook URL to notify after each redeem attempt. Leave empty to disable.",
        default: "",
        restartNeeded: false
    },
    testWebhook: {
        type: OptionType.COMPONENT,
        description: "Send a test message to the configured webhook.",
        component: TestWebhookButton
    }
});

export default definePlugin({
    name: "NitroSniper",
    description: "Automatically redeems Nitro gift links sent in chat. This breaks Discord's rules and can get your account banned. If a gift asks for a CAPTCHA, it tells you to redeem it yourself. It was only tested with made-up codes.",
    authors: [
        EquicordDevs.neoarz,
        EquicordDevs.irritably
    ],
    tags: ["Chat", "Utility"],
    searchTerms: ["nitro", "gift", "redeem", "snipe"],
    settings,
    settingsAboutComponent: SniperLegalWarning,

    phoenix: {
        gateway: {
            "equicord:nitro-sniper-captcha"({ code }: { code: string; }) {
                const link = `https://discord.gift/${code}`;
                showNotification({
                    title: "A gift needs a CAPTCHA",
                    body: `NitroSniper stopped. Click to redeem it yourself: ${link}`,
                    permanent: true,
                    onClick: () => equicord.native.openExternal?.(link)
                });
            }
        }
    },

    start() {
        equicord.native.nitroSniperStart?.();
    },

    stop() {
        equicord.native.nitroSniperStop?.();
    }
});
