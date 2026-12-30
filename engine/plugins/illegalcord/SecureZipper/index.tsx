/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { definePluginSettings } from "@api/Settings";
import { EquicordDevs } from "@utils/constants";
import definePlugin, { OptionType, ReporterTestable } from "@utils/types";
import { showToast } from "@webpack/common";

const settings = definePluginSettings({
    password: {
        type: OptionType.STRING,
        description: "Password used to encrypt uploaded 7z archives with AES-256.",
        default: "",
        placeholder: "Archive password",
        componentProps: {
            type: "password",
            autoComplete: "new-password"
        },
        isValid(value: string) {
            if (value.length === 0) return "Password cannot be empty.";
            if (/[\r\n]/.test(value)) return "Password cannot contain line breaks.";
            return true;
        }
    }
});

export default definePlugin({
    name: "SecureZipper",
    description: "Encrypts Discord uploads into 7z archives with AES-256 before sending. (Required 7zip & Windows)",
    authors: [EquicordDevs.irritably],
    tags: ["Privacy", "Utility"],
    reporterTestable: ReporterTestable.None,
    settings,
    start() {
        // The engine makes the archives, as native.ts did, right where Phoenix takes a file.
        if (!equicord.native.secureZipperReady?.()) {
            showToast({ text: "SecureZipper can't work with this version of Discord. Files are sent as they are.", variant: "critical" });
        }
    },
    phoenix: {
        gateway: {
            "equicord:secure-zipper"({ error, text }: { error: boolean; text: string; }) {
                showToast(error ? { text, variant: "critical" } : { text });
            }
        }
    }
});
