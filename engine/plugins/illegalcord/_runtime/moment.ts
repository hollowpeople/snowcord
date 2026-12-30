// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// The few moment calls plugins make.
const two = n => String(n).padStart(2, "0");
const MONTHS = "January February March April May June July August September October November December".split(" ");
const DAYS = "Sunday Monday Tuesday Wednesday Thursday Friday Saturday".split(" ");
const LOCAL = { LTS: "h:mm:ss A", LT: "h:mm A", LLLL: "dddd, MMMM D, YYYY h:mm A", LLL: "MMMM D, YYYY h:mm A", LL: "MMMM D, YYYY", L: "MM/DD/YYYY", lll: "MMM D, YYYY h:mm A", ll: "MMM D, YYYY" };
export default function moment(input) {
    const date = input?.toDate?.() ?? new Date(input ?? Date.now());
    const api = {
        toDate: () => date, valueOf: () => date.getTime(), unix: () => Math.floor(date.getTime() / 1000), isValid: () => !Number.isNaN(date.getTime()), toISOString: () => date.toISOString(),
        format(text = "YYYY-MM-DDTHH:mm:ssZ") {
            const h = date.getHours();
            return text.replace(/LTS|LT|LLLL|LLL|LL|L|lll|ll/g, key => LOCAL[key]).replace(/\[([^\]]*)\]|YYYY|YY|MMMM|MMM|MM|M|DD|D|dddd|ddd|HH|H|hh|h|mm|m|ss|s|SSS|A|a/g, (key, raw) => raw ?? ({
                YYYY: date.getFullYear(), YY: two(date.getFullYear() % 100), MMMM: MONTHS[date.getMonth()], MMM: MONTHS[date.getMonth()].slice(0, 3), MM: two(date.getMonth() + 1), M: date.getMonth() + 1, DD: two(date.getDate()), D: date.getDate(),
                dddd: DAYS[date.getDay()], ddd: DAYS[date.getDay()].slice(0, 3), HH: two(h), H: h, hh: two(h % 12 || 12), h: h % 12 || 12, mm: two(date.getMinutes()), m: date.getMinutes(), ss: two(date.getSeconds()), s: date.getSeconds(), SSS: String(date.getMilliseconds()).padStart(3, "0"), A: h < 12 ? "AM" : "PM", a: h < 12 ? "am" : "pm",
            })[key]);
        },
        fromNow(bare) {
            const gap = Date.now() - date.getTime(), s = Math.abs(gap) / 1000;
            const [n, unit] = s < 45 ? [0, "a few seconds"] : s < 2700 ? [Math.round(s / 60), "minute"] : s < 79200 ? [Math.round(s / 3600), "hour"] : s < 2246400 ? [Math.round(s / 86400), "day"] : s < 27648000 ? [Math.round(s / 2629800), "month"] : [Math.round(s / 31557600), "year"];
            const text = !n ? unit : n === 1 ? `${unit === "hour" ? "an" : "a"} ${unit}` : `${n} ${unit}s`;
            return bare ? text : gap >= 0 ? `${text} ago` : `in ${text}`;
        },
        calendar: () => api.format("LLL"), diff: other => date.getTime() - moment(other).valueOf(), isSame: other => date.toDateString() === moment(other).toDate().toDateString(),
        add: (n, unit) => moment(date.getTime() + n * UNITS[unit]), subtract: (n, unit) => moment(date.getTime() - n * UNITS[unit]), isAfter: other => api.diff(other) > 0, isBefore: other => api.diff(other) < 0, locale: () => api,
    };
    return api;
}
const UNITS = { ms: 1, seconds: 1000, second: 1000, s: 1000, minutes: 6e4, minute: 6e4, m: 6e4, hours: 36e5, hour: 36e5, h: 36e5, days: 864e5, day: 864e5, d: 864e5, weeks: 6048e5, months: 26298e5, years: 315576e5 };
moment.duration = (n, unit = "ms") => { const ms = n * UNITS[unit]; return { asMilliseconds: () => ms, asSeconds: () => ms / 1000, asMinutes: () => ms / 6e4, asHours: () => ms / 36e5, asDays: () => ms / 864e5, humanize: () => moment(Date.now() - ms).fromNow(true), hours: () => Math.floor(ms / 36e5) % 24, minutes: () => Math.floor(ms / 6e4) % 60, seconds: () => Math.floor(ms / 1000) % 60 }; };
moment.utc = moment;
moment.unix = n => moment(n * 1000);
