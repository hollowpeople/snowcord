# Snowcord

Snowcord is an independent continuation of Legalcord Phoenix, created by conciers. hollowpeople maintains and helped develop this fork. The runtime derives from Sunbird; plugin credits and licenses for Illegalcord, Equicord, Vencord and their contributors remain intact.

The launcher and installer use ice-blue #8BCCFF accents, a black split layout in the launcher and installer, and an ice-blue S and phoenix-red C with a white outline. The SC mark adapts the [Vencord logo](https://vencord.dev/assets/logo.png) with a new first letter and colors. The README, launcher, installer and in-app settings use the SC mark. The running Windows client keeps the ice-blue Discord taskbar icon in `client/crates/runtime-desktop/src/gpui/assets/snowcord.ico`. Keep that file separate from the SC icon in `injector/assets/snowcord.ico`. Client headings, settings labels and notification attribution use Snowcord. The old project logo, donation banner and community invite are no longer presented as this fork's own branding. Upstream source links are explicitly labeled as credits.

Internal `legalcord:` capability names, stored setting keys, crate identifiers and the existing `%LOCALAPPDATA%/Legalcord` installation path remain compatible. The new shortcut is Snowcord; switching back to Sunbird removes both legacy and new shortcuts.

The release destination is [hollowpeople/snowcord](https://github.com/hollowpeople/snowcord), maintained by [hollowpeople](https://github.com/hollowpeople). Original upstream attribution is retained.

Supplied release files stay untouched in the user's input directory. Both supplied source snapshots and the runtime source inside the supplied distribution contain `phoenix.pk8`; those archives are not release candidates. The old installer can embed that same source, so it is retained only as an input reference. Clean source snapshots and rebuilt binaries replace them in the staged Snowcord bundle. Input checksums provide provenance without copying signing keys into the repository.

The supplied distribution additionally contains 29 plugin binaries outside the active plugin catalog (the supplied source snapshot has 221 catalog entries). Those binaries are retained as unreviewed local inputs, separate from the rebuilt release. They are not represented as audited ports or silently added to the installer.

The local reference directory is `.build/incoming-extra-plugins/`: 29 standalone candidates and two Sunbird-directory bundles without local source. Those files are not included in the tested installer. Nothing was removed from the original supplied archives.
