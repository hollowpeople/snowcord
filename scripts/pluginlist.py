"""Writes PLUGINS.md from the bundles in engine/dist/plugins and the engine's own plugins.

python scripts/pluginlist.py
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ENGINE = ROOT / "engine"
VOICE = "It changes settings inside the Electron client's voice engine, which has no counterpart to reach in Phoenix"
LEFT_OUT = {
    "ConsoleCleaner": "It filters Discord's messages in the browser's DevTools, which Phoenix doesn't have",
    "CrashHandlerEnhanced": "It brings the web page back after a crash. Phoenix isn't one",
    "ExpandedWidgets": "It changes a check inside the web page's profile editor",
    "FastGifPicker": "It loads lighter previews in the web page's GIF picker. Phoenix's own already does",
    "NightcordPort": "It marks where Illegalcord's plugins came from in Illegalcord's list. The table above says it",
    "OpenOptimizer": "A hidden second name for Hisako's Optimizations, which is here",
    "PluginStars": "Snowcord's plugin list has favorites of its own",
    "WebRTCLeakPrevent": "It wraps the browser's WebRTC. Phoenix has its own voice engine",
    "StereoScreenshareAudio": "It changes the browser's WebRTC. Phoenix has its own voice engine",
    "BetterMicrophone": VOICE, "BetterScreenshare": VOICE, "PhilsPluginLibrary": "It only holds what BetterMicrophone and BetterScreenshare share",
    "StereoInstaller": "It replaces the voice files of the Electron client",
    "DontLimitMe": "It lifts the limit that keeps people from spamming, and says itself that it gets accounts banned",
}
# Equicord-2 lists these so that they can be found, but what they work on isn't in Phoenix.
IMPOSSIBLE = {
    "F8Break": "It pauses the web client in the browser's DevTools, which Phoenix doesn't have",
    "NoDevtoolsWarning": "It hides a warning in the web client's console, which Phoenix doesn't have",
    "ReactErrorDecoder": "It explains React's error codes. Phoenix isn't built with React",
}
DECLINED = ["Stalker", "Surveillance", "MassMention", "NitroSniper", "NitroSniper Nighty Ver", "GhostSelfbot"]


def bundles():
    for file in (ENGINE / "dist/plugins").glob("*.js"):
        head = {}
        for line in file.read_text(encoding="utf-8").splitlines():
            field = re.match(r"// @(\w+) (.*)", line)
            if not field:
                break
            head.setdefault(field[1], field[2])
        origin = "Larpcord" if head["name"] == "NameChanger" else "Snowcord" if "illegalcord" in head else "Vencord, changed by Equicord" if "modified" in head else "Vencord" if "vencord" in head else "Equicord"
        yield head["name"], origin, head["description"]


def built_in():
    for file in (ENGINE / "crates/equicord-loader/src").rglob("*.rs"):
        for name, text in re.findall(r'define_plugin! \{\s*name: "(\w+)",\s*description: "([^"]+)"', file.read_text(encoding="utf-8")):
            yield name, "The engine", text


def states():
    """Which plugins Equicord-2 itself calls unfinished, and which have settings and nothing that uses them.

    Its parity.md is older than its code, so whether a plugin does nothing is read from the code."""
    text = (ENGINE / "docs/parity.md").read_text(encoding="utf-8")
    unfinished = {name.lower() for name in re.findall(r"^\| (\w+) \|", text.split("### Partial")[1].split("### No upstream")[0], re.M)}
    engine = "".join(file.read_text(encoding="utf-8") for kind in ("*.rs", "*.js") for file in (ENGINE / "crates").rglob(kind) if "test" not in file.name)
    told = {"name", "description", "tags", "authors", "isVencord", "isModified", "settings", "required", "enabledByDefault", "searchTerms", "requiresRestart", "dependencies", "stop"}
    empty = set()
    for file in (ENGINE / "plugins").glob("*/index.ts"):
        _, made, plugin = file.read_text(encoding="utf-8").rpartition("definePlugin({")
        if not made:
            continue
        keys = set(re.findall(r"^    (?:async )?(\w+)(?=[:(,<])", plugin, re.M))
        name = re.search(r'name: "(\w+)"', plugin)[1]
        # Its list calls some plugins by their folder.
        if file.parent.name.lower() in unfinished:
            unfinished.add(name.lower())
        if name not in IMPOSSIBLE and keys <= told and not re.search(rf'["./:]{name}["./]', engine):
            empty.add(name.lower())
    return unfinished, empty


partial, stubs = states()
rows = sorted([*bundles(), *built_in()], key=lambda row: row[0].lower())
excluded = set((ROOT / "excluded-plugins.txt").read_text().split())
assert not excluded & {row[0] for row in rows}, "a removed plugin is back"
count = {origin: sum(row[1] == origin for row in rows) for origin in sorted({row[1] for row in rows})}
def state(name, origin):
    if origin in ("Snowcord", "Larpcord", "The engine"):
        return ""
    if name in IMPOSSIBLE:
        return "can't work"
    return "not working yet" if name.lower() in stubs else "partly" if name.lower() in partial else ""


empty = [name for name, origin, _ in rows if state(name, origin) == "not working yet"]
cell = lambda text: text.replace("|", "\\|")
out = [
    "# Plugins", "",
    f"{len(rows)} plugins: " + ", ".join(f"{number} from {origin[0].lower() + origin[1:] if origin == 'The engine' else origin}" for origin, number in count.items()) + ".",
    "`scripts/pluginlist.py` writes this file. Don't change it by hand.", "",
    "Equicord's and Vencord's plugins are Equicord-2's own code for Phoenix. Snowcord's are [Illegalcord](https://github.com/ImHisako/Illegalcord)'s, GPL-3.0-or-later, and run from their original source on the layer in",
    "`engine/plugins/illegalcord/_runtime`. NameChanger is a",
    "port of [Larpcord's](https://github.com/aquaxs1/Larpcord), GPL-3.0-or-later. What a plugin did by patching Discord's web page can't happen in Phoenix, so some have less than the original.",
    "They were tested with made-up data, not on a real account.", "",
    *([f"Equicord-2 is not finished either. **{len(empty)} of its plugins are marked `not working yet`**: they are listed and may have settings, but do nothing",
       "in Phoenix yet."] if empty else []),
    f"{len(IMPOSSIBLE)} are marked `can't work`, and [the reasons](#plugins-that-cant-work-in-phoenix) are below the table.",
    "The ones marked `partly` have something missing. [Equicord-2's own list](engine/docs/parity.md) says what, though its code has moved on since.", "",
    "| Plugin | From | State | What it does |", "| --- | --- | --- | --- |",
    *(f"| {name} | {origin} | {state(name, origin)} | {cell(text)} |" for name, origin, text in rows), "",
    "## Plugins that can't work in Phoenix", "", "They are listed so that you can find them, and turning them on does nothing.", "", "| Plugin | Why |", "| --- | --- |",
    *(f"| {name} | {why} |" for name, why in IMPOSSIBLE.items()), "",
    "## Illegalcord's plugins that aren't here", "", "| Plugin | Why |", "| --- | --- |",
    *(f"| {name} | {why} |" for name, why in sorted(LEFT_OUT.items(), key=lambda item: item[0].lower())),
    f"| {', '.join(DECLINED)} | Declined: they spam, spy on people or take over an account |",
    f"| {', '.join(sorted(excluded))} | Removed at the maintainer's request, see docs/REMOVED_PLUGINS.md |", "",
]
(ROOT / "PLUGINS.md").write_text("\n".join(out), encoding="utf-8", newline="\n")
print(len(rows), count, len(empty), "not working yet,", sum(state(name, origin) == "partly" for name, origin, _ in rows), "partly")
names = {row[0].lower() for row in rows}
print("not working yet:", " ".join(empty))
