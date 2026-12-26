//! Who may see a channel, worked out as Discord does.

const ADMINISTRATOR: u64 = 1 << 3;
const VIEW_CHANNEL: u64 = 1 << 10;

/// What a channel changes for a role or a person.
#[derive(Clone)]
pub struct Overwrite {
    pub id: u64,
    pub allow: u64,
    pub deny: u64,
}

/// Whether a member with `mine` of the server's `roles` (each an id and its permissions) sees a
/// channel with `overwrites`.
pub fn sees(guild: u64, me: u64, mine: &[u64], roles: &[(u64, u64)], overwrites: &[Overwrite]) -> bool {
    permissions(guild, me, mine, roles, overwrites) & VIEW_CHANNEL != 0
}

pub fn permissions(guild: u64, me: u64, mine: &[u64], roles: &[(u64, u64)], overwrites: &[Overwrite]) -> u64 {
    // Everyone has the role with the server's own id.
    let has = |role: u64| role == guild || mine.contains(&role);
    let base = roles.iter().filter(|(role, _)| has(*role)).fold(0, |all, (_, bits)| all | bits);
    if base & ADMINISTRATOR != 0 {
        return u64::MAX;
    }
    let change = |bits: u64, of: &dyn Fn(u64) -> bool| {
        let (allow, deny) = overwrites.iter().filter(|over| of(over.id)).fold((0, 0), |(allow, deny), over| (allow | over.allow, deny | over.deny));
        bits & !deny | allow
    };
    let bits = change(base, &|id| id == guild);
    let bits = change(bits, &|id| id != guild && mine.contains(&id));
    change(bits, &|id| id == me)
}

/// The roles, by id, and people a channel with `overwrites` lets in by name.
pub fn lets_in(overwrites: &[Overwrite]) -> Vec<u64> {
    overwrites.iter().filter(|over| over.allow & VIEW_CHANNEL != 0).map(|over| over.id).collect()
}

/// Names follow discord-api-types PermissionFlagsBits. Preserve unknown future bits.
pub fn permission_names(bits: u64) -> Vec<String> {
    const NAMES: &[&str] = &[
        "Create Invite", "Kick Members", "Ban Members", "Administrator", "Manage Channels",
        "Manage Server", "Add Reactions", "View Audit Log", "Priority Speaker", "Stream",
        "View Channel", "Send Messages", "Send TTS Messages", "Manage Messages", "Embed Links",
        "Attach Files", "Read Message History", "Mention Everyone", "Use External Emojis",
        "View Server Insights", "Connect", "Speak", "Mute Members", "Deafen Members", "Move Members",
        "Use Voice Activity", "Change Nickname", "Manage Nicknames", "Manage Roles", "Manage Webhooks",
        "Manage Server Expressions", "Use Application Commands", "Request to Speak", "Manage Events",
        "Manage Threads", "Create Public Threads", "Create Private Threads", "Use External Stickers",
        "Send Messages in Threads", "Use Activities", "Moderate Members", "View Monetization Analytics",
        "Use Soundboard", "Create Server Expressions", "Create Events", "Use External Sounds", "Send Voice Messages",
    ];
    let mut names = Vec::new();
    for bit in 0..64 {
        if bits & (1u64 << bit) == 0 { continue }
        let name = match bit {
            49 => "Send Polls",
            50 => "Use External Apps",
            51 => "Pin Messages",
            52 => "Bypass Slowmode",
            _ => NAMES.get(bit).copied().unwrap_or(""),
        };
        names.push(if name.is_empty() { format!("Permission bit {bit}") } else { name.to_owned() });
    }
    if names.is_empty() { names.push("None".into()); }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_names_keep_high_bits() {
        assert_eq!(permission_names(0), ["None"]);
        assert_eq!(permission_names((1 << 10) | (1 << 51) | (1 << 63)), ["View Channel", "Pin Messages", "Permission bit 63"]);
    }

    #[test]
    fn moderator_permissions_follow_overwrites() {
        let roles = [(1, 1 << 10), (2, 1 << 13), (3, 1 << 3)];
        let overrides = [Overwrite { id: 2, allow: 1 << 24, deny: 1 << 13 }, Overwrite { id: 9, allow: 1 << 40, deny: 1 << 24 }];
        assert_eq!(permissions(1, 9, &[2], &roles, &overrides), (1 << 10) | (1 << 40));
        assert_eq!(permissions(1, 9, &[3], &roles, &overrides), u64::MAX);
    }

    #[test]
    fn follows_discords_order() {
        let over = |id, allow, deny| Overwrite { id, allow, deny };
        let roles = [(1, VIEW_CHANNEL), (2, 0), (3, ADMINISTRATOR)];
        assert!(sees(1, 9, &[], &roles, &[]));
        let locked = [over(1, 0, VIEW_CHANNEL)];
        assert!(!sees(1, 9, &[2], &roles, &locked));
        assert!(sees(1, 9, &[3], &roles, &locked));
        // One role letting in wins over another keeping out, and a person's own wins over both.
        let mixed = [over(1, 0, VIEW_CHANNEL), over(2, VIEW_CHANNEL, 0), over(4, 0, VIEW_CHANNEL)];
        assert!(sees(1, 9, &[2, 4], &roles, &mixed));
        assert_eq!(lets_in(&mixed), [2]);
        let own = [over(2, VIEW_CHANNEL, 0), over(9, 0, VIEW_CHANNEL)];
        assert!(!sees(1, 9, &[2], &roles, &own));
        assert!(!sees(1, 9, &[], &[(1, 0)], &[]));
    }
}
