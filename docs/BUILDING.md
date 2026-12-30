# Building

Everything here was built on Windows 11 without Visual Studio, with Rust's GNU toolchain. The scripts
run in Git Bash, which comes with Git for Windows. Building with the MSVC toolchain has not been tried.

## 1. What you need

| For | You need |
| --- | --- |
| The installer | [Git for Windows](https://git-scm.com), [Rust](https://rustup.rs) |
| The engine and its plugins as well | [Node](https://nodejs.org) 22 or later with [pnpm](https://pnpm.io), [Zig 0.17.1](https://ziglang.org/download/) unpacked anywhere |
| `scripts/pluginlist.py` and releases | Python 3 |

## 2. Set it up once

```bash
# From the local Snowcord source checkout:
bash scripts/setup.sh
```

Then say where Zig is, and build the engine before the installer, which carries it:

```bash
export ZIG_EXE=C:/tools/zig-x86_64-windows-0.17.1/zig.exe
bash scripts/engine.sh build
bash scripts/installer.sh build
```

## 3. Commands

| Command | What it does |
| --- | --- |
| `bash scripts/engine.sh check` | Type-checks the plugins and checks the engine |
| `bash scripts/engine.sh test [names]` | The engine's tests, which run the plugins on the real runtime with made-up data |
| `bash scripts/engine.sh build` | Makes `dist/snowcord.dll` and `dist/source.tar.gz` |
| `bash scripts/installer.sh check`, `test` or `build` | The installer. `build` makes `dist/Snowcord Installer.exe` |
| `python scripts/pluginlist.py` | Writes PLUGINS.md |

Settings, all optional: `J` is how many jobs Cargo runs,
`LEGALCORD_BUILD` a folder on another drive for the build files, which take several GB.

`scripts/installer.sh build` builds Snowcord Launcher first and embeds it in the installer. Both get the Snowcord icon through
`zig rc`, so set `ZIG_EXE` as above or put Zig on PATH.

The first build of anything is slow, since every library is built too. Later ones are much quicker.
On a computer with 8 GB of memory, don't run two builds at once.

## 4. Try it in Discord

1. Build the engine, then the installer.
2. Open `dist/Snowcord Installer.exe` and press Install. It restarts Discord, which ends a call.
3. In Discord: Settings, Plugins under Snowcord Settings, and turn your plugin on.

## Why there are helper tools

| Folder | Why |
| --- | --- |
| `tools/dlltool` | Rust's GNU toolchain calls `dlltool`, which only a full MinGW has. This does the part Rust needs |
| `tools/zigcc` | Lets the engine's C code build with Zig. One program, copied as `zigcc`, `zigcxx` and `zigar` |
| `tools/extralibs` | Import libraries that Rust's own MinGW leaves out |

`scripts/env.sh` links with `rust-lld`, because the GNU toolchain's own linker mixes up import tables.

## Publishing a new version

1. Run the tests, build both, and commit.
2. Make a GitHub release with `dist/Snowcord Installer.exe` as `Snowcord.Installer.exe`, and `dist/snowcord.dll`. The Updater tab
   compares the release's tag with the commit a build was made from, and downloads `snowcord.dll`.

The updating launcher is a separate build: `bash scripts/installer.sh launcher`. See [LAUNCHER.md](LAUNCHER.md) for stable client releases and manual launcher updates.
