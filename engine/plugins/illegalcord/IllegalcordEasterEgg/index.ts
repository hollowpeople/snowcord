/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { definePluginSettings } from "@api/Settings";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { OptionType } from "@utils/types";

const presetQuotes = [
    "Discord is spying on us",
    "Telegram is fedded",
    "The user of this client has been reported to the nearest law enforcement authorities for participating in violent or illegal activities.",
    "Oneplus, Vivo & IQOO Phones are better than Iphone & Samsung.",
    "Behave yourself Jesus is watching you.",
    "that you can share your screen at rates above 60 Hz with Betterscreenshare?",
    "Piracy is fundamentally a service problem, not a pricing problem",
    "We are Voices38",
    "stock Windows sucks get ReviOS from revi.cc",
    "Brave sucks when it comes to privacy get Waterfox / Librewolf browser"
];

const settings = definePluginSettings({
    additionalQuotes: {
        type: OptionType.STRING,
        description: "Add more random quotes, one per line.",
        default: "",
        multiline: true,
        onChange: showQuotes
    }
});

// Phoenix picks a line itself, so it gets all of them.
function showQuotes() {
    const additionalQuotes = settings.store.additionalQuotes.split("\n").map((quote: string) => quote.trim()).filter(Boolean);
    equicord.native.setLoadingQuotes?.([...presetQuotes, ...additionalQuotes]);
}

export default definePlugin({
    name: "IllegalcordEasterEgg",
    description: "Shows random Illegalcord loading jokes.",
    authors: [EquicordDevs.irritably],
    tags: ["Fun"],
    settings,
    start: showQuotes,
    stop() {
        equicord.native.setLoadingQuotes?.([]);
    }
});
