"""Generate a source-linked triage of unported desktop plugins. No network or upstream execution."""
from collections import Counter
from pathlib import Path
import re

# Primary blocker only. These are engineering hypotheses, not confirmed port estimates.
GROUPS = {
    "Legacy client or mod tooling": "BetterCommands ConsoleCleaner ConsoleJanitor ConsoleShortcuts CrashHandler CrashHandlerEnhanced DiscordDevBanner EquicordHelper F8Break GhostClient IconViewer MultiInstance NoDevtoolsWarning NoMiddleClickPaste NoSystemBadge PhilsPluginLibrary ReactErrorDecoder SearchFix StartupTimings ThemeAttributes WebpackTarball ConfigEditor IllegalcordEasterEgg IllegalcordTutorial LegalWarnings NightcordPort",
    "Avatar, banner and profile rendering": "AccountPanelServerProfile AlwaysExpandProfiles BannersEverywhere BetterActivities BetterRoleDot Decor FullVCPFP ServerBadges UnlockedAvatarZoom UserPFP USRBG",
    "Message layout, markup and embeds": "BetterYouTubeEmbeds ColorSighted FixCodeblockGap FixSpotifyEmbeds NoMosaic ShikiCodeblocks TidalEmbeds WigglyText",
    "Composer editing, paste and uploads": "AddAttachments BetterUploadButton NoMaskedUrlPaste",
    "Picker and autocomplete data": "BetterGifPicker DragFavoriteEmotes FastGifPicker NoServerEmojis",
    "Drafts, navigation and read state": "BetterBackreading DraftNavigator FrequentQuickSwitcher FullSearchContext NoUnblockToJump StopAutoUnread",
    "Workspace and sidebar layout": "CleanerChannelGroups Dragify HideServers IllegalcordDynamicIsland MutedServersActivityBadge NoRoleHeaders SidebarChat VCPanelSettings",
    "Media viewer and playback": "BetterAudioPlayer BetterImageEditor MediaPlaybackSpeed PictureInPicture RemixRevived SongSpotlight VoiceMessagesInBackground",
    "Voice, capture and device controls": "AltKrispSwitch BetterMicrophone BetterScreenshare BlockKrisp ClipsEnhancements DisableCameras LimitlessScreenshare MicLoopbackTester NeverPausePreviews NoPushToTalk SoundPad StereoInstaller StereoScreenshareAudio ToggleVideoBind VoiceMessages VolumeBooster WebRTCLeakPrevent",
    "User-selected files and external services": "AnonLi AutoZipper ClipUpload CustomDNS FloeP2PService LoginWithQR OrbolayBridge SecureZipper",
    "Native settings and action policies": "1FA AlwaysTrust BetterBanReasons BetterSettings DiscordLock NoOnboardingDelay OverrideForumDefaults PermissionFreeWill StreamerModeOn UnlimitedAccounts",
    "Animation and typing rendering": "AlwaysAnimate NoTypingAnimation TypingTweaks",
    "Overlays and cosmetic themes": "Equissant ExpandedWidgets LoadingQuotes PartyMode",
    "Cross-cutting collection": "EquiTweaks",
    "Presence and service integration": "PlatformSpoofer SoundcloudRPC YMusicSync",
    "Outbound send queue": "DontLimitMe",
    "Bundled sound routing": "SecretRingToneEnabler",
}

