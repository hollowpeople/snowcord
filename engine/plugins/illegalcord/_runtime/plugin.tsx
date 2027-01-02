// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Vencord's definePlugin for Illegalcord's sources: hands the parts Phoenix has to equicord.definePlugin, rendering their
// components to nodes and their JSX menu rows to Phoenix's rows.

import { findOption } from "./api/Commands";
import { addedPage } from "./coreSettings";
import { toggleCss } from "./css";
import { isPluginEnabled, plugins } from "./api/PluginManager";
import { iconPath } from "./icons";
import { Surface } from "./nodes";
import React, { isValidElement, Root } from "./react";
import { listenForJobs } from "./node";
import { FluxDispatcher, GuildStore, listenForStores, patchedProfile, toChannel, toGuild, toMessage, toUser, UserProfileStore } from "./stores";

const live = new Set();
const surface = (make, changed) => {
    const made = new Surface(make, changed);
    live.add(made);
    return made;
};

/** A component drawn in the settings: one surface for as long as the plugin runs. */
export function settingsSurface(make) {
    let made;
    const get = () => {
        if (made && live.has(made)) return made;
        made = surface(make(), () => equicord.refreshSettingsTab());
        made.page = true;
        return made;
    };
    return { render: () => get().render(), onAction: (action, value) => get().action(action, value), };
}

// ---- Menus

const labelOf = node => node == null || typeof node === "boolean" ? "" : Array.isArray(node) ? node.map(labelOf).join("") : typeof node === "object" ? labelOf(node.props?.children) : String(node);

function rows(host) {
    const out = [];
    for (const child of host.children) {
        if (typeof child === "string") continue;
        const { tag, props } = child;
        if (tag === "menu-group") {
            if (out.length && !out.at(-1).separator) out.push({ separator: true });
            out.push(...rows(child), { separator: true });
        } else if (tag === "menu-separator") {
            if (out.length && !out.at(-1).separator) out.push({ separator: true });
        } else if (/^menu-(item|checkbox|radio)$/.test(tag)) {
            const inner = rows(child);
            const run = props.action ?? props.onClick;
            out.push({
                id: `${equicord.name}-${props.id ?? labelOf(props.label)}`, label: labelOf(typeof props.label === "function" ? props.label({}) : props.label) || " ",
                ...props.color === "danger" || props.color === "red" ? { danger: true } : {}, ...props.disabled ? { disabled: true } : {},
                ...tag !== "menu-item" ? { checked: !!props.checked } : {}, ...tag === "menu-radio" ? { radio: true } : {},
                ...props.icon ? { icon: iconPath(props.icon) } : {}, ...inner.length ? { children: inner } : {}, ...run ? { onClick: event => run(event) } : {},
            });
        } else out.push(...rows(child));
    }
    while (out.at(-1)?.separator) out.pop();
    return out;
}
export function menuRows(element) {
    const root = new Root(element, () => { });
    try { return rows(root.render()); } finally { root.close(); }
}

/** The toolbox entries as names with what they do, which is how Phoenix takes them. A submenu gives its own entries. */
function toolbox(plugin) {
    const source = plugin.toolboxActions;
    if (typeof source !== "function") return source;
    let named;
    const Entries = () => {
        const made = source.call(plugin);
        if (!made || isValidElement(made) || Array.isArray(made)) return made ?? null;
        named = made;
        return null;
    };
    const flat = list => list.flatMap(row => row.separator ? [] : row.children ? flat(row.children) : [[row.checked ? `${row.label} \u2713` : row.label, () => row.onClick?.({})]]);
    const found = flat(menuRows(<Entries />));
    return named ?? Object.fromEntries(found);
}

/** Replaces the JSX a patch added with rows, in the group it was put in. */
function convert(children) {
    for (let i = 0; i < children.length; i++) {
        const entry = children[i];
        if (Array.isArray(entry)) convert(entry);
        else if (isValidElement(entry)) {
            const made = menuRows(entry);
            const grouped = made.some(row => row.separator);
            children.splice(i, 1, ...grouped ? [made] : made);
            i += grouped ? 0 : made.length - 1;
        }
    }
}

function menuProps(context) {
    const { stores } = equicord;
    const channel = context.channelId ? stores.channel(context.channelId) : undefined;
    const guildId = context.guildId ?? channel?.guild_id;
    const message = context.messageId && context.channelId ? stores.message(context.channelId, context.messageId) : undefined;
    const userId = context.userId ?? message?.author?.id;
    return { ...context, guildId, channel: toChannel(channel), guild: toGuild(guildId ? stores.guild(guildId) : undefined), message: toMessage(message), user: userId ? toUser(stores.user(userId) ?? message?.author ?? { id: userId, username: userId }) : undefined, target: undefined };
}
export const wrapMenuPatch = patch => (children, context) => {
    patch(children, menuProps(context));
    convert(children);
};

