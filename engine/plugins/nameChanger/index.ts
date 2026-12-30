import { definePluginSettings } from "@api/Settings";
import definePlugin, { OptionType } from "@utils/types";

const settings = definePluginSettings({
    displayName: {
        type: OptionType.STRING,
        default: "",
        description: "Display name (32 characters)",
    },
    username: {
        type: OptionType.STRING,
        default: "",
        description: "Username (32 characters)",
    },
    overrideNicknames: {
        type: OptionType.BOOLEAN,
        default: false,
        description: "Override server nicknames",
    },
});

// The loader puts the names in while Discord draws yours (patches/name_changer.rs). Nothing is sent.
definePlugin({
    name: "NameChanger",
    description: "Change your display name and username locally. Only you see it, your account stays the same.",
    tags: ["Appearance", "Customisation"],
    authors: [{ name: "Larpcord", id: "0" }],
    settings,
});
