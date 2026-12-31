import { MessageStore } from "@api/Stores";
import { Devs } from "@utils/constants";
import { createMessageDisplay } from "@utils/messageDisplay";
import { getDebugInfo } from "@utils/native";
import definePlugin from "@utils/types";

const mac = getDebugInfo?.()?.os === "macos";
const display = createMessageDisplay(100);

// The text without the bars that cover it. Code and escaped bars stay as they are.
function uncovered(content: unknown): string | undefined {
    if (typeof content !== "string" || !content.includes("||")) return;
    const text = content.replace(/\\[\s\S]|`{3}[\s\S]*?(?:`{3}|$)|`[^`\n]*`|\|\|((?:\\[\s\S]|[^\\|]|\|(?!\|))+?)\|\|/g,
        (match, inner) => inner ?? match);
    if (text !== content) return text;
}

function reveal(channelId: string, message: Record<string, any>) {
    const text = uncovered(message.content);
    if (text) display.set(channelId, message.id, message.content, text);
}

definePlugin({
    name: "RevealAllSpoilers",
    description: "Reveal all spoilers in a message by Ctrl-clicking it, or in the chat with Ctrl+Shift-click. Text only: covered pictures stay covered. Another Ctrl-click covers them again.",
    tags: ["Accessibility", "Chat", "Shortcuts", "Utility"],
    authors: [Devs.whqwert],
    isVencord: true,

    onMessageClick(message, channel, event) {
        if (!(mac ? event.metaKey : event.ctrlKey) || event.button !== 0 || event.altKey || event.defaultPrevented) return;
        if (!uncovered(message.content)) return;
        if (event.shiftKey) {
            for (const row of MessageStore.getMessages(channel.id, 100)) {
                if (!row.deleted) reveal(channel.id, row);
            }
            reveal(channel.id, message);
        } else if (display.has(message.id, message.content)) display.restore(message.id);
        else reveal(channel.id, message);
        event.preventDefault();
        event.stopPropagation();
    },

    gateway: {
        ...display.gateway,
        "equicord:channel-select": display.restoreAll,
    },

    stop: display.restoreAll,
});