// ---- Buttons

/** Renders a component that shows one of Vencord's buttons and reads the button from it. */
export function buttonFactory(component, props, tag, changed) {
    let made;
    return () => {
        made ??= (() => {
            const root = new Root(React.createElement(component, props), changed ?? (() => { }));
            live.add(root);
            return root;
        })();
        const find = host => { for (const child of host.children) if (typeof child === "object") { if (child.tag === tag) return child; const inner = find(child); if (inner) return inner; } };
        const host = find(made.render());
        if (!host) return null;
        const { props: button } = host;
        const click = button.onClick;
        const context = button.onContextMenu;
        const event = data => ({ ...data, preventDefault() { }, stopPropagation() { }, currentTarget: {}, target: {}, button: 0 });
        return {
            icon: iconPath(button.icon ?? button.children) ?? "icons/CircleInformation.svg", tooltip: labelOf(button.tooltip ?? button.label ?? button["aria-label"]) || labelOf(component.displayName) || equicord.name,
            active: !!(button.selected || button.active || button.plated && button.selected), ...button.disabled ? { disabled: true } : {}, ...button.redGlow ? { redGlow: true } : {}, ...button.orangeGlow ? { orangeGlow: true } : {},
            ...button.className?.includes?.("danger") ? { color: "danger" } : {}, ...click ? { onClick: data => click(event(data)) } : {}, ...context ? { contextMenu: true, onContextMenu: data => context(event(data)) } : {},
        };
    };
}

/** Draws a component above the account bar, where a patch of the web page would have put it. */
function accountPanel(id, component) {
    const slot = equicord.ui.userPanel;
    let queued, shown = "", open = true;
    const later = () => queued ??= setTimeout(draw, 16);
    const made = surface(React.createElement(component, {}), later);
    const hide = () => { if (shown) slot.remove(id); shown = ""; };
    function draw() {
        queued = undefined;
        if (!open) return;
        const node = made.render();
        if (!node.children?.length && node.type === "box") return hide();
        const now = JSON.stringify(node);
        if (now === shown) return;
        if (shown) slot.update(id, { node });
        else slot.add(id, { node, onClick: ({ action, value }) => made.action(action, value) });
        shown = now;
    }
    draw();
    return () => { open = false; clearTimeout(queued); hide(); };
}

function slotButton(registry, id, component, props, tag) {
    let factory;
    const draw = () => {
        const meta = factory();
        if (meta) registry.add(id, meta);
        else registry.remove(id);
    };
    return {
        start() {
            factory = buttonFactory(component, props, tag, draw);
            draw();
        },
        stop() { registry.remove(id); },
    };
}

/** Phoenix stores plugins by a plain name. */
export const plainName = name => name.replace(/[^A-Za-z0-9]/g, "");
const author = ({ name, id }) => ({ name, ...id && String(id) !== "0" ? { id: String(id) } : {} });

const translateCommand = command => ({
    ...command,
    options: command.options?.map(option => ({ ...option, options: option.options })),
    execute: async (args, ctx) => {
        const result = await command.execute(args, { ...ctx, channel: toChannel(ctx.channel), guild: toGuild(ctx.guild) });
        return result?.content != null ? result : undefined;
    },
});

const nodes = result => result == null || result === false ? null : isValidElement(result) || Array.isArray(result) ? result : String(result);

/** Draws a component under or beside a message, one surface per message. `refresh` is for when it looks different. */
function accessory(render, refresh) {
    const drawn = new Map();
    const look = row => {
        const node = row.made.render();
        // An empty box still takes a line of its own under the message.
        const shown = node.type === "box" && !node.children.length ? null : node;
        row.shown = JSON.stringify(shown);
        return shown;
    };
    const draw = props => {
        const key = props.message?.id ?? props.messageId ?? props.userId ?? "";
        let row = drawn.get(key);
        if (!row) {
            row = {
                made: surface(null, () => {
                    const before = row.shown;
                    look(row);
                    if (row.shown !== before) refresh(props);
                })
            };
            drawn.set(key, row);
            if (drawn.size > 200) {
                const [first, old] = drawn.entries().next().value;
                old.made.close();
                live.delete(old.made);
                drawn.delete(first);
            }
        }
        const message = toMessage(props.message);
        // `author` takes work to find out, so it stays a getter.
        const own = Object.defineProperties({}, Object.getOwnPropertyDescriptors(props));
        const output = nodes(render(Object.assign(own, { message, channel: toChannel(props.channel) ?? toChannel(equicord.stores.channel(props.channelId ?? message?.channel_id)), user: toUser(props.user) })));
        if (output === null) return null;
        row.made.element = output;
        return look(row);
    };
    return { draw, act: ({ messageId, action, value }) => drawn.get(messageId)?.made.action(action, value) };
}

