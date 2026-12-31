import { MessageStore } from "@api/Stores";
import { getUserSettingLazy } from "@api/UserSettings";
import { Devs } from "@utils/constants";
import definePlugin from "@utils/types";

function localDate(timestamp: unknown) {
    if (typeof timestamp !== "string") return;
    const date = new Date(timestamp);
    if (Number.isFinite(date.getTime())) return date;
}

const hourCycle = getUserSettingLazy<number>("appearance", "timestampHourCycle");
const DAY = 86400000;

const format = (date: Date, options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat("en-US", options).format(date);

/** Discord's own wording: the time, "Yesterday at" a time, or a short date with the time. */
function calendar(date: Date, sameDay: boolean) {
    const time = format(date, { hour: "numeric", minute: "2-digit", hour12: hourCycle.getSetting() !== 2 });
    if (sameDay) return time;
    const now = new Date();
    if (date.toDateString() === now.toDateString()) return "Today at " + time;
    if (date.toDateString() === new Date(now.getTime() - DAY).toDateString()) return "Yesterday at " + time;
    return format(date, { month: "numeric", day: "numeric", year: "2-digit" }) + ", " + time;
}

definePlugin({
    name: "ReplyTimestamp",
    description: "Shows a timestamp on replied-message previews",
    tags: ["Chat", "Appearance"],
    authors: [Devs.Kyuuhachi],
    isVencord: true,

    renderMessageDecoration({ message }) {
        const ref = message.message_reference;
        if (message.referenced_message === null || ref?.type === 1) return null;
        const channel = ref?.channel_id ?? message.channel_id;
        const original = message.referenced_message ?? (ref?.message_id && channel
            ? MessageStore.getMessage(channel, ref.message_id) : undefined);
        if (!original || original.deleted) return null;
        const target = localDate(original.timestamp);
        if (!target) return null;
        const base = localDate(message.timestamp);
        const sameDay = base?.toDateString() === target.toDateString();
        const tooltip = format(target, { weekday: "long", month: "long", day: "numeric", year: "numeric" })
            + " at " + calendar(target, true);
        return { type: "text", text: "[" + calendar(target, sameDay) + "]", color: "muted", tooltip, size: 12 };
    },
});
