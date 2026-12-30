// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

export const { ApplicationCommandType, ApplicationCommandInputType, ApplicationCommandOptionType, OptionalMessageOption, RequiredMessageOption } = equicord.commands;
export const registerCommand = command => equicord.commands.register(command);
export const unregisterCommand = name => equicord.commands.unregister(name);
export const sendBotMessage = (channelId, message) => equicord.commands.sendBotMessage(channelId, message);
export const findOption = (args, name, fallback) => (args ?? []).find(arg => arg.name === name)?.value ?? fallback;
export const generateId = () => `-${Date.now()}`;
