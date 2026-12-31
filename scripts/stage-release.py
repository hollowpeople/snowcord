"""Stage Snowcord release assets locally. Never contacts GitHub or runs what it stages.

python scripts/stage-release.py --output .build/releases/1.0.1 --version 1.0.1 [--launcher]
"""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]
SENSITIVE = re.compile(r"(^|/)(\.git|\.env|session\.json|accounts\.json|debug-shell-token)(/|$)|\.(pk8|p12|pfx|key)$", re.I)


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def safe(name):
    path = PurePosixPath(name.replace("\\", "/"))
    return not path.is_absolute() and ".." not in path.parts and ":" not in name and not SENSITIVE.search(str(path))


def check_source(data):
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        if any(not safe(entry.name) or entry.issym() or entry.islnk() for entry in archive.getmembers()):
            raise ValueError("The source archive holds paths or links that must not be in it")
        if any({entry.uname, entry.gname} != {"snowcord"} for entry in archive.getmembers()):
            raise ValueError("The source archive names the account that built it")


def stage(args):
    output = args.output.resolve()
    output.relative_to(ROOT / ".build")
    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError("Choose a new, empty folder; what is there is never overwritten")
    dist = ROOT / "dist"
    source = (dist / "source.tar.gz").read_bytes()
    check_source(source)
    if source not in (dist / "Snowcord Installer.exe").read_bytes():
        raise ValueError("The installer was built before the engine: build it again")
    names = {"Snowcord.Installer.exe": dist / "Snowcord Installer.exe", "snowcord.dll": dist / "snowcord.dll",
             "source.tar.gz": dist / "source.tar.gz", "README.md": ROOT / "docs/INSTALL.md"}
    if args.launcher:
        names["Snowcord.Launcher.exe"] = dist / "Snowcord Launcher.exe"
    user = re.compile(rb"[a-z]:[\\/]{1,2}users[\\/]{1,2}[^\\/\0]{1,40}[\\/]", re.I)
    assets = []
    for name, path in names.items():
        if name.endswith((".exe", ".dll")) and (found := user.search(path.read_bytes())):
            raise ValueError(f"{path.name} holds a folder of this computer: {found[0]!r}")
        assets.append(Path(shutil.copyfile(path, output / name)))
    git = lambda *what: subprocess.check_output(["git", *what], cwd=ROOT, text=True).strip()
    manifest = {
        "version": args.version, "published": False, "source_commit": git("rev-parse", "HEAD"),
        "source_has_working_tree_changes": bool(git("status", "--porcelain")),
        "assets": [{"name": path.name, "bytes": path.stat().st_size, "sha256": sha(path)} for path in assets],
    }
    (output / "release-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    (output / "SHA256SUMS.txt").write_text("".join(f"{sha(path)}  {path.name}\n" for path in assets), encoding="utf-8", newline="\n")
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--launcher", action="store_true", help="also stage the separately built launcher")
    stage(parser.parse_args())
