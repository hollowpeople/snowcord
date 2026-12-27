# Message Logger

MessageLogger is bundled but starts off. Enable it in Snowcord's Plugins page, then use
`/message-logs` to view, copy or clear this session's edit and deletion history.

It observes text messages received while their channel is open and the plugin is enabled.
It supports individual and bulk deletions, edit tracking, bot/self/user/channel/server
exclusions and a clear-log control. It retains at most 200 message snapshots and 200
changes, with at most 4000 characters per text version. Changing its options clears the log.
No messages are sent, no history is fetched, and no log is written to disk.

## Unsupported behavior and why

- **Inline restoration is not supported.** This port records gateway events in its own
  session-log page. It does not intercept Phoenix's deletion handling or implement the
  native chat-store and message-rendering integration needed to keep deleted messages
  visible in chat. The original web plugin's JavaScript/React patches cannot run in Phoenix.
  A future native implementation would need separate compatibility work and testing.
- **Attachments are not supported.** This port retains text and basic message identifiers
  only. It has no attachment metadata/file cache or media download handling, so images,
  videos, files and removed attachments cannot be restored. An old attachment URL alone
  would not guarantee that its content remained available after deletion.
- **Messages it did not observe cannot be recovered.** The log has no earlier copy for a
  message deleted before the plugin was enabled, while another channel was open, or after
  its snapshot was evicted. Restarting/disabling the plugin loses the session log.
- **Visual diffs, disk persistence, ghost-ping alerts and category-inherited exclusions
  are not included.** The supported view is plain before/after text, and channel exclusion
  uses exact channel IDs. These controls are not full upstream MessageLogger parity.

The upstream behavior and defaults were reviewed from Illegalcord's MessageLogger at
`fdbddb4bb6c852c8c708fe2743c1e09ae144875b`, derived from Vencord under GPL-3.0-or-later.
Original attribution is retained in the port. Tests use fabricated messages and local
mock hosts; no live Discord account was used to validate this implementation.

conciers is credited for the original Legalcord Phoenix plugin work and ports this fork builds on. Upstream Vencord, Equicord, Illegalcord and Sunbird authors retain their original attribution.
