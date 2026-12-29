"""Stage Snowcord release assets locally. Never contacts GitHub or runs input binaries."""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
NAME = "Snowcord"
SENSITIVE = re.compile(r"(^|/)(\.git|\.env|session\.json|accounts\.json|debug-shell-token)(/|$)|\.(pk8|p12|pfx|key)$", re.I)
INPUTS = ["Legalcord.Installer.exe", "legalcord-dist.zip", "legalcord-phoenix-2026.12.26.tar.gz", "legalcord-phoenix-2026.12.26.zip"]

def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()

def safe(name):
    normalized = name.replace("\\", "/")
    if re.match(r"^[A-Za-z]:", normalized) or normalized.startswith("//") or "\0" in normalized:
        return False
    p = PurePosixPath(normalized)
    return not p.is_absolute() and ".." not in p.parts and not SENSITIVE.search(str(p))

def archive_names(data):
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        entries = archive.getmembers()
        if any(not safe(entry.name) or entry.issym() or entry.islnk() for entry in entries):
            raise ValueError("Runtime source archive contains excluded paths or links")
        return [entry.name for entry in entries]

def stage(args):
    if not re.fullmatch(r"\d{4}\.\d{2}\.\d{2}", args.date):
        raise ValueError("Use a YYYY.MM.DD release date")
    output = args.output.resolve()
    output.relative_to(ROOT / ".build")
    output.mkdir(parents=True, exist_ok=True)
    if list(output.iterdir()):
        raise ValueError("Choose a new, empty staging directory; existing assets are never overwritten")
    dist = ROOT / "dist"
    installer = dist / "Snowcord Installer.exe"
    required = [installer, dist / "phoenix.dll", dist / "source.tar.gz"]
    for path in required:
        if not path.is_file():
            raise ValueError(f"Build the branded asset first: {path.name}")
    archive_names((dist / "source.tar.gz").read_bytes())
    installer_bytes = installer.read_bytes()
    if (dist / "source.tar.gz").read_bytes() not in installer_bytes:
        raise ValueError("Installer does not embed the current clean runtime source archive")
    if b"Snowcord Installer" not in installer_bytes:
        raise ValueError("Installer does not contain Snowcord branding")
    if args.version.encode() not in (dist / "phoenix.dll").read_bytes():
        raise ValueError("Runtime version does not match the requested Snowcord build")
    # Use only the known source tree; no .git history, local inputs or build folders.
    raw = subprocess.check_output(["git", "ls-files", "--cached", "-z"], cwd=ROOT)
    files = sorted({name.decode() for name in raw.split(b"\0") if name})
    files = [name for name in files if safe(name) and (ROOT / name).is_file() and not (ROOT / name).is_symlink()]
    prefix = f"snowcord-{args.date}"
    zip_path, tar_path = output / f"{prefix}.zip", output / f"{prefix}.tar.gz"
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as zipped, tarfile.open(tar_path, "w:gz") as tarred:
        for name in files:
            path, label = ROOT / name, f"{prefix}/{name}"
            zipped.write(path, label)
            tarred.add(path, arcname=label, recursive=False)
    copied = output / "Snowcord.Installer.exe"
    shutil.copyfile(installer, copied)
    launcher_assets = []
    if args.launcher:
        launcher = output / "Snowcord.Launcher.exe"
        shutil.copyfile(dist / "Snowcord Launcher.exe", launcher)
        launcher_assets.append(launcher)
    plugins = sorted((dist / "plugins").glob("*.wasm"))
    sunbird = sorted((dist / "sunbird").glob("*.wasm"))
    known = set(re.findall(r'^        (\w+) "', (ROOT / "features/src/catalog.rs").read_text(encoding="utf-8"), re.M)) | {"MoreCommands"}
    excluded = set((ROOT / "excluded-plugins.txt").read_text().splitlines())
    if any(path.stem in excluded for path in [*plugins, *sunbird]):
        raise ValueError("Removed plugins remain in dist; do not stage this release")
    known -= excluded
    if {path.stem for path in plugins} != known:
        raise ValueError("Plugin bundles differ from the current source catalog")
    if any(not (ROOT / "client/plugins" / path.stem / "src/lib.rs").exists() for path in sunbird):
        raise ValueError("A bundled Sunbird plugin has no matching local source")
    readme = output / "README.md"
    shutil.copyfile(ROOT / "docs/INSTALL.md", readme)
    distro = output / "snowcord-dist.zip"
    with zipfile.ZipFile(distro, "w", zipfile.ZIP_DEFLATED) as archive:
        for path in [dist / "phoenix.dll", dist / "source.tar.gz", *plugins, *sunbird]:
            archive.write(path, path.relative_to(dist).as_posix())
        archive.write(readme, readme.name)
        archive.write(copied, copied.name)
        for launcher in launcher_assets:
            archive.write(launcher, launcher.name)
        for name in ["LICENSE", "CONTRIBUTORS.md", "docs/BRANDING.md"]:
            archive.write(ROOT / name, name)
        archive.write(ROOT / "client/LICENSE", "LICENSES/Sunbird-EUPL-1.2.txt")
        archive.write(ROOT / "client/crates/runtime-desktop/src/native/assets/oneko/LICENSE", "LICENSES/Oneko-MIT.txt")
        archive.write(ROOT / "injector/assets/Inter-LICENSE.txt", "LICENSES/Inter-LICENSE.txt")
    origin = []
    for name in INPUTS:
        path = args.inputs / name
        if path.is_file():
            origin.append({"name": name, "bytes": path.stat().st_size, "sha256": sha(path), "disposition": "Retained untouched as a local input; rebuilt clean assets replace it"})
        else:
            origin.append({"name": name, "disposition": "Original local input is no longer present; not included in this rebuilt release"})
    assets = [copied, *launcher_assets, distro, tar_path, zip_path, readme]
    manifest = {
        "project": NAME, "version": args.version, "published": False,
        "release_version": args.release_version,
        "source_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source_has_working_tree_changes": bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT)),
        "inputs": origin,
        "assets": [{"name": p.name, "bytes": p.stat().st_size, "sha256": sha(p)} for p in assets],
        "plugins": len(plugins), "sunbird_plugins": len(sunbird),
        "sunbird_provenance": "Recovered from supplied distribution; local source folders exist; not rebuilt in this pass",
        "excluded": "Signing keys, .git metadata, local credentials, and unreviewed provided plugin binaries",
        "validation": "Local builds/tests and offline locator checks only; see docs/COMPATIBILITY.md. Installer was not run against Discord. Publication is a separate step.",
    }
    (output / "release-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    (output / "SHA256SUMS.txt").write_text("".join(f"{sha(p)}  {p.name}\n" for p in assets), encoding="utf-8")
    (output / "RELEASE_NOTES.md").write_text(f"# Snowcord {args.version}\n\nPreview asset snapshot. See the GitHub release and docs/COMPATIBILITY.md for compatibility and validation details.\n\nSnowcord client and installer branding; upstream licenses and credits retained. Existing settings paths and capability IDs remain compatible.\n\nIncludes the current {len(plugins)} plugin bundles and {len(sunbird)} Sunbird bundles with local source. Supplied archives containing signing keys and unreviewed extra binaries are input references, not published assets. Native favorite-store sorting, other plugin-specific parity gaps and live-client validation remain pending as documented in the source.\n", encoding="utf-8")
    notes = output / "RELEASE_NOTES.md"
    notes.write_text(readme.read_text(encoding="utf-8") + "\n\n" + notes.read_text(encoding="utf-8"), encoding="utf-8")
    # Reopen outputs and verify their inventories and contents rather than trusting packing alone.
    for path in [zip_path, distro]:
        with zipfile.ZipFile(path) as archive:
            if archive.testzip() is not None or any(not safe(name) for name in archive.namelist()):
                raise ValueError("Staged ZIP validation failed")
    archive_names(tar_path.read_bytes())
    print(json.dumps({"output": str(output), "assets": [p.name for p in assets], "plugins": len(plugins), "sunbird": len(sunbird), "published": False}))

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inputs", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--date", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--release-version", help="Public distribution version, separate from the unchanged runtime build ID")
    parser.add_argument("--launcher", action="store_true", help="Include the separately built stable-update launcher")
    stage(parser.parse_args())
