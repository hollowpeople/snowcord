# Desktop port blockers

Initial engineering triage of the locally pinned source inventory in [COMPARISON.md](COMPARISON.md). Regenerate with `python scripts/plan_ports.py` after updating that comparison. No network access is needed.

120 desktop plugins remain marked Not ported; 34 are marked Partly; 206 have standalone ports. Standalone does not mean full parity. The six declined plugins remain excluded. Non-desktop entries are excluded here.

Each unported desktop entry has one primary workstream, so the counts do not overlap. These are triage assignments based on source declarations, the current status table, the WIT/SDK API inventory and targeted source review. Most entries still need a full source and native implementation review. Counts are candidates for investigation, not promised unlocks or effort estimates.

## Workstreams

| Primary workstream | Entries | Required investigation |
| --- | ---: | --- |
| Legacy client or mod tooling | 26 | Disposition review first: determine which behavior applies to Phoenix or is already replaced. Do not recreate JavaScript internals to increase the port count. |
| Voice, capture and device controls | 17 | Large native bridge effort: device state, reversible controls and capture lifecycle. Codec changes, loopback and screen capture are separate projects, not 17 immediate ports. |
| Avatar, banner and profile rendering | 11 | Resolve image overrides and profile context once; separate avatar, banner, badge and native-profile hooks. External asset providers and account isolation remain per-plugin work. |
| Native settings and action policies | 10 | Inspect each native action and existing settings APIs before adding an interception point. Never export session credentials for login/account features. |
| User-selected files and external services | 8 | File picker/read handles, archive utilities or narrowly scoped service bridges. DNS, P2P and login require independent designs; avoid arbitrary path/process access. |
| Message layout, markup and embeds | 8 | Typed message-body/code-block/media rendering policies with virtualized-row tests; existing accessory text is not a replacement for native layout. |
| Workspace and sidebar layout | 8 | List filtering/grouping and additional mount points. SidebarChat also needs a second conversation view; this is not one hook. |
| Media viewer and playback | 7 | Player controls and media lifecycle first. Image editing, picture-in-picture and background playback require separate capabilities. |
| Drafts, navigation and read state | 6 | Read-only account-scoped draft enumeration, result navigation and explicit read-state/scroll policies. A shared page shell alone does not unlock these. |
| Overlays and cosmetic themes | 4 | Evaluate existing floating panels/theme APIs first; missing loading-screen or workspace placement is separate from rendering a panel. |
| Composer editing, paste and uploads | 3 | Selection/paste context, attachment-picker action and user-selected upload handles. AddAttachments also needs edit-session ownership and attachment preservation. |
| Animation and typing rendering | 3 | Use existing typing events, then add a native typing-row renderer and reversible animation policy. Measure redraw cost. |
| Picker and autocomplete data | 3 | Typed candidate filtering, alias ordering and picker favorites mutations. Emoji autocomplete and GIF picker are distinct hooks. |
| Presence and service integration | 3 | Review existing Legalcord activity support before adding service clients. PlatformSpoofer concerns identify/resume and remains separately blocked. |
| Outbound send queue | 1 | Establish native queue semantics and ordering; never approximate unlimited throughput by bypassing rate limits. |
| Cross-cutting collection | 1 | Read and split each tweak into the other workstreams before estimating. One plugin can depend on several hooks. |
| Bundled sound routing | 1 | Check existing sounds API against the original trigger and selected bundled sounds. No new audio asset is needed for this inventory. |

## Build order