const rows$ = new Map();
const ROWS = { messageAccessories: ["addMessageAccessory", "removeMessageAccessory"], messageDecorations: ["addMessageDecoration", "removeMessageDecoration"], nicknameIcons: ["addNicknameIcon", "removeNicknameIcon"] };
export function addRow(kind, id, render) {
    removeRow(kind, id);
    const api = equicord.ui[kind];
    const [add, remove] = ROWS[kind];
    let queued = false;
    const { draw, act } = accessory(render, ({ message }) => {
        if (rows$.get(kind + id) !== draw) return;
        if (kind === "messageAccessories") return api.refresh(message.id);
        if (kind === "messageDecorations") return api.refresh(message.author?.id);
        // Names on a profile redraw when their factory is registered again.
        if (queued) return;
        queued = true;
        setTimeout(() => {
            queued = false;
            if (rows$.get(kind + id) !== draw) return;
            api[remove](id);
            api[add](id, draw, undefined, act);
        }, 50);
    });
    rows$.set(kind + id, draw);
    api[add](id, draw, undefined, act);
}
export function removeRow(kind, id) {
    if (rows$.delete(kind + id)) equicord.ui[kind][ROWS[kind][1]](id);
}

/** A plugin may import another one, so only the one the bundle is for is handed over. */
export default function definePlugin(plugin) { return plugin; }

