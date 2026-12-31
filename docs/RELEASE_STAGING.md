# Staging a release

The public repository is [hollowpeople/snowcord](https://github.com/hollowpeople/snowcord). Staging puts a release's files into a
folder on this computer, checks them and writes their checksums. It contacts nobody, and publishing is a separate step.

```bash
bash scripts/engine.sh build
bash scripts/installer.sh build
bash scripts/installer.sh launcher
python scripts/stage-release.py --output .build/releases/2.1.0 --version 2.1.0 --launcher
```

Commit first, so that the manifest and the build name the right commit. The folder must be new or empty. It then holds:

| File | What for |
| --- | --- |
| `Snowcord.Installer.exe` | Installs Snowcord. The launcher downloads and runs it for updates, so every release needs it |
| `snowcord.dll` | What the Updater tab in Discord downloads |
| `source.tar.gz` | The source of `snowcord.dll`, which the licence asks for |
| `Snowcord.Launcher.exe` | The launcher. Releases of it alone use a tag such as `launcher-v0.7.0` (see [LAUNCHER.md](LAUNCHER.md)) |
| `README.md`, `SHA256SUMS.txt`, `release-manifest.json` | How to install, and what to check the files against |

It stops when a program holds a folder of the computer it was built on, when the source archive names its owner, or when the installer is older than the engine.
