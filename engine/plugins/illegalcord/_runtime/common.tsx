// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// @webpack/common for Phoenix: the components, stores and actions plugins import, on top of the plugin API.

import { saveFile } from "./utils/web";
import { TextInputStyles } from "./discordCss";
import { Surface } from "./nodes";
import React, { useEffect, inComponent, usePolled, useState } from "./react";
import { registerCss } from "./css";
import { ChannelStore, FluxDispatcher, GuildStore, SelectedGuildStore, toMessage, toUser, UserStore } from "./stores";

export * from "./react";
export * from "./stores";
export { React };

registerCss("discord", TextInputStyles, true, true);

const { native, RestAPI: Rest } = equicord;
const fail = error => { throw Object.assign(error, { status: error.status, body: error.body }); };
const request = method => options => {
    const { url, query, body, headers } = typeof options === "string" ? { url: options } : options;
    return Rest[method]({ url, query: query && Object.fromEntries(Object.entries(typeof query === "string" ? Object.fromEntries(new URLSearchParams(query)) : query).filter(([, value]) => value != null)), body, headers: headers && Object.fromEntries(Object.entries(headers).filter(([key]) => !/authorization/i.test(key))) }).catch(fail);
};
export const RestAPI = { get: request("get"), post: request("post"), put: request("put"), patch: request("patch"), del: request("del"), delete: request("del"), getAPIBaseURL: () => "https://discord.com/api/v9" };

const path = (...parts) => parts.map(part => typeof part === "function" ? part : () => part);
const endpoint = template => (...ids) => template.replace(/\{\}/g, () => encodeURIComponent(ids.shift() ?? "@me"));
const ENDPOINTS = {
    USER: "/users/{}", USER_PROFILE: "/users/{}/profile", USER_CHANNELS: "/users/@me/channels", USER_RELATIONSHIPS: "/users/{}/relationships", USER_RELATIONSHIP: "/users/@me/relationships/{}", CHANNEL: "/channels/{}", CHANNEL_INVITES: "/channels/{}/invites", CHANNEL_WEBHOOKS: "/channels/{}/webhooks",
    MESSAGES: "/channels/{}/messages", MESSAGE: "/channels/{}/messages/{}", MESSAGE_ACK: "/channels/{}/messages/{}/ack", PINS: "/channels/{}/pins", TYPING: "/channels/{}/typing", REACTIONS: "/channels/{}/messages/{}/reactions/{}/{}",
    CALL: "/channels/{}/call", CALL_RING: "/channels/{}/call/ring", CALL_STOP_RINGING: "/channels/{}/call/stop-ringing", GUILD: "/guilds/{}", GUILDS: "/guilds", GUILD_CHANNELS: "/guilds/{}/channels", GUILD_ROLES: "/guilds/{}/roles", GUILD_ROLE: "/guilds/{}/roles/{}", GUILD_MEMBER: "/guilds/{}/members/{}", GUILD_MEMBERS: "/guilds/{}/members", GUILD_BAN: "/guilds/{}/bans/{}", GUILD_BANS: "/guilds/{}/bans",
    GUILD_EMOJIS: "/guilds/{}/emojis", GUILD_EMOJI: "/guilds/{}/emojis/{}", GUILD_STICKER_PACKS: "/guilds/{}/stickers", GUILD_STICKERS: "/guilds/{}/stickers", GUILD_LEAVE: "/users/@me/guilds/{}", USER_GUILDS: "/users/@me/guilds", GIFT_CODE_RESOLVE: "/entitlements/gift-codes/{}", COLLECTIBLES_PRODUCTS: "/collectibles-products/{}", INVITE: "/invites/{}", ME: "/users/@me",
};
export const Constants = {
    Endpoints: new Proxy({}, { get: (_, name) => ENDPOINTS[name]?.includes("{}") ? endpoint(ENDPOINTS[name]) : ENDPOINTS[name] ?? "" }),
    ChannelTypes: { GUILD_TEXT: 0, DM: 1, GUILD_VOICE: 2, GROUP_DM: 3, GUILD_CATEGORY: 4, GUILD_ANNOUNCEMENT: 5, ANNOUNCEMENT_THREAD: 10, PUBLIC_THREAD: 11, PRIVATE_THREAD: 12, GUILD_STAGE_VOICE: 13, GUILD_FORUM: 15, GUILD_MEDIA: 16 },
    Permissions: {}, UserFlags: { STAFF: 1, PARTNER: 2, HYPESQUAD: 4, BUG_HUNTER_LEVEL_1: 8, HYPESQUAD_ONLINE_HOUSE_1: 64, HYPESQUAD_ONLINE_HOUSE_2: 128, HYPESQUAD_ONLINE_HOUSE_3: 256, PREMIUM_EARLY_SUPPORTER: 512, BUG_HUNTER_LEVEL_2: 16384, VERIFIED_BOT: 65536, VERIFIED_DEVELOPER: 131072, CERTIFIED_MODERATOR: 262144, ACTIVE_DEVELOPER: 4194304 },
    FriendsSections: { ONLINE: "ONLINE", ALL: "ALL", PENDING: "PENDING", BLOCKED: "BLOCKED" }, UserSettingsSections: {},
};
const bits = "CREATE_INSTANT_INVITE KICK_MEMBERS BAN_MEMBERS ADMINISTRATOR MANAGE_CHANNELS MANAGE_GUILD ADD_REACTIONS VIEW_AUDIT_LOG PRIORITY_SPEAKER STREAM VIEW_CHANNEL SEND_MESSAGES SEND_TTS_MESSAGES MANAGE_MESSAGES EMBED_LINKS ATTACH_FILES READ_MESSAGE_HISTORY MENTION_EVERYONE USE_EXTERNAL_EMOJIS VIEW_GUILD_ANALYTICS CONNECT SPEAK MUTE_MEMBERS DEAFEN_MEMBERS MOVE_MEMBERS USE_VAD CHANGE_NICKNAME MANAGE_NICKNAMES MANAGE_ROLES MANAGE_WEBHOOKS MANAGE_GUILD_EXPRESSIONS USE_APPLICATION_COMMANDS REQUEST_TO_SPEAK MANAGE_EVENTS MANAGE_THREADS CREATE_PUBLIC_THREADS CREATE_PRIVATE_THREADS USE_EXTERNAL_STICKERS SEND_MESSAGES_IN_THREADS USE_EMBEDDED_ACTIVITIES MODERATE_MEMBERS".split(" ");
export const PermissionsBits = Object.fromEntries(bits.map((name, i) => [name, 1n << BigInt(i)]));
Constants.Permissions = PermissionsBits;

