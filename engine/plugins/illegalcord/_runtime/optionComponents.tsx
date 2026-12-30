// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// Vencord's settings rows for pages that draw a plugin's settings themselves.
import { FormSwitch } from "./components/FormSwitch";
import { Select, Slider, TextInput } from "./common";
import { useState } from "./react";
const name = id => id.replace(/([a-z])([A-Z])/g, "$1 $2").replace(/^./, c => c.toUpperCase());
const off = (setting, defined) => typeof setting.disabled === "function" ? !!setting.disabled.call(defined) : !!setting.disabled;
const Row = ({ id, setting, children }) => <div style={{ display: "flex", flexDirection: "column", gap: 8, marginBottom: 16 }}><div style={{ fontSize: 16, fontWeight: 500, color: "var(--text-strong)" }}>{name(id)}</div><div style={{ fontSize: 14, color: "var(--text-muted)" }}>{setting.description}</div>{children}</div>;
const useValue = ({ id, pluginSettings, setting, onChange }) => { const [value, set] = useState(pluginSettings?.[id] ?? setting.default); return [value, next => { set(next); onChange(next); }]; };
const Bool = props => { const [value, set] = useValue(props); return <FormSwitch title={name(props.id)} description={props.setting.description} value={!!value} onChange={set} disabled={off(props.setting, props.definedSettings)} />; };
const Words = props => { const [value, set] = useValue(props); return <Row {...props}><TextInput value={String(value ?? "")} placeholder={props.setting.placeholder ?? "Enter a value"} onChange={set} /></Row>; };
const Num = props => { const [value, set] = useValue(props); return <Row {...props}><TextInput type="number" value={String(value ?? "")} onChange={text => { if (text !== "" && Number.isFinite(Number(text))) set(Number(text)); }} /></Row>; };
const Pick = props => { const [value, set] = useValue({ ...props, setting: { ...props.setting, default: props.setting.options.find(option => option.default)?.value } }); return <Row {...props}><Select options={props.setting.options} isSelected={entry => entry === value} select={set} isDisabled={off(props.setting, props.definedSettings)} /></Row>; };
const Slide = props => { const [value, set] = useValue(props); return <Row {...props}><Slider markers={props.setting.markers} stickToMarkers={props.setting.stickToMarkers} initialValue={value} onValueChange={set} /></Row>; };
const Own = ({ setting, onChange }) => setting.component ? <setting.component setValue={onChange} option={setting} /> : null;
export const OptionComponentMap = { string: Words, number: Num, bigint: Words, boolean: Bool, select: Pick, slider: Slide, component: Own, custom: () => null };
