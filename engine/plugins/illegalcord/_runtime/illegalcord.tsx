// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// What the copied plugins take from GhostClient and LegalWarnings, which run on their own.
import { Notice } from "./components/Notice";
import { Margins } from "./components/margins";

// GhostClient saves which plugins it paused for as long as it is active.
export const isGhostClientActive = () => {
    const ghost = equicord.PlainSettings.plugins?.GhostClient;
    return !!ghost?.enabled && !!(ghost.active || ghost.suspendedPlugins);
};
export const isInterfaceHidden = isGhostClientActive;

export function MessageLoggerLegalWarning() {
    return (
        <Notice.Warning className={Margins.bottom8}>
            <strong>Persistent message storage has privacy consequences.</strong>
            <p>Log only messages you are authorized to access and retain. You are responsible for any required lawful basis or notice, access controls, a proportionate retention period, and secure deletion. Do not use restored or deleted content for harassment, doxxing, coercion, or unauthorized profiling.</p>
            <p>Nothing in this notice excludes liability that cannot be excluded under applicable law.</p>
        </Notice.Warning>
    );
}

export function SniperLegalWarning() {
    return (
        <Notice.Warning className={Margins.bottom8}>
            <strong>Automated redemption and external-service warning.</strong>
            <p>You are responsible for ensuring that every redemption attempt is authorized and complies with Discord&apos;s rules. Do not use automation, third-party CAPTCHA services, proxies, or webhooks to claim codes unfairly, evade safeguards, misuse another account, or expose personal data and credentials.</p>
            <p>Nothing in this notice excludes liability that cannot be excluded under applicable law.</p>
        </Notice.Warning>
    );
}