NOTES = {
    "Legacy client or mod tooling": "Disposition review first: determine which behavior applies to Phoenix or is already replaced. Do not recreate JavaScript internals to increase the port count.",
    "Avatar, banner and profile rendering": "Resolve image overrides and profile context once; separate avatar, banner, badge and native-profile hooks. External asset providers and account isolation remain per-plugin work.",
    "Message layout, markup and embeds": "Typed message-body/code-block/media rendering policies with virtualized-row tests; existing accessory text is not a replacement for native layout.",
    "Composer editing, paste and uploads": "Selection/paste context, attachment-picker action and user-selected upload handles. AddAttachments also needs edit-session ownership and attachment preservation.",
    "Picker and autocomplete data": "Typed candidate filtering, alias ordering and picker favorites mutations. Emoji autocomplete and GIF picker are distinct hooks.",
    "Drafts, navigation and read state": "Read-only account-scoped draft enumeration, result navigation and explicit read-state/scroll policies. A shared page shell alone does not unlock these.",
    "Workspace and sidebar layout": "List filtering/grouping and additional mount points. SidebarChat also needs a second conversation view; this is not one hook.",
    "Media viewer and playback": "Player controls and media lifecycle first. Image editing, picture-in-picture and background playback require separate capabilities.",
    "Voice, capture and device controls": "Large native bridge effort: device state, reversible controls and capture lifecycle. Codec changes, loopback and screen capture are separate projects, not 17 immediate ports.",
    "User-selected files and external services": "File picker/read handles, archive utilities or narrowly scoped service bridges. DNS, P2P and login require independent designs; avoid arbitrary path/process access.",
    "Native settings and action policies": "Inspect each native action and existing settings APIs before adding an interception point. Never export session credentials for login/account features.",
    "Animation and typing rendering": "Use existing typing events, then add a native typing-row renderer and reversible animation policy. Measure redraw cost.",
    "Overlays and cosmetic themes": "Evaluate existing floating panels/theme APIs first; missing loading-screen or workspace placement is separate from rendering a panel.",
    "Cross-cutting collection": "Read and split each tweak into the other workstreams before estimating. One plugin can depend on several hooks.",
    "Presence and service integration": "Review existing Legalcord activity support before adding service clients. PlatformSpoofer concerns identify/resume and remains separately blocked.",
    "Outbound send queue": "Establish native queue semantics and ordering; never approximate unlimited throughput by bypassing rate limits.",
    "Bundled sound routing": "Check existing sounds API against the original trigger and selected bundled sounds. No new audio asset is needed for this inventory.",
}

rows = []
for line in Path("docs/COMPARISON.md").read_text(encoding="utf-8").splitlines():
    if not line.startswith("| ["):
        continue
    cells = line[2:-2].split(" | ")
    if len(cells) != 8 or cells[1] != "Yes":
        continue
    name = re.match(r"\[([^]]+)\]", cells[0])[1]
    rows.append((name, cells))

assigned = {}
for group, names in GROUPS.items():
    for name in names.split():
        if name in assigned:
            raise SystemExit(f"Duplicate assignment: {name}")
        assigned[name] = group
pending = [(name, cells) for name, cells in rows if cells[6] == "Not ported"]
missing = {name for name, _ in pending} - assigned.keys()
if missing:
    raise SystemExit(f"Unclassified desktop plugins: {sorted(missing)}")
counts = Counter(assigned[name] for name, _ in pending)
coverage = Counter(cells[6] for _, cells in rows)
out = ["# Desktop port blockers", "",
       "Initial engineering triage of the locally pinned source inventory in [COMPARISON.md](COMPARISON.md). Regenerate with `python scripts/plan_ports.py` after updating that comparison. No network access is needed.", "",
       f"{len(pending)} desktop plugins remain marked Not ported; {coverage['Partly']} are marked Partly; {coverage['Plugin']} have standalone ports. Standalone does not mean full parity. The six declined plugins remain excluded. Non-desktop entries are excluded here.", "",
       "Each unported desktop entry has one primary workstream, so the counts do not overlap. These are triage assignments based on source declarations, the current status table, the WIT/SDK API inventory and targeted source review. Most entries still need a full source and native implementation review. Counts are candidates for investigation, not promised unlocks or effort estimates.", "",
       "## Workstreams", "", "| Primary workstream | Entries | Required investigation |", "| --- | ---: | --- |"]
for group, count in counts.most_common():
    out.append(f"| {group} | {count} | {NOTES[group]} |")
