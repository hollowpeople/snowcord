"""Compare source declarations with Phoenix. Run from the repo root with a local Illegalcord checkout."""
from collections import Counter, defaultdict
from pathlib import Path
import hashlib
import json
import re
import subprocess
import sys
import tarfile
from urllib.parse import quote, unquote


def read(path):
    return Path(path).read_text(encoding="utf-8")


def key(name):
    return name.lower().replace("-", "")


def cell(values):
    return ", ".join(sorted(set(values))) or "—"


def desktop_sources(path):
    # Read the ASAR header and renderer map only. Never unpack or execute its JavaScript.
    data = Path(path).read_bytes()
    offset = 8 + int.from_bytes(data[4:8], "little")
    length = int.from_bytes(data[12:16], "little")
    item = json.loads(data[16:16 + length])["files"]["renderer.js.map"]
    start = offset + int(item["offset"])
    mapping = json.loads(data[start:start + item["size"]])
    files = {}
    for name, body in zip(mapping["sources"], mapping["sourcesContent"], strict=True):
        if "/src/" in name and name.endswith((".ts", ".tsx")) and body is not None:
            files[unquote(name.split("/src/", 1)[1])] = body.replace("\r\n", "\n")
    return hashlib.sha256(data).hexdigest(), files


if len(sys.argv) != 3:
    sys.exit("Usage: python scripts/compare_plugins.py <Illegalcord checkout> <desktop.asar>")
digest, desktop = desktop_sources(sys.argv[2])
entries = {name.rsplit("/", 1)[0] for name in desktop if re.fullmatch(r"[^/]+/[^/]+/index\.tsx?", name)}
pending = {path for path in desktop if path.startswith(("plugins/", "equicordplugins/", "illegalcordplugins/"))}
matches = len(pending)
git = ["git", "-C", sys.argv[1]]
rev = subprocess.check_output(git + ["rev-parse", "HEAD"], text=True).strip()
sources = defaultdict(list)
support = set()
with subprocess.Popen(git + ["archive", rev, "src/plugins", "src/equicordplugins", "src/illegalcordplugins"], stdout=subprocess.PIPE) as archive:
    with tarfile.open(fileobj=archive.stdout, mode="r|") as files:
        for entry in files:
            if not entry.isfile():
                continue
            _, root, folder, path = entry.name.split("/", 3)
            if not path.endswith((".ts", ".tsx")):
                continue
            body = files.extractfile(entry).read().decode("utf-8").replace("\r\n", "\n")
            relative = entry.name.removeprefix("src/")
            if relative in desktop:
                if body != desktop[relative]:
                    sys.exit(f"Desktop source differs from checkout in {relative}")
                pending.remove(relative)
            if folder.startswith("_"):
                support.add(folder)
            else:
                sources[root + "/" + folder].append(body)
    if archive.wait():
        sys.exit("Cannot read upstream archive")

if pending:
    sys.exit(f"Unmatched desktop sources {sorted(pending)}")

paths = dict(line[2:].split("|") for line in read("illegalcord-plugins.txt").splitlines() if "|" in line)
if set(paths.values()) != sources.keys() or len(set(paths.values())) != len(paths):
    sys.exit(f"Check duplicate paths and differences {set(paths.values()) ^ sources.keys()}")
rows = {}
for line in read("PLUGINS.md").splitlines():
    if line.startswith("## "):
        section = line[3:]
    elif line.startswith("| ") and line.split(" | ")[0][2:] in paths:
        name, note = line[2:-2].split(" | ", 1)
        rows[name] = (section, note)

catalog = read("features/src/catalog.rs")
features = {key(name): (name, body) for name, body in re.findall(r'^        (\w+) (".*?)(?=^        \w+ "|^    })', catalog, re.M | re.S)}
hooks = defaultdict(list)
for group, body in re.findall(r'const ([A-Z_]+): [^\n]+? = &\[(.*?)\];', read("features/src/needs.rs"), re.S):
    for name in set(re.findall(r"F::(\w+)", body)):
        hooks[name].append(group.lower())
sunbird = {}
for folder in Path("client/plugins").iterdir():
    if (folder / "src/lib.rs").exists():
        rust = "\n".join(read(file) for file in (folder / "src").rglob("*.rs"))
        sunbird[folder.name] = re.findall(r'\bkey\s*=\s*"(\w+)"', rust)