const KINDS = { MESSAGE: "info", SUCCESS: "success", FAILURE: "danger", CUSTOM: "info", CLIP: "info", LINK: "info", FORWARD: "info", INVITE: "info", BOOKMARK: "info", CLOCK: "info", 0: "info", 1: "success", 2: "danger", message: "info", success: "success", failure: "danger", error: "danger", danger: "danger", critical: "danger", warning: "warning", warn: "warning", info: "info" };
export function showToast(message, type) {
    const text = typeof message === "object" ? message.message ?? message.text ?? message.content : message;
    native.showToast?.(String(text ?? ""), KINDS[(typeof message === "object" ? message.type ?? message.variant : typeof type === "object" ? type?.variant ?? type?.type : type) ?? "MESSAGE"] ?? "info");
}
export const Toasts = { Type: { MESSAGE: 0, SUCCESS: 1, FAILURE: 2, CUSTOM: 3 }, Position: { TOP: 0, BOTTOM: 1 }, genId: () => String(Math.random()), show: showToast, pop() { }, create: (message, type) => ({ message, type }) };

// ---- Modals

const Shell = React.createContext(null);
const open = new Map();
const SIZES = { small: "sm", medium: "md", large: "lg", dynamic: "lg", sm: "sm", md: "md", lg: "lg", xl: "xl" };
const WIDTHS = { sm: 392, md: 440, lg: 630, xl: 740 };
const plain = node => node == null || typeof node === "boolean" ? "" : Array.isArray(node) ? node.map(plain).join("") : typeof node === "object" ? node.$el ? plain(typeof node.type === "function" && !node.props.children ? "" : node.props.children) : "" : String(node);
export const textFrom = plain;
let modalIds = 0;

