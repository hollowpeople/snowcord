/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { EquicordDevs } from "@utils/constants";
import definePlugin from "@utils/types";

export default definePlugin({
	name: "DisableAnimations",
	description: "Disables most of Discord's animations.",
	tags: ["Appearance", "Accessibility"],
	authors: [EquicordDevs.seth],
	// Phoenix's own reduced motion preference, which its animations look at.
	start() {
		equicord.native.setReduceMotion?.(true);
	},
	stop() {
		equicord.native.setReduceMotion?.(false);
	},
});