1. **Validate reusable APIs and remove false blockers.** Desktop already supports composer mounts, hovered-message buttons, pages, floating panels, decorations, selected sound replacement and Legalcord activity helpers. Profile tabs fall back to pages on desktop. File exports exist, but the WIT files interface does not provide general user-selected file reads. Confirm each operation on the desktop implementation, not just its WIT declaration.
2. **Implement one small typed hook with two consumers.** Start by investigating emoji autocomplete filtering and alias ordering. NoServerEmojis and FavoriteEmojiFirst are the first consumers: one is a new limited standalone port, one has remaining parity gaps. This is a smaller proof of the shared-hook workflow than a general UI replacement API. Verify the actual native candidate pipeline before promising either behavior.
3. **Add avatar/image override support.** Investigate UserPFP and FullVCPFP first; then evaluate BannersEverywhere, USRBG and Decor as separate consumers. An avatar hook does not automatically implement banners, decorations or external service support. Reuse it for existing EditUsers/LarpCord gaps where applicable.
4. **Build composer and attachment capabilities.** Start with native upload-button actions and selected file handles, then edit-session attachment preservation. NoMaskedUrlPaste needs a separate selection-aware paste policy. Reuse the same fixtures for permissions, cancellation, limits and failure recovery.
5. **Expand message rendering and playback deliberately.** Separate text/code-block policy from media-player controls. Benchmark virtualized scrolling before adding work to every visible message.
6. **Keep voice/capture separate.** Specify device, codec and capture capabilities individually and test a reversible first consumer. Do not let this large workstream stall the smaller batches.

## First shared-hook milestone

Read all upstream NoServerEmojis and FavoriteEmojiFirst files, then inspect the native emoji candidate construction. Return a narrow capability error when a build lacks the hook. Expose candidate identity/type/guild and stable ordering, without exposing message text or session data. Preserve Unicode entries and the original default settings. The existing message-send rewrite hook cannot change autocomplete results. The local hook now ranks aliases and filters recognized custom-emoji markup inserts, with synthetic ownership tests. Unknown insert formats remain unchanged; isolated-client validation and native favorite-store integration are still required. The pinned FavoriteEmojiFirst source handles both alias ranking and native favorites. Native favorite-store integration remains a separate parity gap.

Done means: both consumers use the shared capability; disabling restores native results; competing plugins compose deterministically; exact/prefix aliases and current-server filtering have combined tests; unsupported builds fail clearly; no network or disk lookup runs while drawing. Build only the changed plugins during development, then run the full harness once. A native hook also needs a client build and isolated native validation; fake-data tests alone do not prove a locator or renderer works.

## Performance and delivery gates

Measure stock and modified startup, idle CPU/memory and scroll frame times with the same fixture and enabled-plugin set. Keep transformations cached outside drawing, bound caches and subscriptions, and release hooks on disable/reload. Report measured results instead of claiming stock performance. Separate a useful menu/command version from native UI parity in each plugin description.

Use batches of five to ten related consumers once their shared capability is validated. Run focused tests while iterating and the full suite once per finished batch. Builds remain sequential on this machine. Independent source reviews can be delegated when requested; avoid concurrent edits to the same hook/API files.

## Full unported desktop inventory

