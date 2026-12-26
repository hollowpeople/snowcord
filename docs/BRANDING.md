# Snow Phoenix

Snow Phoenix is an independent continuation of Legalcord Phoenix, created by conciers. Heavenly Snow maintains and helped develop this fork. The runtime derives from Sunbird; plugin credits and licenses for Illegalcord, Equicord, Vencord and their contributors remain intact.

The local rebrand uses a navy/ice-blue installer palette and an original procedural snowflake mark. Client headings, settings labels and notification attribution use Snow Phoenix. The old project logo, donation banner and community invite are no longer presented as this fork's own branding. Upstream source links are explicitly labeled as credits.

Internal `legalcord:` capability names, stored setting keys, crate identifiers and the existing `%LOCALAPPDATA%/Legalcord` installation path remain compatible. The new shortcut is Snow Phoenix; switching back to Sunbird removes both legacy and new shortcuts.

The public destination is [heavenlysnow/snow-phoenix](https://github.com/heavenlysnow/snow-phoenix), maintained by [Heavenly Snow](https://github.com/heavenlysnow). Original upstream attribution is retained.

Supplied release files stay untouched in the user's input directory. Both supplied source snapshots and the runtime source inside the supplied distribution contain `phoenix.pk8`; those archives are not release candidates. The old installer can embed that same source, so it is retained only as an input reference. Clean source snapshots and rebuilt binaries replace them in the staged Snow Phoenix bundle. Input checksums provide provenance without copying signing keys into the repository.

The supplied distribution additionally contains 29 plugin binaries outside the current 205-plugin source catalog (the supplied source snapshot has 221 catalog entries). Those binaries are retained as unreviewed local inputs, separate from the rebuilt release. They are not represented as audited ports or silently added to the installer.

The local reference directory is `.build/incoming-extra-plugins/`: 29 standalone candidates and two Sunbird-directory bundles without local source. Those files are not included in the tested installer. Nothing was removed from the original supplied archives.