export function openModal(render, options = {}) {
    const key = options.modalKey ?? `modal-${++modalIds}`;
    closeModal(key);
    let handle;
    let surface;
    const shell = { title: "", size: "md", actions: [] };
    let closed = false;
    const finish = () => {
        if (closed) return;
        closed = true;
        open.delete(key);
        surface.close();
        shell.onClose?.();
        options.onCloseCallback?.();
    };
    const close = () => {
        if (closed) return;
        const { onClose } = shell;
        shell.onClose = undefined;
        finish();
        handle?.close();
        void onClose;
    };
    const describe = () => {
        // The size is known once the content was drawn.
        const { size } = shell;
        let body = surface.render(WIDTHS[size]);
        if (shell.size !== size) body = surface.render(WIDTHS[shell.size]);
        return {
            title: shell.title || " ", size: shell.size, body,
            footer: shell.actions.map((action, i) => ({ id: `footer-${i}`, action: `footer-${i}`, label: plain(action.text ?? action.label ?? action.children), disabled: !!action.disabled, variant: ({ primary: "primary", "critical-primary": "danger", dangerPrimary: "danger", danger: "danger", "critical-secondary": "danger_secondary", dangerSecondary: "danger_secondary", positive: "positive", expressive: "primary" })[action.variant] ?? (action.variant ? "secondary" : "primary") })),
        };
    };
    const props = { transitionState: 1, onClose: close, onCloseCallback: undefined };
    surface = new Surface(<Shell.Provider value={shell}><Late render={render} props={props} /></Shell.Provider>, () => { if (!closed) handle?.update(describe()); });
    handle = equicord.ui.modals.open({
        ...describe(),
        onAction(action, value) {
            const footer = /^footer-(\d+)$/.exec(action);
            if (footer) return void shell.actions[footer[1]]?.onClick?.({ preventDefault() { }, stopPropagation() { } });
            surface.action(action, value);
        },
        onClose: finish,
    });
    open.set(key, { close });
    return key;
}
const Late = ({ render, props }) => render(props);
export const openModalLazy = async (load, options) => openModal(await load(), options);
export const closeModal = key => open.get(key)?.close();
export const closeAllModals = () => [...open.values()].forEach(modal => modal.close());
export const useModalState = () => ({}), hasAnyModalOpen = () => open.size > 0;

/** Phoenix draws the window, title and buttons itself, so a modal hands those over and only its content stays. */
export function Modal({ title, subtitle, size, actions, notice, children, footer, preview, input, onClose, className }) {
    const shell = React.useContext(Shell);
    if (shell) Object.assign(shell, { title: plain(title) || " ", size: SIZES[size] ?? "md", actions: actions ?? [] });
    const rich = typeof title === "object" && title && !plain(title).trim();
    return <div className={className} style={{ display: "flex", flexDirection: "column", gap: 12 }}>
        {rich && title}
        {subtitle && <div style={{ color: "var(--text-muted)", fontSize: 14 }}>{subtitle}</div>}
        {notice && <div style={{ padding: "8px 12px", borderRadius: 8, fontSize: 14, border: "1px solid", color: `var(--text-feedback-${notice.type === "critical" ? "critical" : notice.type === "warning" ? "warning" : notice.type === "positive" ? "positive" : "info"})`, background: `var(--background-feedback-mod-${notice.type === "critical" ? "critical" : notice.type === "warning" ? "warning" : notice.type === "positive" ? "positive" : "info"})` }}>{notice.message}</div>}
        {preview}{input}{children}{footer}
    </div>;
}
export const ModalRoot = ({ size, children, className, style }) => {
    const shell = React.useContext(Shell);
    if (shell) shell.size = SIZES[size] ?? "md";
    return <div className={className} style={{ display: "flex", flexDirection: "column", gap: 12, ...style }}>{children}</div>;
};
export const ModalHeader = ({ children, className }) => <div className={className} style={{ display: "flex", alignItems: "center", gap: 8 }}>{children}</div>;
export const ModalContent = ({ children, className, style }) => <div className={className} style={style}>{children}</div>;
export const ModalFooter = ({ children, className }) => <div className={className} style={{ display: "flex", flexDirection: "row-reverse", gap: 8, justifyContent: "flex-start" }}>{children}</div>;
export const ModalCloseButton = () => null;
export const ModalSize = { SMALL: "small", MEDIUM: "medium", LARGE: "large", DYNAMIC: "dynamic" };

export function ConfirmModal({ title, header, subtitle, body, children, confirmText = "Confirm", cancelText = "Cancel", variant, confirmColor, onConfirm, onCancel, onClose, ...props }) {
    const danger = variant === "danger" || variant === "critical" || /red|danger/i.test(String(confirmColor ?? ""));
    return <Modal {...props} title={title ?? header} subtitle={subtitle} size="sm" actions={[
        ...cancelText ? [{ text: cancelText, variant: "secondary", onClick: () => { onCancel?.(); onClose?.(); } }] : [],
        { text: confirmText, variant: danger ? "critical-primary" : "primary", onClick: () => { onConfirm?.(); onClose?.(); } },
    ]}>{typeof (body ?? children) === "string" ? <div style={{ fontSize: 16 }}>{body ?? children}</div> : body ?? children}</Modal>;
}
export const Alerts = {
    show({ title, body, confirmText = "Okay", cancelText, secondaryConfirmText, onConfirm, onCancel, onConfirmSecondary, onCloseCallback, confirmColor, confirmVariant }) {
        return openModal(props => <Modal {...props} size="sm" title={title} actions={[
            ...cancelText ? [{ text: cancelText, variant: "secondary", onClick() { props.onClose(); onCancel?.(); } }] : [],
            ...secondaryConfirmText ? [{ text: secondaryConfirmText, variant: "secondary", onClick() { props.onClose(); onConfirmSecondary?.(); } }] : [],
            { text: confirmText, variant: /red|danger|critical/i.test(String(confirmColor ?? confirmVariant ?? "")) ? "critical-primary" : "primary", onClick() { props.onClose(); onConfirm?.(); } },
        ]}>{typeof body === "string" ? <div style={{ fontSize: 16 }}>{body}</div> : body}</Modal>, { onCloseCallback });
    },
    confirm: options => new Promise(resolve => Alerts.show({ cancelText: "Cancel", ...options, onConfirm: () => resolve(true), onCancel: () => resolve(false) })),
    close: () => closeAllModals(),
};