| Plugin and pinned source | Primary workstream | Source entry points | Upstream settings to preserve |
| --- | --- | --- | --- |
| [1FA](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/2FA%20HIder) | Native settings and action policies | patches | — |
| [AccountPanelServerProfile](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/accountPanelServerProfile) | Avatar, banner and profile rendering | patches | prioritizeServerProfile |
| [AddAttachments](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/addAttachments) | Composer editing, paste and uploads | start | — |
| [AltKrispSwitch](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/altKrispSwitch) | Voice, capture and device controls | patches | — |
| [AlwaysAnimate](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/alwaysAnimate) | Animation and typing rendering | patches | icons, nameplates, roleGradients, serverBanners, statusEmojis |
| [AlwaysExpandProfiles](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/alwaysExpandProfiles) | Avatar, banner and profile rendering | patches | — |
| [AlwaysTrust](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/alwaysTrust) | Native settings and action policies | patches | confirmModal, domain, file, noDeleteSafety |
| [AnonLi](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/AnonLiDrop) | User-selected files and external services | contextMenus | apiKey, copyAfterUpload, expiryDays, maxDownloads, sendAfterUpload |
| [AutoZipper](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/autoZipper) | User-selected files and external services | start | extensions |
| [BannersEverywhere](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/bannersEverywhere) | Avatar, banner and profile rendering | patches, start | — |
| [BetterActivities](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterActivities) | Avatar, banner and profile rendering | patches | allActivitiesStyle, divider, hideTooltip, iconSize, memberList, removeGameActivityStatus, renderGifs, specialFirst, userPopout |
| [BetterAudioPlayer](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterAudioPlayer.desktop) | Media viewer and playback | patches | oscilloscope, oscilloscopeColor, oscilloscopeSolidColor, spectrograph, spectrographColor, spectrographSolidColor |
| [BetterBackreading](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterBackreading) | Drafts, navigation and read state | flux, patches, start | addChatbarButton, channelOpenScrollMode, clearSavedHistory, imageScrollMargin, maximumLastReadAge, messageCount, messageLoadBuffer, showJumpToPresentSooner, useDiscordMessageCount |
| [BetterBanReasons](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterBanReasons) | Native settings and action policies | patches | isTextInputDefault |
| [BetterCommands](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterCommands) | Legacy client or mod tooling | commands, patches | — |
| [BetterGifPicker](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/betterGifPicker) | Picker and autocomplete data | patches | — |
| [BetterImageEditor](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterImageEditor) | Media viewer and playback | flux, patches | askBeforeSavingCropped, clearLibrary, forgetFraming, librarySize, rememberCrop, saveCropped, transfer |
| [BetterMicrophone](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/betterMicrophone.desktop) | Voice, capture and device controls | start | hideSettingsIcon |
| [BetterRoleDot](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/betterRoleDot) | Avatar, banner and profile rendering | patches | bothStyles, copyRoleColorInProfilePopout |
| [BetterScreenshare](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/betterScreenshare.desktop) | Voice, capture and device controls | contextMenus, patches, start | hideDefaultSettings |
| [BetterSettings](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/betterSettings) | Native settings and action policies | patches, start | — |
| [BetterUploadButton](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/betterUploadButton) | Composer editing, paste and uploads | patches | — |
| [BetterYouTubeEmbeds](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/betterYoutubeEmbeds.desktop) | Message layout, markup and embeds | patches | blockAds, fixBlockedEmbeds, youtubeDescription |
| [BlockKrisp](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/blockKrisp) | Voice, capture and device controls | patches | — |
| [CleanerChannelGroups](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/cleanerChannelGroups) | Workspace and sidebar layout | patches | — |
| [ClipsEnhancements](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/clipsEnhancements.discordDesktop) | Voice, capture and device controls | patches, start | clipsLink, forceAutoClips, forceAutoMontage, forceDistributedClips, forceMediaComments, removeWatermark, richPresenceTagging |
| [ClipUpload](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/clipUpload.desktop) | User-selected files and external services | contextMenus, patches | — |
| [ColorSighted](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/colorSighted) | Message layout, markup and embeds | patches | — |
| [ConfigEditor](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/configEditor.desktop) | Legacy client or mod tooling | start | — |
| [ConsoleCleaner](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/ConsoleCleaner) | Legacy client or mod tooling | patches, start | allowedLoggers, deduplicate, duplicateWindow, minimumLevel, mutedLoggers, statsPanel |
| [ConsoleJanitor](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/consoleJanitor) | Legacy client or mod tooling | patches, start | allowLevel, disableLoggers, disableSpotifyLogger, whitelistedLoggers |
| [ConsoleShortcuts](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/consoleShortcuts) | Legacy client or mod tooling | patches, start | — |
| [CrashHandler](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/crashHandler) | Legacy client or mod tooling | patches | attemptToNavigateToHome, attemptToPreventCrashes |
| [CrashHandlerEnhanced](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/crashHandlerEnhanched) | Legacy client or mod tooling | patches, start | autoDisableCrashedPlugins, autoDisabledPlugins, captureGlobalErrors, crashCount, crashHistory, detectBlankScreen, diagnosticEvents, diagnosticTest, lastCrashAt, lastCrashReport, logCrashesToDisk, navigateHomeOnCrash, notifyOncePerPlugin, promptForUpdates, recentCrashTimes, recoverClient, safeModePlugins, showRecoveryToast, showSupportPopup |
| [CustomDNS](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/CustomDNS) | User-selected files and external services | start | autoStart, cacheMinutes, customDNSv4Primary, customDNSv4Secondary, customDNSv6Primary, customDNSv6Secondary, dnsProvider, enableLogging, excludedPatterns, logLevel, preferIPv6, preloadOnStart, requestTimeoutMs, rewriteFetch, showNotifications, trackedDomains |
| [Decor](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/decor) | Avatar, banner and profile rendering | flux, patches, start | agreedToGuidelines, baseUrl, changeDecoration |
| [DisableCameras](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/disableCameras) | Voice, capture and device controls | patches | — |
| [DiscordDevBanner](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/discordDevBanner) | Legacy client or mod tooling | patches | — |
| [DiscordLock](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/DiscordLock) | Native settings and action policies | start | autoLockMinutes, blurAmount, hint, lockOncePerGuild, lockedChannels, lockedGuilds, lockedUsers, password |
| [DontLimitMe](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/dontLimitMe) | Outbound send queue | patches | — |
| [DraftNavigator](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/draftNavigator) | Drafts, navigation and read state | — | — |
| [DragFavoriteEmotes](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/dragFavoriteEmotes) | Picker and autocomplete data | patches | — |
| [Dragify](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/dragify) | Workspace and sidebar layout | patches, start | allowChatBodyDrop, channelOutput, inviteExpireAfter, inviteMaxUses, inviteTemporaryMembership, reuseExistingInvites, userOutput |
| [EquicordHelper](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/equicordHelper) | Legacy client or mod tooling | flux, patches, renderMessageAccessory | — |
| [Equissant](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/equissant) | Overlays and cosmetic themes | start | amount |
| [EquiTweaks](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/equiTweaks) | Cross-cutting collection | commands, contextMenus, patches, start | accountStandingButton, autoCorrect, disableAdoptTagPrompt, disableHolidayNotifications, enableAutoCorrect, forceRoleIcon, gifPickerTyping, hideVoiceIndicatorForMutedChannels, jsonGateway, noBulletPoints, noMirroredCamera, noModalAnimation, noOnboarding, refreshSlashCommands, removeActivitySection, removeChannelSuggestions, restoreFileDownloadButton, showAllBadges, showYourOwnActivityButtons |
| [ExpandedWidgets](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/expandedWidgets) | Overlays and cosmetic themes | patches | — |
| [F8Break](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/f8break) | Legacy client or mod tooling | start | — |
| [FastGifPicker](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/FastGifPicker) | Picker and autocomplete data | patches, start | backgroundPreloadConcurrency, backgroundPreloadLimit, maxConcurrentLoads, preloadAllInBackground, preloadFavoritesOnStart, previewMode, rememberLoadedPreviews, retryCount, statsPanel |
| [FixCodeblockGap](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/fixCodeblockGap) | Message layout, markup and embeds | patches | — |
| [FixSpotifyEmbeds](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/fixSpotifyEmbeds.desktop) | Message layout, markup and embeds | — | volume |
| [FloeP2PService](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/FloeP2PService.desktop) | User-selected files and external services | commands, contextMenus | — |
| [FrequentQuickSwitcher](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/frequentQuickSwitcher) | Drafts, navigation and read state | patches | — |
| [FullSearchContext](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/fullSearchContext) | Drafts, navigation and read state | contextMenus, patches | — |
| [FullVCPFP](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/fullVcPfp) | Avatar, banner and profile rendering | patches | — |
| [GhostClient](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/ghostClient) | Legacy client or mod tooling | commands, flux, patches, start | active, blacklistedGuilds, hideBrandedActivities, hideInterface, hideSettings, keybind, manualMode, mode, streamerMode |
| [HideServers](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/hideServers) | Workspace and sidebar layout | contextMenus, patches, start | guildsList, resetHidden, showIndicator |
| [IconViewer](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/iconViewer) | Legacy client or mod tooling | start | — |
| [IllegalcordDynamicIsland](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/IllegalcordDynamicIsland) | Workspace and sidebar layout | start | resetPosition |
| [IllegalcordEasterEgg](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/illegalcordEasterEgg) | Legacy client or mod tooling | patches | additionalQuotes, developerVoiceSpectrum |
| [IllegalcordTutorial](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/IllegalcordTutorial) | Legacy client or mod tooling | start | hideFromToolbox |
| [LegalWarnings](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/legalWarnings) | Legacy client or mod tooling | contextMenus, start | showActivationWarnings |
| [LimitlessScreenshare](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/limitlessScreenshare) | Voice, capture and device controls | patches | fpsComponent, fpss, resolutionComponent, resolutions |
| [LoadingQuotes](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/loadingQuotes) | Overlays and cosmetic themes | patches | — |
| [LoginWithQR](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/loginWithQR) | User-selected files and external services | patches, start | scanQr |
| [MediaPlaybackSpeed](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/mediaPlaybackSpeed) | Media viewer and playback | patches | defaultAudioSpeed, defaultVideoSpeed, defaultVoiceMessageSpeed |
| [MicLoopbackTester](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/micLoopbackTester) | Voice, capture and device controls | — | — |
| [MultiInstance](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/MultiInstance) | Legacy client or mod tooling | flux, start | blockExternalTokenAccess, openManager, performanceMode, saveSessionsByDefault, showIcon |
| [MutedServersActivityBadge](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/mutedServersActivityBadge) | Workspace and sidebar layout | patches | — |
| [NeverPausePreviews](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/neverPausePreviews) | Voice, capture and device controls | patches | — |
| [NightcordPort](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/NightcordPort) | Legacy client or mod tooling | — | — |
| [NoDevtoolsWarning](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noDevtoolsWarning) | Legacy client or mod tooling | patches | — |
| [NoMaskedUrlPaste](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noMaskedUrlPaste) | Composer editing, paste and uploads | patches | — |
| [NoMiddleClickPaste](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noMiddleClickPaste) | Legacy client or mod tooling | start | — |
| [NoMosaic](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noMosaic) | Message layout, markup and embeds | patches | — |
| [NoOnboardingDelay](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noOnboardingDelay) | Native settings and action policies | patches | — |
| [NoPushToTalk](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/noPushToTalk) | Voice, capture and device controls | patches | — |
| [NoRoleHeaders](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/noRoleHeaders) | Workspace and sidebar layout | patches | — |
| [NoSystemBadge](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noSystemBadge.discordDesktop) | Legacy client or mod tooling | patches | — |
| [NoTypingAnimation](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noTypingAnimation) | Animation and typing rendering | patches | — |
| [NoUnblockToJump](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/noUnblockToJump) | Drafts, navigation and read state | patches | — |
| [OrbolayBridge](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/orbolayBridge) | User-selected files and external services | flux, start | openConfig, port |
| [OverrideForumDefaults](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/overrideForumDefaults) | Native settings and action policies | patches | defaultLayout, defaultSortOrder |
| [PartyMode](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/partyMode) | Overlays and cosmetic themes | start | — |
| [PermissionFreeWill](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/permissionFreeWill) | Native settings and action policies | patches | lockout, onboarding |
| [PhilsPluginLibrary](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/philsPluginLibrary) | Legacy client or mod tooling | — | — |
| [PictureInPicture](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/pictureInPicture) | Media viewer and playback | patches | — |
| [PlatformSpoofer](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/platformSpoofer) | Presence and service integration | patches | platform |
| [ReactErrorDecoder](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/reactErrorDecoder) | Legacy client or mod tooling | patches, start | — |
| [RemixRevived](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/remix) | Media viewer and playback | contextMenus, start | — |
| [SearchFix](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/searchFix) | Legacy client or mod tooling | patches | — |
| [SecretRingToneEnabler](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/secretRingTone) | Bundled sound routing | patches | onlySnow |
| [SecureZipper](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/SecureZipper) | User-selected files and external services | start | password |
| [ServerBadges](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/ServerBadges) | Avatar, banner and profile rendering | start | manageServers, overrides, profileBadge |
| [ShikiCodeblocks](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/shikiCodeblocks.desktop) | Message layout, markup and embeds | patches, start | bgOpacity, customTheme, ignoredLanguages, theme, tryDiscordHighlighter, useDevIcon |
| [SidebarChat](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/sidebarChat) | Workspace and sidebar layout | contextMenus, patches, start | persistPopoutWindows, persistSidebar, persistedPopoutWindowIds, popoutAlwaysOnTop |
| [SongSpotlight](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/songSpotlight.desktop) | Media viewer and playback | flux, patches, start | collapseSongList, manager, previewVolume, profileSongsLimit |
| [SoundcloudRPC](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/SoundcloudRPC.desktop) | Presence and service integration | start | — |
| [SoundPad](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/SoundPad) | Voice, capture and device controls | — | inputDeviceId, microphoneVolume, monitorLocally, outputDeviceId, volume |
| [StartupTimings](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/startupTimings) | Legacy client or mod tooling | start | — |
| [StereoInstaller](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/stereoInstaller.desktop) | Voice, capture and device controls | start | autoStereoInstaller, hideFromToolbox, installer |
| [StereoScreenshareAudio](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/stereoScreenshareAudio) | Voice, capture and device controls | start | — |
| [StopAutoUnread](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/stopAutoUnread) | Drafts, navigation and read state | patches | — |
| [StreamerModeOn](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/streamerModeOnStream) | Native settings and action policies | flux | — |
| [ThemeAttributes](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/themeAttributes) | Legacy client or mod tooling | patches | — |
| [TidalEmbeds](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/tidalEmbeds) | Message layout, markup and embeds | patches, renderMessageAccessory | — |
| [ToggleVideoBind](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/toggleVideoBind) | Voice, capture and device controls | start | — |
| [TypingTweaks](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/typingTweaks) | Animation and typing rendering | patches | alternativeFormatting, amITyping, showAvatars, showRoleColors |
| [UnlimitedAccounts](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/unlimitedAccounts) | Native settings and action policies | patches | — |
| [UnlockedAvatarZoom](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/unlockedAvatarZoom) | Avatar, banner and profile rendering | patches | zoomMultiplier |
| [UserPFP](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/userpfp) | Avatar, banner and profile rendering | contextMenus, patches, start | overrideServerAvatars |
| [USRBG](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/usrbg) | Avatar, banner and profile rendering | patches, start | — |
| [VCPanelSettings](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/vcPanelSettings) | Workspace and sidebar layout | patches | camera, inputDevice, inputVolume, outputDevice, outputVolume, showInputDeviceHeader, showInputVolumeHeader, showOutputDeviceHeader, showOutputVolumeHeader, showVideoDeviceHeader, title1, title2, title3, uncollapseSettingsByDefault |
| [VoiceMessages](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/voiceMessages) | Voice, capture and device controls | contextMenus, patches, start | echoCancellation, noiseSuppression |
| [VoiceMessagesInBackground](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/voiceMessagesInBackground) | Media viewer and playback | flux, patches | — |
| [VolumeBooster](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/volumeBooster) | Voice, capture and device controls | patches | — |
| [WebpackTarball](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/webpackTarball) | Legacy client or mod tooling | — | patched |
| [WebRTCLeakPrevent](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/webRtcLeakPrevent) | Voice, capture and device controls | start | enableLogs, icePolicy |
| [WigglyText](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/wigglyText) | Message layout, markup and embeds | patches, start | intensity |
| [YMusicSync](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/yMusicSync.desktop) | Presence and service integration | patches, start | activityName, hideAfterPauseSeconds, oauthToken, richPresenceSection, showActivity, showPanel, showSettingsButton, showTrackButton, showVolume, warningSection |