out += ["", "## Build order", "",
        "1. **Validate reusable APIs and remove false blockers.** Desktop already supports composer mounts, hovered-message buttons, pages, floating panels, decorations, selected sound replacement and Legalcord activity helpers. Profile tabs fall back to pages on desktop. File exports exist, but the WIT files interface does not provide general user-selected file reads. Confirm each operation on the desktop implementation, not just its WIT declaration.",
        "2. **Implement one small typed hook with two consumers.** Start by investigating emoji autocomplete filtering and alias ordering. NoServerEmojis and FavoriteEmojiFirst are the first consumers: one is a new limited standalone port, one has remaining parity gaps. This is a smaller proof of the shared-hook workflow than a general UI replacement API. Verify the actual native candidate pipeline before promising either behavior.",
        "3. **Add avatar/image override support.** Investigate UserPFP and FullVCPFP first; then evaluate BannersEverywhere, USRBG and Decor as separate consumers. An avatar hook does not automatically implement banners, decorations or external service support. Reuse it for existing EditUsers/LarpCord gaps where applicable.",
        "4. **Build composer and attachment capabilities.** Start with native upload-button actions and selected file handles, then edit-session attachment preservation. NoMaskedUrlPaste needs a separate selection-aware paste policy. Reuse the same fixtures for permissions, cancellation, limits and failure recovery.",
        "5. **Expand message rendering and playback deliberately.** Separate text/code-block policy from media-player controls. Benchmark virtualized scrolling before adding work to every visible message.",
        "6. **Keep voice/capture separate.** Specify device, codec and capture capabilities individually and test a reversible first consumer. Do not let this large workstream stall the smaller batches.", "",
        "## First shared-hook milestone", "",
        "Read all upstream NoServerEmojis and FavoriteEmojiFirst files, then inspect the native emoji candidate construction. Return a narrow capability error when a build lacks the hook. Expose candidate identity/type/guild and stable ordering, without exposing message text or session data. Preserve Unicode entries and the original default settings. The existing message-send rewrite hook cannot change autocomplete results. The local hook now ranks aliases and filters recognized custom-emoji markup inserts, with synthetic ownership tests. Unknown insert formats remain unchanged; isolated-client validation and native favorite-store integration are still required. The pinned FavoriteEmojiFirst source handles both alias ranking and native favorites. Native favorite-store integration remains a separate parity gap.", "",
        "Done means: both consumers use the shared capability; disabling restores native results; competing plugins compose deterministically; exact/prefix aliases and current-server filtering have combined tests; unsupported builds fail clearly; no network or disk lookup runs while drawing. Build only the changed plugins during development, then run the full harness once. A native hook also needs a client build and isolated native validation; fake-data tests alone do not prove a locator or renderer works.", "",
        "## Performance and delivery gates", "",
        "Measure stock and modified startup, idle CPU/memory and scroll frame times with the same fixture and enabled-plugin set. Keep transformations cached outside drawing, bound caches and subscriptions, and release hooks on disable/reload. Report measured results instead of claiming stock performance. Separate a useful menu/command version from native UI parity in each plugin description.", "",
        "Use batches of five to ten related consumers once their shared capability is validated. Run focused tests while iterating and the full suite once per finished batch. Builds remain sequential on this machine. Independent source reviews can be delegated when requested; avoid concurrent edits to the same hook/API files.", "",
        "## Full unported desktop inventory", "", "| Plugin and pinned source | Primary workstream | Source entry points | Upstream settings to preserve |", "| --- | --- | --- | --- |"]
for name, cells in pending:
    out.append(f"| {cells[0]} | {assigned[name]} | {cells[2]} | {cells[3]} |")
out += ["", "## Partial desktop ports", "", "These are a separate parity backlog. Some standalone ports also have gaps; consult their descriptions in PLUGINS.md. A shared capability can improve both lists without changing the unported count.", "", "| Plugin and pinned source | Current limitation |", "| --- | --- |"]
for name, cells in rows:
    if cells[6] == "Partly":
        out.append(f"| {cells[0]} | {cells[7]} |")
Path("docs/BLOCKERS.md").write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
print(f"Classified {len(pending)} unported desktop plugins across {len(counts)} workstreams; {coverage['Partly']} partial entries.")
