/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { isSettingHidden } from "@api/PluginManager";
import { useSettings } from "@api/Settings";
import ErrorBoundary from "@components/ErrorBoundary";
import { Heading } from "@components/Heading";
import { Paragraph } from "@components/Paragraph";
import { SettingsTab, wrapTab } from "@components/settings";
import { OptionComponentMap } from "@components/settings/tabs/plugins/components";
import { Margins } from "@utils/margins";
import { React, TabBar, useState } from "@webpack/common";

import { settings } from "./index";
import { RequestPanel } from "./RequestPanel";
import { SecurityPanel } from "./SecurityPanel";

type SettingKey = keyof typeof settings.def;

interface SettingsGroup {
    title: string;
    description: string;
    keys: readonly SettingKey[];
}

const PLUGIN_SETTINGS_PATHS: Array<"plugins.DiscordHardened.*"> = ["plugins.DiscordHardened.*"];
const REQUEST_SETTINGS = ["requestLogLimit", "requestLogRetention", "blockedRequestUrls", "allowedRequestUrls"] as const;
const SETTINGS_GROUPS = [
    {
        title: "Embeds and attachments",
        description: "Unknown means outside your domain allowlist. Hidden embeds are not shown, but Discord may already have fetched their metadata on its servers.",
        keys: ["warnSuspiciousAttachments", "blockUnknownEmbeds", "allowedEmbedDomains"],
    },
    {
        title: "Network protection",
        description: "Controls Discord telemetry, tracking endpoints, typing requests, and the additional GoofCord firewall.",
        keys: [
            "blockTelemetry",
            "blockSentry",
            "blockTracing",
            "blockTypingIndicator",
            "blockFingerprinting",
            "goofCordFirewall",
            "blockedRequestUrls",
            "allowedRequestUrls",
            "customFirewallRules",
            "firewallBlocklist",
            "firewallBlockedPatterns",
            "firewallAllowedPatterns",
            "logBlockedRequests",
            "recordBlockedEvents",
        ],
    },
    {
        title: "Request logging",
        description: "Choose whether to record new requests and how long to keep existing entries.",
        keys: ["recordNetworkRequests", "requestLogRetention"],
    },
] satisfies readonly SettingsGroup[];

interface SettingRowProps {
    settingKey: SettingKey;
    pluginSettings: ReturnType<typeof useSettings>["plugins"][string];
}

function SettingRow({ settingKey, pluginSettings }: SettingRowProps) {
    const setting = settings.def[settingKey];
    if (isSettingHidden(settings, setting)) return null;

    const Component = OptionComponentMap[setting.type];

    return (
        <ErrorBoundary noop>
            <Component
                id={settingKey}
                setting={setting}
                onChange={(value: unknown) => pluginSettings[settingKey] = value}
                pluginSettings={pluginSettings}
                definedSettings={settings}
                closePluginSettings={() => undefined}
            />
        </ErrorBoundary>
    );
}

function DiscordHardenedSettings() {
    const pluginSettings = useSettings(PLUGIN_SETTINGS_PATHS).plugins.DiscordHardened;
    const [tab, setTab] = useState<"settings" | "security" | "requests">("settings");

    return (
        <SettingsTab>
            <Heading tag="h2">DiscordHardened</Heading>
            <Paragraph className={Margins.bottom20}>
                Reduces tracking with a request firewall, warns about suspicious attachments and hides embeds from unknown domains.
            </Paragraph>

            <TabBar type="top" look="brand" selectedItem={tab} onItemSelect={setTab} className={Margins.bottom20}>
                <TabBar.Item id="settings">Settings</TabBar.Item>
                <TabBar.Item id="security">Security and logs</TabBar.Item>
                <TabBar.Item id="requests">Request logs</TabBar.Item>
            </TabBar>

            {tab === "security" ? <ErrorBoundary noop>
                <SecurityPanel />
            </ErrorBoundary> : tab === "requests" ? <ErrorBoundary noop>
                <RequestPanel controls={REQUEST_SETTINGS.map(settingKey => <SettingRow key={settingKey} settingKey={settingKey} pluginSettings={pluginSettings} />)} />
            </ErrorBoundary> : SETTINGS_GROUPS.map(group => (
                <section key={group.title} className={Margins.bottom20}>
                    <Heading tag="h3">{group.title}</Heading>
                    <Paragraph className={Margins.bottom8}>{group.description}</Paragraph>
                    <div className="vc-plugins-settings">
                        {group.keys.map(settingKey => (
                            <SettingRow key={settingKey} settingKey={settingKey} pluginSettings={pluginSettings} />
                        ))}
                    </div>
                </section>
            ))}
        </SettingsTab>
    );
}

export default wrapTab(DiscordHardenedSettings, "DiscordHardened");