## Partial desktop ports

These are a separate parity backlog. Some standalone ports also have gaps; consult their descriptions in PLUGINS.md. A shared capability can improve both lists without changing the unported count.

| Plugin and pinned source | Current limitation |
| --- | --- |
| [BetterForwards](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/betterForwards) | Sunbird's `send-and-forget` stays in the current channel after forwarding to one destination. Other forwarding controls are unavailable |
| [ClientDiagnostics](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/ClientDiagnostics) | The Client diagnostics tab: no JavaScript heap, as Phoenix has none |
| [CollapsibleUI](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/collapsibleUi) | Sunbird's `collapse-channels`: the channel list only |
| [Declutter](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/declutter) | Sunbird's `no-ads`, `no-profile-themes` and `hide-composer-buttons` |
| [EditUsers](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/editUsers) | Sunbird's `edit-users`: names, not pictures |
| [EquicordToolbox](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/equicordToolbox) | Quick Actions in the Legalcord tab |
| [Experiments](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/experiments) | The developer options in the Legalcord tab |
| [FollowUser](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/FollowUser) | `FollowVoiceUser` |
| [GifCollections](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/gifCollections) | Sunbird's `gif-names`: named GIFs, not collections |
| [GifMaker](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/gifMaker) | `/petpet` and `/imgtogif`: no captions |
| [Hisako's Optimizations](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/Hisako%27s%20Optimizations) | Sunbird's `no-animations` |
| [HomeTyping](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/homeTyping) | `TypingFriends`: beside the person, not on the home button |
| [IGP](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/IGP) | `Securecord` locks messages with a password. No PGP keys |
| [IllegalcordAnnouncements](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/IllegalcordAnnouncements) | The Changelog tab shows what changed in Illegalcord |
| [IllegalMessageLogger](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/illegalMessageLogger) | `MessageLogger` inline edit and deletion markers. No persistent archive, imports or ghost-ping alerts |
| [InvisibleChat](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/invisibleChat.desktop) | `Securecord` locks messages, but doesn't hide that they are locked |
| [JumpToTop](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/jumpToTop) | `JumpTo`: a menu row, not a button |
| [KeyboardNavigation](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/keyboardNavigation) | `CommandPalette`: Ctrl+Shift+P |
| [LarpCord](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/LarpCord) | Sunbird's `edit-users`: names only |
| [MessageClickActions](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/messageClickActions) | Sunbird's `taptap`: double click only |
| [MessageLinkTooltip](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/messageLinkTooltip) | `MessageLinkEmbeds`: under the message, not on hover |
| [MessageLoggerEnhanced](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/messageLoggerEnhanced) | `MessageLogger` inline edit and deletion markers with native previews while available. No persistent archive, image cache, ghost-ping alerts or imports |
| [MiddleClickTweaks](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/middleClickTweaks) | Sunbird's `middle-click-autoscroll` |
| [NewPluginsManager](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/newPluginsManager) | The Changelog tab marks the new plugins |
| [NoNitroUpsell](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/noNitroUpsell) | Sunbird's `no-ads` hides the Nitro row and Gift button. Other promotions can still appear |
| [NotificationTitle](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/notificationTitle.discordDesktop) | `ToastNotifications`: its own popups, not Discord's |
| [OpenOptimizer](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/openOptimizer) | Sunbird's `no-animations` |
| [PingNotifications](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/pingNotifications) | `ToastNotifications` and `MessageNotifier` |
| [PluginStars](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/PluginStars) | The star in each plugin's window, and Show Favorites in the filter |
| [SecurecordOpossum](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/SecurecordOpossum) | `Securecord`: the plain version. The two can't read each other |
| [ShareClientConfig](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/illegalcordplugins/shareClientConfig) | The Backup & Restore tab exports everything to one file |
| [SuperReactionTweaks](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/superReactionTweaks) | Sunbird's `always-super`: the default, not the limit |
| [Translate+](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/equicordplugins/translatePlus) | Sunbird's `translate`: real languages only |
| [VoiceDownload](https://github.com/ImHisako/Illegalcord/tree/fdbddb4bb6c852c8c708fe2743c1e09ae144875b/src/plugins/voiceDownload) | `DownloadAllAttachments`: a menu row |