mapped = set()
review = []
counts = Counter(rows[name][0] for name, path in paths.items() if path in entries)
outside = sorted(name for name, path in paths.items() if path not in entries)
out = [
    "# Illegalcord source comparison",
    "",
    "The [installer](https://github.com/ImHisako/IllegalcordInstaller/blob/b521f030a8bbff0ce25650a08a823b3519991e5a/constants.go#L13) downloads Illegalcord releases. "
    f"This table compares all {len(paths)} plugin folders in [Illegalcord source](https://github.com/ImHisako/Illegalcord/tree/{rev}/src) with [Phoenix status](../PLUGINS.md). "
    f"Shared infrastructure excluded from the plugin count includes {cell(sorted(support))}.",
    "",
    f"The [desktop archive](https://github.com/ImHisako/Illegalcord/releases/latest/download/desktop.asar) has SHA-256 `{digest}`. "
    f"Its renderer source map includes {len(paths) - len(outside)} tracked entry points. All {matches} shared TypeScript files, including shared infrastructure, matched after normalizing line endings. "
    "This checks the upstream source used for the comparison. It does not test Phoenix behavior.",
    "",
    f"**Absent from the desktop map** ({len(outside)}) — {cell(outside)}.",
    "",
    "## Desktop coverage",
    "",
    "| Phoenix status | Desktop entries |",
    "| --- | --- |",
    *(f"| {status} | {count} |" for status, count in counts.most_common()),
    "",
    "A standalone plugin can implement a subset of the original. Consult the last column for known limitations.",
    "",
    "## Source and registration details",
    "",
    "The scan looks for literal OptionType keys and common entry points in TypeScript. Phoenix columns show catalog keys and registration groups for standalone ports, and literal setting keys for local Sunbird replacements. "
    "A dash means no declaration detected. Renames, shared helpers, dynamic defaults and bundled implementations need manual review. Matching declarations do not establish equivalent behavior.",
    "",
    "Regenerate with `python scripts/compare_plugins.py ../originals ../originals/desktop.asar` after regenerating PLUGINS.md.",
    "",
    "| Source | Desktop map | Upstream entry points | Upstream options | Phoenix registration | Phoenix options | Status | Phoenix behavior or gap |",
    "| --- | --- | --- | --- | --- | --- | --- | --- |",
]
for name, path in paths.items():
    source = "\n".join(sources[path])
    options = re.findall(r'\b(\w+)\s*:\s*{\s*type\s*:\s*OptionType\.', source)
    triggers = re.findall(r'\b(patches|commands|contextMenus|flux|start|onBeforeMessageSend|onBeforeMessageEdit|renderChatBarButton|renderMessageAccessory|renderMessagePopoverButton|renderMessageDecoration|renderMemberListDecorator|renderUserArea)\s*[:(]', source)
    status, note = rows[name]
    feature, body = features.get(key(name), ("", ""))
    settings = re.findall(r'\b(?:switch|text|lines|secret|number|color|pick)\("(\w+)"', body)
    if status == "Plugin" and options and not settings:
        review.append(name)
    registration = cell(hooks[feature])
    if status == "Sunbird":
        replacement = re.search(r"`([a-z0-9-]+)`", note)
        if replacement and replacement[1] in sunbird:
            plugin = replacement[1]
            mapped.add(plugin)
            registration = f"[{plugin}](../client/plugins/{plugin}/src/lib.rs)"
            settings = sunbird[plugin]
        else:
            registration = "Check catalog"
    link = f"[{name}](https://github.com/ImHisako/Illegalcord/tree/{rev}/src/{quote(path)})"
    included = "Yes" if path in entries else "No"
    out.append(f"| {link} | {included} | {cell(triggers)} | {cell(options)} | {registration} | {cell(settings)} | {status} | {note} |")
out.extend(["", "## Settings to review", "",
            f"{len(review)} standalone plugins have literal upstream options but no option keys detected in the Phoenix catalog. Check for alternative controls in plugin pages and menus before treating these as missing.", "",
            cell(review)])
out.extend(["", "## Other Sunbird plugins", "", "These local plugins have no direct Sunbird row above. Some contribute to partial ports or overlap a standalone plugin.", "", "| Local source | Setting keys |", "| --- | --- |"])
for plugin in sorted(sunbird.keys() - mapped):
    out.append(f"| [{plugin}](../client/plugins/{plugin}/src/lib.rs) | {cell(sunbird[plugin])} |")
Path("docs/COMPARISON.md").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
