# Snow Phoenix release staging

Publishing is on hold. No GitHub repository or release has been created or updated. The new GitHub destination has not been confirmed.

The local preview uses the new Snow Phoenix client and installer branding. Source, plugins, upstream licenses and credits are retained; internal settings and installation paths stay compatible. See [BRANDING.md](BRANDING.md).

Build the runtime first (`scripts/client.sh build` with `LEGALCORD_VERSION=2026.12.26.0002-snow-phoenix-preview`), then check/test/build the installer (`scripts/installer.sh`). This does not install or restart Discord. The runtime source archive excludes signing keys, credentials and Git metadata.

After committing the source, stage the four release asset types with:

```powershell
python scripts/stage-release.py --inputs "<directory containing the supplied files>" --output .build/releases/snow-phoenix-2026.12.26 --date 2026.12.26 --version 2026.12.26.0002-snow-phoenix-preview
```

The output directory must be new and empty. It contains the rebuilt installer, distribution ZIP, ZIP/tar.gz source snapshots, release notes, SHA-256 checksums and a manifest identifying the source commit and original input-file hashes. It is ignored by Git. Packaging never runs input executables or contacts GitHub.

The supplied originals remain untouched. Their source archives contain a signing-key file and are replaced by clean snapshots. Unreviewed extra plugin binaries stay in a separate local input directory, rather than being presented as tested ports. Recovered Sunbird bundles have local source folders and explicit off defaults but were not rebuilt in this pass. Live Discord/UI installation testing remains pending.
