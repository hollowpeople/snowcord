# Snowcord design previews

launcher-concept.html and installer-concept.html are the approved interactive references. They use sample data and never install files or launch Discord. Native read-only previews are built with scripts/installer.sh preview-launcher and preview-installer.

The native design in injector/src/window.rs follows the supplied black split-layout reference: left-aligned Snowcord logo, bold sans-serif headline, rounded status rows, a flat primary action and ice-blue ambient glows. The ice-blue and red SC icon is shared across the README, launcher, installer and in-app assets.

On opening, the window stays fully black for one second before the centered logo fades in. The logo then glides to its normal left position, followed by the page fading in. Disabling interface animations skips the sequence. Preferences buttons have hover, press and click feedback; switches have gentle spring motion. Mini falling stars and snowflakes render behind the content at about 40% opacity. Existing saved appearance choices are respected. Browser previews also respect the system reduced-motion preference.

Open settings-preview.html with settings-preview.js and snowcord-mark.png beside it for the nine-page settings design. ProfileSets, DiscordHardened, OSINTToolkit, PresenceLab and SendTrail open from their plugin cards. Mutual Scanner is removed. All preview data is synthetic.

The device-spoofer experiment is excluded. No account or authentication frames are modified by this release.
