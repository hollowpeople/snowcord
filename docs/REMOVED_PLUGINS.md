# Removed plugins

AutoModBypass, FakeMuteAndDeafen, MutualScanner and PlatformIndicatorsSpoofer are not built or bundled. They were removed at the maintainer's request because they bypass moderation, misrepresent voice state or automate account scanning. GitHub has not identified them as a suspension cause. FriendshipRanks is left out at the maintainer's request as well.

`excluded-plugins.txt` lists them, and `scripts/pluginlist.py` and the installer's tests stop when one is back.

PlatformSpoofer is a different plugin from PlatformIndicatorsSpoofer and is bundled: it chooses the device your own client signs in as. It is off until you turn it on, and Discord may act against accounts that use it.
