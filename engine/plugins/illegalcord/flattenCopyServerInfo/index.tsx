/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { NavContextMenuPatchCallback } from "@api/ContextMenu";
import { copyWithToast } from "@utils/discord";
import { Devs } from "@utils/constants";
import definePlugin from "@utils/types";
import { GuildMemberCountStore, GuildStore, IconUtils, Menu } from "@webpack/common";

// Phoenix has no Copy Server Info submenu to move out of the way, so its items are added directly.
const patchServerMenu: NavContextMenuPatchCallback = (children, { guild }) => {
    const current = guild && (GuildStore.getGuild(guild.id) ?? guild);
    if (!current) return;
    const items = [
        ["name", "Copy Server Name", current.name],
        ["icon", "Copy Server Icon URL", current.icon && IconUtils.getGuildIconURL({ id: current.id, icon: current.icon, size: 1024, canAnimate: true })],
        ["banner", "Copy Server Banner URL", current.banner && `https://cdn.discordapp.com/banners/${current.id}/${current.banner}.${current.banner.startsWith("a_") ? "gif" : "png"}?size=1024`],
        ["owner", "Copy Owner ID", current.ownerId],
        ["members", "Copy Member Count", GuildMemberCountStore.getMemberCount(current.id)],
    ].filter(([, , value]) => value);
    children.push(<Menu.MenuGroup>
        {items.map(([id, label, value]) => <Menu.MenuItem key={id} id={`copy-server-${id}`} label={label} action={() => copyWithToast(String(value))} />)}
    </Menu.MenuGroup>);
};

export default definePlugin({
    name: "FlattenCopyServerInfo",
    description: "Puts the Copy Server Info items straight into the server context menu.",
    tags: ["Utility"],
    authors: [Devs.thororen],
    contextMenus: { "guild-context": patchServerMenu },
});
