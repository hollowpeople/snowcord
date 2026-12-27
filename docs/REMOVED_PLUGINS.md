# Removed plugins

AutoModBypass, FakeMuteAndDeafen and MutualScanner are no longer built or bundled. They were removed at the maintainer’s request because they bypass moderation, misrepresent voice state or automate account scanning. GitHub has not identified them as a suspension cause.

The shared source retains their enum slots to preserve existing plugin IDs. Direct builds are rejected; the packer and installer exclude them, and release staging rejects leftover binaries. Updating with the rebuilt installer removes older Snowcord-marked copies while preserving unrelated plugins with the same names. No live installation was changed during development.

Older local release archives and installers predate this change and must not be published as the updated release. Rebuild and stage fresh artifacts first. Historical source and upstream credits are retained.
