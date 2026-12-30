/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { showNotification } from "@api/Notifications";
import { isPluginEnabled } from "@api/PluginManager";
import { definePluginSettings, migratePluginSetting, migratePluginSettings, PlainSettings, SettingsStore } from "@api/Settings";
import { ShieldIcon } from "@components/Icons";
import SettingsPlugin from "@plugins/_core/settings";
import { EquicordDevs } from "@utils/constants";
import { LazyComponent } from "@utils/lazyReact";
import { Logger } from "@utils/Logger";
import { removeFromArray } from "@utils/misc";
import definePlugin, { OptionType } from "@utils/types";
import { SettingsRouter } from "@webpack/common";

import { refreshAttachmentWarnings, startAttachmentWarnings, stopAttachmentWarnings } from "./AttachmentWarnings";
import { DEFAULT_ALLOWED_PATTERNS, DEFAULT_BLOCKED_PATTERNS, DEFAULT_FIREWALL_URLS, getBlockedRequestKind, validateRequestRuleList } from "./network";
import { DEFAULT_EMBED_DOMAINS, isAllowedEmbed, parseDomainList, validateDomainList } from "./policy";
import { browserRequestLog, refreshRequestLogging, startRequestLogging, stopRequestLogging } from "./requestCapture";
import { recordBlock, setBlockRecording } from "./session";

const logger = new Logger("DiscordHardened");
const SETTINGS_ENTRY_KEY = "illegalcord_discord_hardened";
const DiscordHardenedSettings = LazyComponent(() => require("./SettingsPage").default);

function validateRegexList(value: string): true | string {
    try {
        for (const pattern of value.split("\n").map(item => item.trim()).filter(Boolean)) new RegExp(pattern, "i");
        return true;
    } catch {
        return "Every firewall pattern must be a valid regular expression.";
    }
}

migratePluginSettings("DiscordHardened", "WebCordHardened");
migratePluginSetting("DiscordHardened", "questifyCompatibility", "questCompatibility");

const currentSettings = PlainSettings.plugins.DiscordHardened as Record<string, unknown> | undefined;
if (currentSettings && !currentSettings.migrationVersion) {
    currentSettings.hideElectronUserAgent = false;
    currentSettings.spoofChrome = false;

    if (typeof currentSettings.firewallBlocklist === "string") {
        currentSettings.firewallBlocklist = currentSettings.firewallBlocklist
            .split("\n")
            .filter(rule => rule.trim() !== "https://cdn.discordapp.com/bad-domains/*")
            .join("\n");
    }

    currentSettings.migrationVersion = 1;
    SettingsStore.markAsChanged();
}

if (currentSettings && currentSettings.migrationVersion !== 2) {
    currentSettings.blockUnknownEmbeds = false;
    currentSettings.migrationVersion = 2;
    SettingsStore.markAsChanged();
}