// ---- Discord's own controls

export const Clickable = ({ tag = "div", children, ...props }) => React.createElement(tag, { role: "button", ...props }, children);
export const Tooltip = ({ children, text }) => typeof children === "function" ? children({ onMouseEnter() { }, onMouseLeave() { }, onFocus() { }, onBlur() { }, onClick: undefined, "aria-label": typeof text === "string" ? text : undefined }) : children;
export const TooltipContainer = ({ children }) => children;
export const Popout = ({ children, renderPopout, shouldShow }) => {
    const [shown, show] = useState(false);
    const isShown = shouldShow ?? shown;
    return <>{children({ onClick: () => show(!shown), onMouseDown: undefined, onKeyDown() { } }, { isShown })}{isShown && renderPopout({ closePopout: () => show(false), position: "bottom", setPopoutRef() { }, isPositioned: true })}</>;
};
export const TextInput = ({ onChange, value, defaultValue, type, error, inputClassName, className, prefixElement, ...props }) => {
    const [own, setOwn] = useState(defaultValue ?? "");
    return <div className={className} style={{ width: "100%" }}>
        <input {...props} type={type ?? "text"} value={value ?? own} style={{ width: "100%" }} onChange={event => { setOwn(event.target.value); onChange?.(event.target.value, props.name ?? ""); }} />
        {error && <div style={{ color: "var(--text-danger)", fontSize: 12, marginTop: 4 }}>{error}</div>}
    </div>;
};
export const TextArea = ({ onChange, value, defaultValue, error, className, ...props }) => {
    const [own, setOwn] = useState(defaultValue ?? "");
    return <div className={className} style={{ width: "100%" }}><textarea {...props} value={value ?? own} style={{ width: "100%" }} onChange={event => { setOwn(event.target.value); onChange?.(event.target.value, props.name ?? ""); }} />{error && <div style={{ color: "var(--text-danger)", fontSize: 12 }}>{error}</div>}</div>;
};
const keyOf = value => typeof value === "string" ? value : JSON.stringify(value) ?? "";
export const Select = ({ options = [], isSelected, select, serialize = keyOf, isDisabled, disabled, className, value, onChange, placeholder }) => {
    const chosen = options.find(option => isSelected ? isSelected(option.value) : option.value === value);
    return <div className={className} style={{ width: "100%" }}><select value={chosen ? serialize(chosen.value) : ""} disabled={isDisabled ?? disabled} style={{ width: "100%" }} onChange={event => {
        const option = options.find(option => serialize(option.value) === event.target.value);
        if (option) (select ?? onChange)?.(option.value);
    }}>{options.map(option => <option key={serialize(option.value)} value={serialize(option.value)}>{plain(option.label) || plain(placeholder)}</option>)}</select></div>;
};
export const SearchableSelect = ({ options = [], value, onChange, multi, isDisabled, placeholder, className }) => {
    if (!multi) return <Select className={className} options={options} isDisabled={isDisabled} isSelected={entry => entry === (value?.value ?? value)} select={onChange} placeholder={placeholder} />;
    const list = (value ?? []).map(entry => entry?.value ?? entry);
    return <div className={className} style={{ display: "flex", flexDirection: "column", gap: 4 }}>{options.map(option => <Checkbox key={keyOf(option.value)} value={list.includes(option.value)} onChange={() => onChange(list.includes(option.value) ? list.filter(entry => entry !== option.value) : [...list, option.value])}>{option.label}</Checkbox>)}</div>;
};
export const Checkbox = ({ value, checked, onChange, children, disabled, className }) => <label className={className} style={{ display: "flex", alignItems: "center", gap: 8, opacity: disabled ? 0.5 : 1 }}>
    <input type="checkbox" checked={checked ?? value} disabled={disabled} onChange={event => onChange?.(event, event.target.checked)} />
    {children != null && <div style={{ fontSize: 14, flex: 1, minWidth: 0 }}>{children}</div>}
