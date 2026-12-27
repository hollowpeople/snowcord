# Snow Phoenix release staging

The public repository is [blurryelement/snowcord](https://github.com/blurryelement/snowcord). Preview downloads are listed under [Releases](https://github.com/blurryelement/snowcord/releases).

The first preview assets were built from commit `e907aafa5d6ff2c87efd790f9bcb4d25c51e83cc`, before publication was authorized. Their staging manifest and embedded UI may still describe a local preview or publication hold; this records the build-time state. Publication does not imply live Discord validation or full plugin parity.

The local preview uses the new Snow Phoenix client and installer branding. Source, plugins, upstream licenses and credits are retained; internal settings and installation paths stay compatible. See [BRANDING.md](BRANDING.md).

Build the runtime first (`scripts/client.sh build` with `LEGALCORD_VERSION=2026.12.26.0002-snow-phoenix-preview`), then check/test/build the installer (`scripts/installer.sh`). This does not install or restart Discord. The runtime source archive excludes signing keys, credentials and Git metadata.

After committing the source, stage the four release asset types with:

```powershell
python scripts/stage-release.py --inputs "<directory containing the supplied files>" --output .build/releases/snow-phoenix-2026.12.26 --date 2026.12.26 --version 2026.12.26.0002-snow-phoenix-preview
```

The output directory must be new and empty. It contains the rebuilt installer, distribution ZIP, ZIP/tar.gz source snapshots, release notes, SHA-256 checksums and a manifest identifying the source commit and original input-file hashes. It is ignored by Git. Packaging never runs input executables or contacts GitHub.

The supplied originals remain untouched. Their source archives contain a signing-key file and are replaced by clean snapshots. Unreviewed extra plugin binaries stay in a separate local input directory, rather than being presented as tested ports. Recovered Sunbird bundles have local source folders and explicit off defaults but were not rebuilt in this pass. Live Discord/UI installation testing remains pending.

## First stable distribution

The v0.1.0 distribution adds the 0.4.0 updating launcher. Its client runtime remains the
previously built 2026.12.27.0004-snowcord-preview runtime; a stable GitHub label does not
change its embedded build ID or imply that remaining plugin parity gaps have been fixed.
See COMPATIBILITY.md and PLUGINS.md for outstanding limitations.

Build both artifacts, commit the source, then add `--launcher --release-version 0.1.0`
to the staging command. The normal installer and launcher are distinct assets:
`Snowcord.Installer.exe` installs a release payload and `Snowcord.Launcher.exe` checks
stable releases and invokes a verified installer. Both are included in `snowcord-dist.zip`.
Future client releases must keep attaching the normal installer and its SHA-256 checksum.
Future manual launcher releases use a `launcher-vX.Y.Z` tag, as described in LAUNCHER.md.

Every future staged build includes docs/INSTALL.md as README.md, embeds it in snowcord-dist.zip, hashes it in SHA256SUMS.txt, and prepends it to RELEASE_NOTES.md. Attach README.md to each release and include its installation section in the published description.
