/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import "./style.css";

import { Button } from "@components/Button";
import { Heading } from "@components/Heading";
import { Notice } from "@components/Notice";
import { Paragraph } from "@components/Paragraph";
import { classNameFactory } from "@utils/css";
import { useFixedTimer, useForceUpdater } from "@utils/react";
import { formatDuration } from "@utils/text";
import type { PluginNative } from "@utils/types";
import { moment, React, ScrollerThin, Select, TextInput, useEffect, useState } from "@webpack/common";

import { settings } from "./index";
import { clearBlockLog, getBlockLog } from "./session";

const PANEL_KEYS: Array<"recordBlockedEvents"> = ["recordBlockedEvents"];
const cl = classNameFactory("vc-discord-hardened-");

export function SecurityPanel() {
    const options = settings.use(PANEL_KEYS);
    const [search, setSearch] = useState("");
    const forceUpdate = useForceUpdater();
    useFixedTimer({ initialTime: 0 });

    const events = getBlockLog().toReversed();
    const query = search.trim().toLowerCase();
    const filteredEvents = events.filter(event => event.category.toLowerCase().includes(query));

    return <section className={cl("panel")}>
        <div className={cl("overview")}>
            <div className={cl("metric")}>
                <span>Recorded blocks</span>
                <strong>{events.reduce((total, event) => total + event.count, 0)}</strong>
                <span>Across {events.length} retained entries</span>
            </div>
        </div>

        <section className={cl("card")} aria-labelledby="vc-discord-hardened-log">
            <div className={cl("toolbar")}>
                <div>
                    <Heading tag="h3" id="vc-discord-hardened-log">Log console</Heading>
                    <Paragraph>{events.length}/100 entries · Newest first · Stored in memory</Paragraph>
                </div>
                <span className={cl("status")} data-status={options.recordBlockedEvents ? "Active" : "Disabled"}>{options.recordBlockedEvents ? "Recording enabled" : "Recording disabled"}</span>
            </div>
            <div className={cl("toolbar")}>
                <div className={cl("search")}>
                    <TextInput value={search} onChange={setSearch} placeholder="Filter by category..." aria-label="Filter log by category" />
                </div>
                <Button size="small" variant="secondary" onClick={() => { clearBlockLog(); forceUpdate(); }} disabled={!events.length}>Clear log</Button>
            </div>
            {query ? <Paragraph role="status">{filteredEvents.length} of {events.length} entries match.</Paragraph> : null}
            <ScrollerThin className={cl("console")}>
                <div tabIndex={0} role="region" aria-label="DiscordHardened log console">
                    {!options.recordBlockedEvents ? <div className={cl("empty")}>Recording is disabled. Enable it under Network protection in the Settings tab.</div> : !events.length ? <div className={cl("empty")}>No blocks recorded in this session.</div> : !filteredEvents.length ? <div className={cl("empty")}>No matching categories. Try another filter.</div> : null}
                    {filteredEvents.map(event => <div className={cl("console-entry")} key={event.id}>
                        <time className={cl("console-time")} dateTime={new Date(event.time).toISOString()} title={moment(event.time).format("LLL")}>{moment(event.time).format("HH:mm:ss")}</time>
                        <span className={cl("console-label")}>Blocked</span>
                        <span className={cl("console-category")}>{event.category}</span>
                        <span className={cl("console-count")}>{event.count} {event.count === 1 ? "block" : "blocks"}</span>
                    </div>)}
                </div>
            </ScrollerThin>
            <details className={cl("details")}>
                <summary>What gets recorded</summary>
                <Paragraph>Only categories, times and counts are recorded. No domains, URLs, filenames, message text or account data. Consecutive blocks of the same category within ten seconds are grouped. Up to 100 recent entries are retained for this session.</Paragraph>
            </details>
        </section>
    </section>;
}