export function register(plugin) {
    const name = plainName(plugin.name);
    const id = `ic-${name}`;
    const cleanup = [];
    const definition = {
        name, description: plugin.description, authors: (plugin.authors ?? []).filter(Boolean).map(author), tags: plugin.tags, isVencord: plugin.isVencord ?? false, isModified: plugin.isModified, settings: plugin.settings?.$real ?? plugin.settings,
        async start() {
            // As Vencord does it: turning a plugin on turns on the plugins it needs. The APIs among them are built in here.
            for (const needed of plugin.dependencies ?? []) {
                if (plugins[needed] && !isPluginEnabled(needed)) equicord.Settings.plugins[needed].enabled = true;
            }
            listenForStores();
            listenForJobs();
            for (const [event, callback] of Object.entries(plugin.flux ?? {})) {
                const bound = data => callback.call(plugin, data);
                FluxDispatcher.subscribe(event, bound);
                cleanup.push(() => FluxDispatcher.unsubscribe(event, bound));
            }
            for (const [navId, patch] of Object.entries(plugin.contextMenus ?? {})) {
                const wrapped = wrapMenuPatch(patch);
                equicord.ui.contextMenus.addPatch(navId, wrapped);
                cleanup.push(() => equicord.ui.contextMenus.removePatch(navId, wrapped));
            }
            for (const [key, registry, tag] of [["chatBarButton", equicord.ui.chatBox, "phoenix-chatbutton"], ["userAreaButton", equicord.ui.userArea, "phoenix-userbutton"]]) {
                const button = plugin[key];
                if (!button) continue;
                const props = key === "chatBarButton" ? { isMainChat: true, isAnyChat: true, isEmpty: true, type: { analyticsName: "normal" }, channel: {} } : { iconForeground: "", hideTooltips: false, nameplate: undefined };
                const slot = slotButton(registry, id, button.render, props, tag);
                slot.start();
                cleanup.push(slot.stop);
            }
            if (plugin.accountPanel) cleanup.push(accountPanel(id, plugin.accountPanel));
            if (plugin.headerBarButton) {
                const { render, location, priority } = plugin.headerBarButton;
                const factory = buttonFactory(render, {}, "phoenix-headerbutton");
                cleanup.push(location === "channeltoolbar" ? equicord.ui.headerBar.addChannelToolbarButton(id, factory, priority) : equicord.ui.headerBar.addHeaderBarButton(id, factory, priority));
            }
            for (const [key, kind] of [["renderMessageAccessory", "messageAccessories"], ["renderMessageDecoration", "messageDecorations"], ["renderNicknameIcon", "nicknameIcons"]]) {
                if (!plugin[key]) continue;
                addRow(kind, id, props => plugin[key](props));
                cleanup.push(() => removeRow(kind, id));
            }
            const profiles = UserProfileStore.getUserProfile;
            const started = plugin.start?.();
            if (plugin.managedStyle) {
                toggleCss(plugin.managedStyle, true);
                cleanup.push(() => toggleCss(plugin.managedStyle, false));
            }
            const page = addedPage();
            if (page) {
                const drawn = settingsSurface(() => React.createElement(page.Component, {}));
                definition.settingsTab = { render: drawn.render, onAction: drawn.onAction };
            }
            await started;
            if (UserProfileStore.getUserProfile !== profiles) {
                // Badges the plugin puts on profiles, which Phoenix has a place of its own for.
                const badge = { id: `${id}-profile`, getBadges: ({ userId }) => patchedProfile(userId, id) };
                equicord.badges.addProfileBadge(badge);
                cleanup.push(() => equicord.badges.removeProfileBadge(badge));
            }
        },
        stop() {
            try { plugin.stop?.(); } finally {
                cleanup.splice(0).forEach(undo => { try { undo?.(); } catch (err) { console.error(err); } });
                live.forEach(made => made.close());
                live.clear();
            }
        },
    };
    // What replaces a patch of Discord's page: hooks of Phoenix, written next to the plugin they are for.
    const bound = value => typeof value === "function" ? value.bind(plugin) : value && Object.getPrototypeOf(value) === Object.prototype ? Object.fromEntries(Object.entries(value).map(([key, inner]) => [key, bound(inner)])) : value;
    Object.assign(definition, bound(plugin.phoenix ?? {}));
    if (plugin.settingsAboutComponent) {
        const about = settingsSurface(() => React.createElement(plugin.settingsAboutComponent, {}));
        definition.settingsAboutComponent = about.render;
        definition.onAboutAction = about.onAction;
    }
    if ("toolboxActions" in plugin) definition.toolboxActions = () => toolbox(plugin);
    if (plugin.commands) definition.commands = plugin.commands.map(translateCommand);
    if (plugin.onBeforeMessageSend) definition.onBeforeMessageSend = (channelId, message, options, props) => plugin.onBeforeMessageSend(channelId, message, options, { ...props, channel: toChannel(props?.channel) });
    if (plugin.onBeforeMessageEdit) definition.onBeforeMessageEdit = (channelId, messageId, message) => plugin.onBeforeMessageEdit(channelId, messageId, message);
    if (plugin.onMessageClick) definition.onMessageClick = (message, channel, event) => plugin.onMessageClick(toMessage(message), toChannel(channel), event);
    if (plugin.userProfileBadges) definition.userProfileBadges = plugin.userProfileBadges.map(badge => ({ ...badge, id: badge.id ?? badge.key ?? id }));
    if (plugin.messagePopoverButton) {
        const { render, icon } = plugin.messagePopoverButton;
        definition.messagePopoverButton = {
            icon: icon ? iconPath(icon) : undefined, render(message) {
                const button = render(toMessage(message));
                return button ? { ...button, icon: iconPath(button.icon), key: undefined, message: undefined, channel: undefined } : null;
            },
        };
    }
    if (plugin.renderMemberListDecorator) definition.renderMemberListDecorator = props => decoration(plugin.renderMemberListDecorator({ ...props, user: toUser(props.user), channel: toChannel(props.channel) }));
    equicord.definePlugin(definition);
}

/** The icon and text of a decorator, which Phoenix lays out itself. */
export function decoration(output) {
    if (!nodes(output)) return null;
    const root = new Root(output, () => { });
    const found = [];
    const walk = host => {
        for (const child of host.children) {
            if (typeof child === "string") found.push({ text: child });
            else if (child.tag === "svg") found.push({ icon: iconPath(React.createElement("svg", { ...child.props })), size: Math.min(24, Math.max(8, Number(child.props.width) || 16)), color: child.props.fill && !/current/i.test(child.props.fill) ? child.props.fill : undefined, tooltip: child.props["aria-label"] ?? host.props.title });
            else if (child.tag === "img") found.push({ icon: child.props.src, size: Math.min(24, Math.max(8, Number(child.props.width) || 16)), tooltip: child.props.title ?? child.props.alt });
            else walk(child);
        }
    };
    try { walk(root.render()); } finally { root.close(); }
    return found.length ? found : null;
}
void findOption; void GuildStore;
