# Private Snowcord transfer

Destination: hollowpeople/snowcord. Created and verified private. Transfer authorized by the maintainer.

## Approved releases

- v0.1.0: original historical stable assets, unchanged.
- v0.1.1: original historical stable assets, unchanged; includes MessageLogger.
- launcher-v0.5.0: newest rebuilt launcher, installation README and checksums.
- v0.1.2: newest rebuilt installer and launcher, distribution ZIP, matching source ZIP/tarball, installation README, checksums and manifest.

No historical preview or installer design preview releases will be published.

## Preservation and limitations

Preserve the current 35-commit project ancestry plus the new distribution changes. Do not mirror unrelated refs or the old v2026.12.25 tag: that separate history contains a signing key. Never publish credentials, key-bearing input archives, desktop.asar or build caches.

Historical v0.1.0 and v0.1.1 retain AutoModBypass, FakeMuteAndDeafen and MutualScanner at the maintainer's explicit request to preserve old release files. New v0.1.2 excludes them. Historical binaries retain their original release destinations and behavior; they are archival snapshots, not the current recommended installation.

The current launcher targets hollowpeople/snowcord but cannot authenticate private release downloads. Authorized users must download updates manually while signed in until private-channel authentication is implemented. No owner credentials are embedded in builds.

Original authors and licenses remain intact. The README disclaimer describes the project distribution, not a provenance certification of separately obtained Discord binaries or a guarantee of legal compliance.