</label>;
export const RadioGroup = ({ value, options = [], onChange, disabled }) => <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>{options.map(option => <label key={keyOf(option.value)} style={{ display: "flex", alignItems: "center", gap: 8 }}><input type="radio" checked={option.value === value} disabled={disabled} onChange={() => onChange?.(option)} /><div>{option.name}{option.desc && <div style={{ fontSize: 12, color: "var(--text-muted)" }}>{option.desc}</div>}</div></label>)}</div>;
export const Slider = ({ initialValue, minValue = 0, maxValue = 100, markers, stickToMarkers, onValueChange, asValueChanges, disabled, className }) => {
    const [value, setValue] = useState(initialValue);
    useEffect(() => { setValue(initialValue); }, [initialValue]);
    const min = markers?.[0] ?? minValue, max = markers?.at(-1) ?? maxValue;
    return <div className={className} style={{ width: "100%" }}><input type="range" min={min} max={max} step={stickToMarkers && markers?.length > 1 ? markers[1] - markers[0] : (max - min) / 1000 || 1} value={value} disabled={disabled} style={{ width: "100%" }} onChange={event => {
        const next = Number(event.target.value);
        setValue(next);
        asValueChanges?.(next);
        onValueChange?.(next);
    }} /></div>;
};
const avatarSize = size => typeof size === "number" ? size : Number(/(\d+)/.exec(String(size ?? 40))?.[1] ?? 40);
export const Avatar = ({ src, size, className, style, onClick }) => <img src={src} className={className} onClick={onClick} style={{ width: avatarSize(size), height: avatarSize(size), borderRadius: "50%", flexShrink: 0, ...style }} />;
export const MaskedLink = ({ href, children, className, onClick }) => <a href={href} className={className} onClick={onClick}>{children ?? href}</a>;
export const ScrollerThin = ({ children, className, style, ...props }) => <div {...props} className={className} style={{ overflowY: "auto", ...style }}>{children}</div>;
export const ScrollerAuto = ScrollerThin, ScrollerNone = ScrollerThin, ListScrollerThin = ScrollerThin;
export const TabBar = ({ children, selectedItem, onItemSelect, className }) => <div className={className} style={{ display: "flex", flexWrap: "wrap", gap: 24, borderBottom: "1px solid var(--border-subtle)", marginBottom: 16 }}>
    {React.Children.toArray(children).filter(React.isValidElement).map(item => <div key={item.props.id} role="button" onClick={() => onItemSelect?.(item.props.id)} style={{ paddingBottom: 10, fontSize: 16, fontWeight: 500, borderBottom: item.props.id === selectedItem ? "2px solid var(--brand-500)" : "2px solid transparent", color: item.props.id === selectedItem ? "var(--text-strong)" : "var(--text-muted)" }}>{item.props.children}</div>)}
