# Snowcord Launcher


For stable v0.1.8, run **Snowcord Installer** once. Open **Snowcord Launcher** from the Start menu for later updates.

Launcher 0.6.1 and the matching installer use a dark split layout, the SC logo, a serif headline, raised buttons, ambient glow and falling snow. Preferences let you turn off snowfall, glow, interface animations and automatic update checks. Preferences are saved locally; manual update checks remain available. The system headline font is loaded at runtime and is not redistributed.
It is a portable Windows launcher. Starting with 0.5.0, it can replace itself after you choose Update launcher; keep it in a writable folder.
Discord Phoenix must already be installed. The matching installer handles Sunbird automatically.

The launcher checks public releases from **hollowpeople/snowcord** on startup, every 30 minutes
while open, and when you press **Check for updates**. No GitHub login is needed.
It shows the latest stable client release on the Launch tab. Press **Update Snowcord** to
download, verify and apply it, or **Preferences → Repair** to reapply it. Close Discord first, then press
**Launch Snowcord** when the update finishes. Downloading never restarts Discord automatically.
Existing plugin settings stay in their existing locations.

Only published, non-draft, non-prerelease releases are considered. If the repository contains
only previews, the launcher explicitly says there is no stable release yet. It does not
silently install a preview or fall back to its bundled older client. During an outage, an
already-installed client can still be started. Client updates and repairs require GitHub.

## Prerelease launcher

The v1.0.1 installer includes Launcher 0.7.1 and puts **Snowcord Launcher** in the Start menu. It is also on the [prerelease page](https://github.com/hollowpeople/snowcord/releases/tag/v1.0.1) by itself. It needs no Sunbird and offers no client older than 1.0.0. Follow the [prerelease instructions](INSTALL.md#v101-prerelease) for updates.

## Publishing client updates

Build the normal installer with `bash scripts/installer.sh build` and attach it as
**Snowcord.Installer.exe** to a stable GitHub release. Do not upload the launcher binary
under that name: the updater runs the installer CLI, not a second launcher.
The installer must accept `install` and `repair`, followed by `--discord <folder>`.

GitHub's asset SHA-256 digest is used when available. Otherwise attach **SHA256SUMS.txt**
with one line containing the installer SHA-256, two spaces, and `Snowcord.Installer.exe`.
Downloads use HTTPS and bounded sizes/timeouts; the complete payload size and SHA-256
must match before any downloaded executable can run. These checks trust the repository
publisher and GitHub; they are integrity checks, not a separate code-signing identity.
Installers must remain compatible with this CLI contract as the launcher is kept long term.

The launcher downloads into an isolated temporary folder under
`%LOCALAPPDATA%\Snowcord\updates`. It records the installed release only after a successful
installer exit. Failed downloads are not applied, concurrent applications are blocked,
and a release older than the recorded installation date is refused. The existing installer
writes files individually; a disk or installer failure can leave a partial update. Repair
can retry it. This is not a full transactional rollback mechanism.

## Launcher updates

Stable setup includes the launcher.
See [INSTALL.md](INSTALL.md) for the instructions included in every release package.

Build with `bash scripts/installer.sh launcher`. Publish a separate stable launcher release
with a tag such as **launcher-v0.6.1**, attaching **Snowcord.Launcher.exe** and
**SHA256SUMS.txt**. The client update channel ignores launcher-prefixed releases.
Launcher 0.5.0 and later offer **Update launcher** for newer launcher versions. They verify
HTTPS downloads against their size and SHA-256, stage beside the current executable,
rename the running file aside, install the replacement and reopen it. A failed replacement
or reopen attempts to restore the previous executable. The old backup is retained beside
it; a non-writable folder causes a clear error without replacing the launcher. No Discord
installer or restart is involved in a launcher-only update.

Launcher 0.4.0 still shows a manual download link: it needs a one-time manual upgrade to
0.5.0 to gain this capability. Nothing installs silently. Tests use mock files and a mock
reopen action; replacement of an actually running mapped executable remains untested.

## Local checks and preview

- `bash scripts/installer.sh check`: compile the normal installer.
- `bash scripts/installer.sh test`: installer and updater unit/mock tests.
- `bash scripts/installer.sh test-launcher`: the same tests with launcher behavior enabled.
- `bash scripts/installer.sh launcher`: produce `dist/Snowcord Launcher.exe`.
- `bash scripts/installer.sh preview-launcher`: build a read-only launcher visual preview.
- `"Snowcord Launcher.exe" check-updates --discord C:\Apps\DiscordPhoenix`: check public
  release metadata without installing or starting Discord; use a dummy folder for testing.

The read-only preview makes no network requests and disables installation commands/actions.
The updater tests use made-up releases, payloads, directories and installer outcomes.
The public GitHub release check was tested with a dummy Discord path. Live Discord installation and future launcher-notice delivery need separate validation.
