// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { Modal, openModal } from "../../common";
export const SettingsTab = ({ children, title }) => <section className="vc-settings-tab">{title && <h2>{title}</h2>}{children}</section>;
export const wrapTab = component => component, handleSettingsTabError = () => { };
export const openSettingsTabModal = Tab => openModal(props => <Modal {...props} size="xl" title={Tab.displayName?.replace("SettingsTab", "") || "Settings"}><Tab /></Modal>);
export const openPluginModal = plugin => openModal(props => <Modal {...props} title={plugin.name}><Settings name={plugin.name} /></Modal>);
const Settings = ({ name }) => { const Node = "phoenix-node"; return <Node node={{ type: "plugin_settings", name: name.replace(/[^A-Za-z0-9]/g, "") }} />; };
export const PluginCard = ({ plugin }) => { const Node = "phoenix-node"; return <Node node={{ type: "plugin_card", name: plugin.name.replace(/[^A-Za-z0-9]/g, "") }} />; };
