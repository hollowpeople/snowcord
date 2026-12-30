/*
 * Vencord, a modification for Discord's desktop app
 * Copyright (c) 2022 Vendicated and contributors
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

import { definePluginSettings } from "@api/Settings";
import { Devs } from "@utils/constants";
import { Logger } from "@utils/Logger";
import definePlugin, { OptionType } from "@utils/types";
import presetQuotesText from "file://quotes.txt";

const presetQuotes = presetQuotesText.split("\n").map(quote => /^\s*[^#\s]/.test(quote) && quote.trim()).filter(Boolean) as string[];
const noQuotesQuote = "Did you really disable all loading quotes? What a buffoon you are...";

const settings = definePluginSettings({
    enablePluginPresetQuotes: {
        description: "Enable the quotes preset by this plugin",
        type: OptionType.BOOLEAN,
        default: true,
        onChange: showQuotes
    },
    additionalQuotes: {
        description: "Additional custom quotes to possibly appear, separated by the below delimiter",
        type: OptionType.STRING,
        default: "",
        multiline: true,
        onChange: showQuotes
    },
    additionalQuotesDelimiter: {
        description: "Delimiter for additional quotes",
        type: OptionType.STRING,
        default: "|",
        onChange: showQuotes
    },
});

export default definePlugin({
    name: "LoadingQuotes",
    description: "Replace Discords loading quotes",
    tags: ["Appearance", "Fun", "Customisation"],
    authors: [Devs.Ven, Devs.KraXen72, Devs.UlyssesZhan],

    isVencord: true,
    settings,

    // Phoenix picks a line itself, so it gets all of them.
    start: showQuotes,
    stop() { equicord.native.setLoadingQuotes?.([]); }
});

function showQuotes() {
    const quotes: string[] = [];
    try {
        const { additionalQuotes, additionalQuotesDelimiter, enablePluginPresetQuotes } = settings.store;

        if (enablePluginPresetQuotes)
            quotes.push(...presetQuotes);

        quotes.push(...additionalQuotes.split(additionalQuotesDelimiter).filter(Boolean));

        if (!quotes.length)
            quotes.push(noQuotesQuote);
    } catch (e) {
        new Logger("LoadingQuotes").error("Failed to mutate quotes", e);
    }
    equicord.native.setLoadingQuotes?.(quotes);
}
