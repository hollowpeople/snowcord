/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

// esbuild options for a plugin copied from Illegalcord: the modules it imports from Vencord come from _runtime.

import type { BuildOptions, Plugin } from "esbuild";
import { existsSync } from "fs";
import { readFile } from "fs/promises";
import { basename, dirname, join, relative } from "path";

const here = import.meta.dirname;
const runtime = join(here, "_runtime");
const NAMED: Record<string, string> = {
    "@webpack": "webpack", "@webpack/common": "common", "@webpack/patcher": "webpack", "@api": "api/index", "react": "react", "react-dom": "common", "react-dom/client": "common",
    "@plugins/_core/settings": "coreSettings", "@components/margins": "components/margins", "@vencord/discord-types": "discordTypes", "@vencord/discord-types/enums": "discordTypes",
    "@components/settings/tabs/BaseTab": "components/settings/index", "@components/settings/tabs": "components/settings/index", "@components/settings/tabs/plugins/PluginModal": "components/settings/index", "@components/settings/tabs/plugins/PluginCard": "components/settings/index",
    "@utils/modal": "common", "@utils/lazyReact": "utils/lazyReact", "lodash/debounce": "debounce", "idb": "idb", "@plugins/messageLogger": "messageLogger", "@components/settings/tabs/plugins/components": "optionComponents",
    "@equicordplugins/musicControls/settings": "musicControls", "@equicordplugins/musicControls/spotify/SpotifyStore": "musicControls",
};

// The bundle keeps the names of these files, so they mustn't say where on this computer it was made.
const inside = (args: { importer: string; }, path: string) => relative(here, join(dirname(args.importer), path)).replaceAll("\\", "/");

function file(path: string) {
    return [path, `${path}.ts`, `${path}.tsx`, join(path, "index.ts"), join(path, "index.tsx")].find(path => /\.\w+$/.test(path) && existsSync(path));
}

const resolve: Plugin = {
    name: "illegalcord",
    setup(build) {
        build.onResolve({ filter: /^(@(webpack|api|components|utils|plugins|vencord)(\/|$)|react(-dom)?(\/|$)|lodash\/|idb$|@equicordplugins\/)/ }, args => {
            const path = file(join(runtime, NAMED[args.path] ?? args.path.replace(/^@/, "")));
            return path ? { path } : { errors: [{ text: `${args.path} is not in the runtime` }] };
        });
        build.onResolve({ filter: /^illegalcord:native$/ }, () => ({ path: "native", namespace: "native" }));
        build.onLoad({ filter: /.*/, namespace: "native" }, async () => {
            const half = join(build.initialOptions.stdin!.resolveDir!, "native.ts");
            if (!existsSync(half)) return { contents: "export const owner = undefined;" };
            const name = /^ {4}name: "(.+)"/m.exec((await readFile(file(join(dirname(half), "index"))!, "utf8")).split("definePlugin({")[1])![1];
            return { contents: `export * from ${JSON.stringify(half)}; export const owner = ${JSON.stringify(name)};`, resolveDir: runtime };
        });
        build.onResolve({ filter: /^(fs|path|crypto|dns\/promises|@main\/settings|@main\/utils\/constants|@illegalcordplugins\/DiscordHardened\/nativeSecurity)$/ }, () => ({ path: join(runtime, "node.ts") }));
        build.onResolve({ filter: /^@illegalcordplugins\/(ghostClient\/settings|legalWarnings)$/ }, () => ({ path: join(runtime, "illegalcord.tsx") }));
        build.onResolve({ filter: /^@illegalcordplugins\// }, args => ({ path: file(join(here, args.path.slice("@illegalcordplugins/".length)))! }));
        build.onResolve({ filter: /^~plugins$/ }, () => ({ path: join(runtime, "plugins.ts") }));
        build.onResolve({ filter: /^file:\/\// }, args => ({ path: inside(args, args.path.slice(7).replace(/\?.*$/, "")), namespace: args.path.endsWith("base64") ? "base64" : "text" }));
        build.onResolve({ filter: /\.css(\?managed)?$/ }, args => ({ path: inside(args, args.path.replace(/\?managed$/, "")), namespace: args.path.endsWith("?managed") ? "managed" : "css" }));
        for (const [namespace, on] of [["css", true], ["managed", false]] as const) build.onLoad({ filter: /.*/, namespace }, async args => ({
            contents: `import { registerCss } from ${JSON.stringify(join(runtime, "css.ts"))};const id = ${JSON.stringify(basename(dirname(args.path)) + "/" + basename(args.path))};registerCss(id, ${JSON.stringify(await readFile(join(here, args.path), "utf8"))}, ${on}, ${/(^|\/)_(runtime|kamidereCompat)\//.test(args.path)});export default id;`, resolveDir: runtime,
        }));
        build.onLoad({ filter: /.*/, namespace: "base64" }, async args => ({ contents: `export default ${JSON.stringify((await readFile(join(here, args.path))).toString("base64"))}` }));
        build.onLoad({ filter: /.*/, namespace: "text" }, async args => ({ contents: `export default ${JSON.stringify(await readFile(join(here, args.path), "utf8"))}` }));
    },
};

export const illegalcord = (dir: string): BuildOptions => ({
    stdin: { contents: `import plugin from ${JSON.stringify(file(join(dir, "index")))};import { register } from ${JSON.stringify(join(runtime, "plugin.tsx"))};register(plugin);`, resolveDir: dir },
    plugins: [resolve],
    inject: [join(runtime, "inject.ts")],
    jsx: "transform",
    jsxFactory: "React.createElement",
    jsxFragment: "React.Fragment",
    treeShaking: true,
    minifySyntax: true,
    minifyWhitespace: true,
    tsconfigRaw: { compilerOptions: { target: "es2022", useDefineForClassFields: true } },
});
