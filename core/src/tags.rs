//! Priority and permission groups used by MoreUserTags.

pub const TAGS: &[(&str, &str, u64)] = &[
    ("WEBHOOK", "Webhook", 0), ("OWNER", "Owner", 0), ("ADMINISTRATOR", "Admin", 1 << 3),
    ("MODERATOR_STAFF", "Staff", (1 << 5) | (1 << 4) | (1 << 28)),
    ("MODERATOR", "Mod", (1 << 13) | (1 << 1) | (1 << 2)),
    ("VOICE_MODERATOR", "VC Mod", (1 << 24) | (1 << 22) | (1 << 23)),
    ("CHAT_MODERATOR", "Chat Mod", 1 << 40),
];

pub fn choose(owner: bool, webhook: bool, permissions: u64, enabled: impl Fn(usize) -> bool) -> Option<usize> {
    if owner && !enabled(1) { return None }
    TAGS.iter().enumerate().find_map(|(i, (_, _, mask))| {
        let matches = match i { 0 => webhook, 1 => owner, _ => permissions & mask != 0 };
        (matches && enabled(i)).then_some(i)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_and_visibility() {
        assert_eq!(choose(false, true, u64::MAX, |_| true), Some(0));
        assert_eq!(choose(true, false, u64::MAX, |_| true), Some(1));
        assert_eq!(choose(true, false, u64::MAX, |i| i != 1), None);
        assert_eq!(choose(false, false, (1 << 3) | (1 << 13), |i| i != 2), Some(4));
        assert_eq!(choose(false, false, 1 << 24, |_| true), Some(5));
        assert_eq!(choose(false, false, 1 << 40, |_| true), Some(6));
        assert_eq!(choose(false, false, 0, |_| true), None);
    }
}
