# Message Logger

Enable **MessageLogger** in **Snowcord Settings → Plugins**. The plugin starts switched off.

While a channel is open, eligible messages stay in chat when deleted. They get a red
background, red text and a **Deleted** label. With edit logging on, up to four earlier
text versions appear above the message. Bot, self, user, channel and server exclusions
remain available in the settings.

The plugin hooks single and bulk deletions in the local client. A retained message uses
its original row and attachment data, so Discord can still display images from its
cache or a working attachment URL. Expired or uncached images may disappear. Removal
of an attachment from a message that remains posted is outside this behavior.

Retention covers messages the plugin observed in the open channel, including rows
drawn from history. It runs with one active account, remembers up to 200 recent
messages and retains up to 200 deleted rows. Updating the plugin's settings releases
its retained rows. The plugin stores its markers and edit history in memory, and
uses Discord's existing message and image cache for the retained rows.

Local tests use synthetic messages and attachments. Live Discord rendering and
image availability after deletion still need verification.

The upstream behavior and defaults were reviewed from Illegalcord's MessageLogger at
`fdbddb4bb6c852c8c708fe2743c1e09ae144875b`, derived from Vencord under GPL-3.0-or-later.
Original attribution is retained in the port.
conciers is credited for the original Legalcord Phoenix plugin work and ports this fork builds on. Upstream Vencord, Equicord, Illegalcord and Sunbird authors retain their original attribution.