export const settings = definePluginSettings({
    warnSuspiciousAttachments: {
        type: OptionType.BOOLEAN,
        description: "Warn about executable attachments, deceptive double extensions and invisible filename characters. Checks names only and does not scan file contents.",
        default: true,
        onChange: refreshAttachmentWarnings,
    },
    blockUnknownEmbeds: {
        type: OptionType.BOOLEAN,
        description: "Hide embeds from domains outside your allowlist.",
        default: false,
    },
    allowedEmbedDomains: {
        type: OptionType.STRING,
        description: "Trusted embed domains, one per line. Each entry also allows its subdomains.",
        default: DEFAULT_EMBED_DOMAINS,
        multiline: true,
        isValid: validateDomainList,
    },
    migrationVersion: {
        type: OptionType.NUMBER,
        description: "The current settings migration version.",
        default: 2,
        hidden: true,
    },
    blockTelemetry: {
        type: OptionType.BOOLEAN,
        description: "Provide request-level telemetry blocking when NoTrack is unavailable.",
        default: true,
        hidden: () => isPluginEnabled("NoTrack"),
    },
    blockSentry: {
        type: OptionType.BOOLEAN,
        description: "Provide request-level Sentry blocking when NoTrack is unavailable.",
        default: true,
        hidden: () => isPluginEnabled("NoTrack"),
    },
    blockTracing: {
        type: OptionType.BOOLEAN,
        description: "Block Discord tracing requests not owned by NoTrack.",
        default: true,
    },
    blockTypingIndicator: {
        type: OptionType.BOOLEAN,
        description: "Block only your outgoing typing requests. Incoming TypingIndicator displays continue to work.",
        default: false,
    },
    blockFingerprinting: {
        type: OptionType.BOOLEAN,
        description: "Block the fingerprinting endpoints used by WebCord's privacy filter.",
        default: true,
    },
    questCompatibility: {
        type: OptionType.BOOLEAN,
        description: "Use Discord's original desktop request identity for Quest requests and allow hCaptcha frames and scripts.",
        default: true,
    },
    goofCordFirewall: {
        type: OptionType.BOOLEAN,
        description: "Enable GoofCord's additional tracker and telemetry firewall rules.",
        default: true,
    },
    customFirewallRules: {
        type: OptionType.BOOLEAN,
        description: "Show and customize the GoofCord firewall rule lists.",
        default: false,
    },
    blockedRequestUrls: {
        type: OptionType.STRING,
        description: "Exact URLs to block for every request method, one per line. Query strings are ignored. Rules stay active while request logging is paused.",
        default: "",
        multiline: true,
        isValid: validateRequestRuleList,
    },
    allowedRequestUrls: {
        type: OptionType.STRING,
        description: "Exact URL exceptions for this plugin's request filters, one per line. Query strings are ignored. Other plugins and browser policies can still block these requests.",
        default: "",
        multiline: true,
        isValid: validateRequestRuleList,
    },
    firewallBlocklist: {
        type: OptionType.STRING,
        description: "URL wildcard patterns blocked by the GoofCord firewall, one per line.",
        default: DEFAULT_FIREWALL_URLS,
        multiline: true,
        hidden() { return !this.store.customFirewallRules; },
    },
    firewallBlockedPatterns: {
        type: OptionType.STRING,
        description: "Regular expressions blocked by the GoofCord firewall, one per line.",
        default: DEFAULT_BLOCKED_PATTERNS,
        multiline: true,
        isValid: validateRegexList,
        hidden() { return !this.store.customFirewallRules; },
    },
    firewallAllowedPatterns: {
        type: OptionType.STRING,
        description: "Regular expressions allowed through the GoofCord firewall, one per line.",
        default: DEFAULT_ALLOWED_PATTERNS,
        multiline: true,
        isValid: validateRegexList,
        hidden() { return !this.store.customFirewallRules; },
    },
    logBlockedRequests: {
        type: OptionType.BOOLEAN,
        description: "Log requests blocked by this plugin without logging message or account data.",
        default: false,
    },
    recordBlockedEvents: {
        type: OptionType.BOOLEAN,
        description: "Keep a bounded block log in memory with categories, times and counts only. Disabling recording clears the log.",
        default: true,
        onChange: setBlockRecording,
    },
    recordNetworkRequests: {
        type: OptionType.BOOLEAN,
        displayName: "Record network requests",
        description: "Record network request metadata in memory. Request bodies, headers, URL queries and credentials are excluded. May increase CPU and memory usage and cause lag.",
        default: false,
        onChange: refreshRequestLogging,
    },
    requestLogLimit: {
        type: OptionType.NUMBER,
        description: "Maximum retained requests per log source. Older entries are removed automatically.",
        default: 2000,
        isValid: (value: number) => Number.isInteger(value) && value >= 100 && value <= 10_000 || "Enter a whole number between 100 and 10000.",
    },
    requestLogRetention: {
        type: OptionType.SELECT,
        displayName: "Request log retention",
        description: "Automatically remove requests older than this duration. The entry limit always applies.",
        options: [
            { label: "5 minutes", value: 5 },
            { label: "15 minutes", value: 15, default: true },
            { label: "1 hour", value: 60 },
            { label: "6 hours", value: 360 },
            { label: "24 hours", value: 1440 },
            { label: "Until cleared or the entry limit is reached", value: 0 },
        ],
    },
});

/** Takes embeds from other domains out of a message before Phoenix reads it. */
function hideEmbeds(message: { embeds?: any[]; }) {
    const { blockUnknownEmbeds, allowedEmbedDomains } = settings.store;
    if (!blockUnknownEmbeds || !message?.embeds?.length) return;
    const domains = parseDomainList(allowedEmbedDomains);
    const embeds = message.embeds.filter(embed => isAllowedEmbed({ ...embed, author: { ...embed.author, iconURL: embed.author?.icon_url }, footer: { ...embed.footer, iconURL: embed.footer?.icon_url } }, domains));
    if (embeds.length === message.embeds.length) return;
    return { ...message, embeds };
}

export default definePlugin({
    name: "DiscordHardened",
    description: "Reduces tracking with a request firewall, warns about suspicious attachments and hides embeds from unknown domains.",
    tags: ["Privacy", "Utility", "Voice"],
    authors: [EquicordDevs.irritably],
    settings,
    phoenix: {
        // Every request Phoenix itself makes to Discord's API.
        onBeforeRestRequest(request: { method: string; url: string; }) {
            const target = new URL(request.url, "https://discord.com");
            const kind = getBlockedRequestKind(target, settings.store, isPluginEnabled("NoTrack"));
            if (settings.store.recordNetworkRequests) browserRequestLog.record({ url: target.href, method: request.method, resourceType: "fetch", source: kind ? "Firewall" : "Browser", state: kind ? "Blocked" : "Completed", ...kind ? { detail: kind } : {} });
            if (!kind) return;
            recordBlock(kind);
            if (settings.store.logBlockedRequests) logger.info(`Blocked ${kind} request.`);
            return { cancel: true };
        },
        gatewayBefore: {
            MESSAGE_CREATE: hideEmbeds,
            MESSAGE_UPDATE: hideEmbeds,
        },
    },
    toolboxActions: {
        "Open DiscordHardened": () => SettingsRouter.openUserSettings(`${SETTINGS_ENTRY_KEY}_panel`),
    },

    start() {
        if (!SettingsPlugin.customEntries.some(entry => entry.key === SETTINGS_ENTRY_KEY)) {
            SettingsPlugin.customEntries.push({
                key: SETTINGS_ENTRY_KEY,
                title: "DiscordHardened",
                Component: DiscordHardenedSettings,
                Icon: ShieldIcon,
            });
        }

        setBlockRecording(settings.store.recordBlockedEvents);
        startAttachmentWarnings();
        startRequestLogging(settings.store, true);
    },

    async stop() {
        removeFromArray(SettingsPlugin.customEntries, entry => entry.key === SETTINGS_ENTRY_KEY);
        stopAttachmentWarnings();
        await stopRequestLogging();
    },
});
