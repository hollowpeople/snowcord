// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

/** The browser's prompt(), as a dialog of Phoenix. It answers later, so callers await it. */
export const prompt = (title, initial = "", multiline = false) => new Promise(resolve => {
    let text = initial, done = false;
    const finish = answer => { if (!done) { done = true; resolve(answer); } };
    const modal = equicord.ui.modals.open({
        title, size: "sm",
        body: { type: "input", id: "answer", multiline: multiline || undefined, value: text, placeholder: "", action: "answer" },
        footer: [{ id: "cancel", label: "Cancel", variant: "secondary", action: "cancel" }, { id: "ok", label: "OK", variant: "primary", action: "ok" }],
        onAction(action, value) {
            if (action === "answer") { text = value ?? ""; return; }
            finish(action === "ok" ? text : null);
            modal.close();
        },
        onClose: () => finish(null),
    });
});