</div>;
TabBar.Item = ({ children }) => children;
export const Spinner = () => <div style={{ color: "var(--text-muted)", fontSize: 14 }}>Loading...</div>;
export const Paginator = ({ currentPage, pageSize, totalCount, onPageChange }) => {
    const last = Math.max(1, Math.ceil(totalCount / pageSize));
    return last < 2 ? null : <div style={{ display: "flex", gap: 8, alignItems: "center", justifyContent: "center" }}><button disabled={currentPage <= 1} onClick={() => onPageChange(currentPage - 1)}>Back</button><span>{currentPage} / {last}</span><button disabled={currentPage >= last} onClick={() => onPageChange(currentPage + 1)}>Next</button></div>;
};
export const ColorPicker = ({ color, onChange }) => <input type="color" value={`#${Number(color ?? 0).toString(16).padStart(6, "0")}`} onChange={event => { const hex = /^#?([0-9a-f]{6})$/i.exec(event.target.value); if (hex) onChange?.(parseInt(hex[1], 16)); }} />;
export const Text = ({ variant = "text-md/normal", tag = "div", children, className, style, color }) => {
    const [, kind, size, weight] = /^(text|heading|eyebrow|code|display)(?:-(\w+))?(?:\/(\w+))?/.exec(variant) ?? [];
    const px = { xxs: 10, xs: 12, sm: 14, md: 16, lg: 20, xl: 24, xxl: 32 }[size] ?? 16;
    return React.createElement(tag, { className, style: { fontSize: px, fontWeight: { normal: 400, medium: 500, semibold: 600, bold: 700, extrabold: 800 }[weight] ?? 400, color: color ? `var(--${color})` : undefined, ...style } }, children);
};
export const Forms = { FormTitle: ({ children, className }) => <h5 className={className}>{children}</h5>, FormText: ({ children, className }) => <div className={className} style={{ fontSize: 14 }}>{children}</div>, FormSection: ({ title, children }) => <section>{title && <h5>{title}</h5>}{children}</section>, FormDivider: ({ className }) => <hr className={className} /> };
export const OAuth2AuthorizeModal = () => null;

// ---- Menus. Rows are host nodes, menus.tsx turns them into Phoenix's own rows.

export const Menu = {
    Menu: "menu-root", MenuItem: "menu-item", MenuGroup: "menu-group", MenuSeparator: "menu-separator", MenuCheckboxItem: "menu-checkbox", MenuRadioItem: "menu-radio", MenuControlItem: "menu-control",
    MenuSliderControl: "menu-slider", MenuSearchControl: "menu-search",
};
export const ContextMenuApi = {
    openContextMenu(_, render) {
        ContextMenuApi.close?.();
        const key = openModal(props => {
            ContextMenuApi.close = props.onClose;
            return <Modal {...props} size="sm" title="Menu"><MenuList>{render({ onClose: props.onClose, onSelect() { } })}</MenuList></Modal>;
        });
        return key;
    },
    closeContextMenu() { ContextMenuApi.close?.(); },
};
export const MenuList = ({ children }) => <div style={{ display: "flex", flexDirection: "column", gap: 2 }}>{children}</div>;

// ---- Actions

const openChannel = (guildId, channelId, messageId) => native.openChannel?.(channelId, !guildId || guildId === "@me" ? null : guildId, messageId ?? null);
export const NavigationRouter = {
    transitionTo(url) {
        const match = /^\/channels\/(@me|\d+)(?:\/(\d+))?(?:\/(\d+))?/.exec(url);
        if (match?.[2]) openChannel(match[1], match[2], match[3]);
    },
    transitionToGuild(guildId, channelId, messageId) {
        const target = channelId ?? equicord.stores.channels(guildId).filter(channel => channel.type === 0).sort((a, b) => a.position - b.position)[0]?.id;
        if (target) openChannel(guildId, target, messageId);
    },
    getHistory: () => ({ location: { pathname: `/channels/${SelectedGuildStore.getGuildId() ?? "@me"}/${equicord.stores.activeChannelId() ?? ""}` } }), back() { }, forward() { }, replaceWith(url) { NavigationRouter.transitionTo(url); },
};
export const ChannelRouter = { transitionToChannel: id => openChannel(equicord.stores.channel(id)?.guild_id, id), transitionToThread: channel => openChannel(channel.guild_id, channel.id) };
export const ChannelActions = {
    selectVoiceChannel(channelId) {
        const channel = channelId ? equicord.stores.channel(channelId) : undefined;
        const own = native.selfVoiceState?.();
        equicord.gateway.send(4, { guild_id: channel?.guild_id ?? equicord.stores.voiceState(equicord.stores.me()?.id)?.guild_id ?? null, channel_id: channelId ?? null, self_mute: !!own?.mute, self_deaf: !!own?.deaf, self_video: false });
    },
    disconnect() { ChannelActions.selectVoiceChannel(null); },
    selectChannel: ({ guildId, channelId, messageId }) => openChannel(guildId, channelId, messageId),
    selectPrivateChannel: channelId => openChannel(null, channelId),
};
export const VoiceActions = { ...ChannelActions, toggleSelfMute: () => native.toggleSelfMute?.(), toggleSelfDeaf: () => native.toggleSelfDeaf?.(), setVideoEnabled: on => { if (!!native.selfVideo?.() !== !!on) native.toggleSelfVideo?.(); }, setLoopback: (_, on) => native.setMicLoopback?.(!!on) };
export const ChannelActionCreators = {
    openPrivateChannel: async input => {
        const recipients = [input?.recipientIds ?? input].flat();
        const { body } = await RestAPI.post({ url: "/users/@me/channels", body: { recipients } });
        if (input?.navigateToChannel !== false) openChannel(null, body.id);
        return body.id;
    },
    getOrEnsurePrivateChannel: async id => ChannelStore.getDMFromUserId(id) ?? (await RestAPI.post({ url: "/users/@me/channels", body: { recipients: [id] } })).body.id,
    ensurePrivateChannel: async id => ChannelStore.getDMFromUserId(id) ?? (await RestAPI.post({ url: "/users/@me/channels", body: { recipients: [id] } })).body.id,
};
export const PrivateChannelsUtils = ChannelActionCreators;
const nonce = () => String((BigInt(Date.now() - 1420070400000) << 22n) | BigInt(Math.floor(Math.random() * 4194303)));
export const MessageActions = {
    sendMessage: (channelId, message, _, options) => RestAPI.post({ url: `/channels/${channelId}/messages`, body: { content: message.content ?? "", nonce: nonce(), tts: !!message.tts, flags: message.flags ?? options?.flags ?? 0, ...options?.messageReference ? { message_reference: options.messageReference } : {} } }),
    editMessage: (channelId, id, { content }) => RestAPI.patch({ url: `/channels/${channelId}/messages/${id}`, body: { content } }),
    deleteMessage: (channelId, id) => RestAPI.del({ url: `/channels/${channelId}/messages/${id}` }),
    startEditMessage() { }, sendBotMessage: (channelId, content) => equicord.commands.sendBotMessage(channelId, content), getSendMessageOptionsForReply: () => ({}),
    fetchMessages: async ({ channelId, limit = 50, before }) => (await RestAPI.get({ url: `/channels/${channelId}/messages`, query: { limit, before } })).body,
};
export const InviteActions = {
    resolveInvite: async code => ({ invite: (await RestAPI.get({ url: `/invites/${code}`, query: { with_counts: true } })).body, code }),
    acceptInvite: async ({ inviteKey }) => RestAPI.post({ url: `/invites/${inviteKey}`, body: {} }),
};
export const UserUtils = { getUser: async id => UserStore.getUser(id) ?? toUser((await RestAPI.get({ url: `/users/${id}` })).body) };
export const GuildActions = { leaveGuild: id => RestAPI.del({ url: `/users/@me/guilds/${id}`, body: { lurking: false } }), kickUser: (guildId, id) => RestAPI.del({ url: `/guilds/${guildId}/members/${id}` }) };
export const UserProfileActions = {}, UserSettingsActionCreators = {}, UploadHandler = { promptToUpload: files => { files.forEach(saveFile); showToast("Phoenix can't take files from plugins. Save the file, then drag it into the chat"); } }, UploadManager = {}, DraftType = equicord.commands?.DraftType;
export const openUserSettingsPanel = () => native.openSettings?.(), SettingsRouter = { openUserSettings: key => pages.get(String(key).replace(/_panel$/, ""))?.() ?? equicord.openSettingsTab(), open: key => SettingsRouter.openUserSettings(key) };
/** Settings pages by key, filled by @plugins/_core/settings. */
export const pages = new Map();
export const ApplicationAssetUtils = { fetchAssetIds: async (applicationId, names) => {
    const { body } = await RestAPI.get({ url: `/oauth2/applications/${applicationId}/assets` });
    return Promise.all(names.map(async name => {
        if (!/^https?:/.test(name)) return body.find(asset => asset.name === name)?.id;
        const { body: [made] } = await RestAPI.post({ url: `/applications/${applicationId}/external-assets`, body: { urls: [name] } });
        return made && `mp:${made.external_asset_path}`;
    }));
}, getAssetImage: (_, id) => id, getAssets: () => ({}) };

const inlineText = text => String(text ?? "");
export const Parser = {
    parse: text => inlineText(text), parseTopic: text => inlineText(text), parseToAST: text => [{ type: "text", content: text }], reactParserFor: () => text => inlineText(text),
    defaultRules: { codeBlock: { react: ({ content }) => <pre style={{ background: "#17171a", border: "1px solid var(--border-subtle)", borderRadius: 4, padding: 8, fontSize: 14 }}>{content}</pre> } }, defaultReactOutput: node => node,
};
export const i18n = { t: new Proxy({}, { get: (_, key) => key }), intl: { formatToPlainString: key => String(key), string: key => String(key), format: key => String(key) } };

export const useStateFromStores = (list, get, deps, equal) => !inComponent() ? get() : usePolled(get, equal ?? shallow, deps, list);
export const useStateFromStoresArray = useStateFromStores, useStateFromStoresObject = useStateFromStores;
const shallow = (a, b) => Object.is(a, b) || Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((value, i) => Object.is(value, b[i]));
export const Flux = {
    connectStores: (list, get) => component => props => React.createElement(component, { ...props, ...usePolled(() => get(props), (a, b) => JSON.stringify(a) === JSON.stringify(b)) }),
    useStateFromStores,
    Store: class {
        #listeners = new Set();
        constructor(_, actions = {}) { for (const event in actions) FluxDispatcher.subscribe(event, actions[event]); }
        addChangeListener(listener) { this.#listeners.add(listener); }
        removeChangeListener(listener) { this.#listeners.delete(listener); }
        emitChange() { this.#listeners.forEach(call => call()); }
        initialize() { }
        getName() { return "Store"; }
    },
};
Flux.PersistedStore = Flux.Store;
export const ComponentDispatch = { dispatch() { }, dispatchToLastSubscribed(name, data) { if (name === "INSERT_TEXT") equicord.composer.insertText(data.plainText ?? data.rawText ?? ""); }, subscribe() { }, unsubscribe() { } };

export const createRoot = () => ({ render() { }, unmount() { } });
export const ReactDOM = { createPortal: node => node, render() { }, unmountComponentAtNode() { }, createRoot, flushSync: run => run() };

export const lodash = {
    debounce(fn, wait = 0) {
        let timer, args;
        const run = (...next) => { args = next; clearTimeout(timer); timer = setTimeout(() => { timer = undefined; fn(...args); }, wait); };
        run.cancel = () => { clearTimeout(timer); timer = undefined; };
        run.flush = () => { if (timer !== undefined) { run.cancel(); fn(...args); } };
        return run;
    },
    throttle(fn, wait = 0) {
        let last = 0, timer;
        const run = (...args) => {
            const left = wait - (Date.now() - last);
            clearTimeout(timer);
            if (left <= 0) { last = Date.now(); fn(...args); } else timer = setTimeout(() => { last = Date.now(); fn(...args); }, left);
        };
        run.cancel = () => clearTimeout(timer);
        return run;
    },
    clamp: (value, low, high) => Math.min(Math.max(value, low), high),
    cloneDeep: value => Array.isArray(value) ? value.map(lodash.cloneDeep) : value instanceof Map ? new Map([...value].map(([key, inner]) => [key, lodash.cloneDeep(inner)])) : value instanceof Set ? new Set(value) : value instanceof Date ? new Date(value) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([key, inner]) => [key, lodash.cloneDeep(inner)])) : value,
    merge(target, ...sources) {
        for (const source of sources) for (const [key, value] of Object.entries(source ?? {})) {
            if (value && typeof value === "object" && !Array.isArray(value)) target[key] = lodash.merge(target[key] && typeof target[key] === "object" ? target[key] : {}, value);
            else if (value !== undefined) target[key] = value;
        }
        return target;
    },
    omit: (object, ...keys) => Object.fromEntries(Object.entries(object ?? {}).filter(([key]) => !keys.flat().includes(key))),
    pick: (object, ...keys) => Object.fromEntries(Object.entries(object ?? {}).filter(([key]) => keys.flat().includes(key))),
    isEqual: (a, b) => Object.is(a, b) || !!a && !!b && typeof a === "object" && typeof b === "object" && Object.keys(a).length === Object.keys(b).length && Object.keys(a).every(key => lodash.isEqual(a[key], b[key])),
    uniqBy: (list, by) => [...new Map(list.map(item => [typeof by === "function" ? by(item) : item[by], item])).values()], uniq: list => [...new Set(list)],
    chunk: (list, size) => Array.from({ length: Math.ceil(list.length / size) }, (_, i) => list.slice(i * size, i * size + size)), noop() { }, get: (object, path) => String(path).split(".").reduce((at, key) => at?.[key], object),
    sortBy: (list, by) => [...list].sort((a, b) => by(a) > by(b) ? 1 : by(a) < by(b) ? -1 : 0), isEmpty: value => !value || !Object.keys(value).length, isNil: value => value == null, sample: list => list[Math.floor(Math.random() * list.length)], range: (from, to) => Array.from({ length: to - from }, (_, i) => from + i),
};
export { default as moment } from "./moment";
export const zustandCreate = make => {
    let state;
    const listeners = new Set();
    const set = next => { state = { ...state, ...typeof next === "function" ? next(state) : next }; listeners.forEach(call => call(state)); };
    const get = () => state;
    state = make(set, get);
    return Object.assign((select = value => value) => usePolled(() => select(state)), { getState: get, setState: set, subscribe: call => (listeners.add(call), () => listeners.delete(call)) });
};
export const create = zustandCreate;
export const useDrag = () => [{}, () => { }, () => { }], useDrop = () => [{}, () => { }], hljs = undefined;
export const NoticeRenderer = null, Timestamp = ({ timestamp }) => new Date(timestamp).toLocaleString();
export const DateUtils = { calendarFormat: date => new Date(date).toLocaleString(), dateFormat: date => new Date(date).toLocaleString(), isSameDay: (a, b) => new Date(a).toDateString() === new Date(b).toDateString() };
export const UsernameUtils = { getName: user => user?.globalName ?? user?.global_name ?? user?.username ?? "", getGlobalName: user => user?.globalName, useName: user => UsernameUtils.getName(user), getUserTag: user => user?.username ?? "" };
export const DisplayProfileUtils = { getDisplayProfile: id => null }, openMediaModal = () => { }, openUserProfileModal = async ({ userId }) => { const channel = await ChannelActionCreators.getOrEnsurePrivateChannel(userId).catch(() => null); if (channel) NavigationRouter.transitionTo(`/channels/@me/${channel}`); else showToast("Could not open that user", "FAILURE"); };
void toMessage; void GuildStore; void path;
