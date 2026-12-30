// Copyright (c) 2026 Larpcord contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust port of the Name Changer section in NameTab.tsx and names.ts:
// https://github.com/aquaxs1/Larpcord/tree/32d99d212b20fc16d6efe28395cb58665452824f/core/src/plugins/larpName
// Only derive a view for drawing. Never change the account or member record.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Names<'a> {
    pub username: &'a str,
    pub display_name: Option<&'a str>,
    pub nickname: Option<&'a str>,
}

#[derive(Clone, Copy, Default)]
pub struct NameChanger<'a> {
    username: Option<&'a str>,
    display_name: Option<&'a str>,
    override_nicknames: bool,
}

impl<'a> NameChanger<'a> {
    /// NameTab limits both fields to 32 UTF-16 units before removing one @.
    pub fn from_fields(username: &'a str, display_name: &'a str, override_nicknames: bool) -> Option<Self> {
        if [username, display_name].iter().any(|s| s.encode_utf16().count() > 32 || s.chars().any(char::is_control)) {
            return None;
        }
        let username = username.strip_prefix('@').unwrap_or(username);
        Some(Self {
            username: (!username.is_empty()).then_some(username),
            display_name: (!display_name.is_empty()).then_some(display_name),
            override_nicknames,
        })
    }

    /// The small username line is independent of the display name and guild nickname.
    pub fn handle(self) -> Option<&'a str> {
        self.username.filter(|s| !s.trim().is_empty())
    }

    /// Phoenix has one primary label. Prefer the configured display name,
    /// then the local handle, even if Discord has a saved global name.
    pub fn label(self, has_nickname: bool) -> Option<&'a str> {
        if has_nickname && !self.override_nicknames { return None }
        self.display_name.filter(|s| !s.trim().is_empty())
            .or(self.handle())
    }

    pub fn view(self, current: Option<u64>, user: u64, real: Names<'a>) -> Names<'a> {
        if current != Some(user) || user == 0 || (self.username.is_none() && self.display_name.is_none()) {
            return real;
        }
        Names {
            username: self.username.unwrap_or(real.username),
            display_name: self.display_name.or(real.display_name),
            nickname: if self.override_nicknames { None } else { real.nickname },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL: Names<'static> = Names { username: "original", display_name: Some("Alice"), nickname: Some("Al") };

    #[test]
    fn self_only_without_mutating_the_source() {
        let names = NameChanger::from_fields("@winter", "Winter", true).unwrap();
        let original = REAL;
        assert_eq!(names.view(Some(7), 7, original), Names { username: "winter", display_name: Some("Winter"), nickname: None });
        assert_eq!(original, REAL);
        assert_eq!(names.view(Some(8), 7, original), REAL);
        assert_eq!(names.view(None, 7, original), REAL);
    }

    #[test]
    fn independent_fields_and_reset() {
        let show = |u, d, n| NameChanger::from_fields(u, d, n).unwrap().view(Some(7), 7, REAL);
        assert_eq!(show("@@alias", "", false), Names { username: "@alias", ..REAL });
        assert_eq!(show("", "Only display", true), Names { display_name: Some("Only display"), nickname: None, ..REAL });
        assert_eq!(show("@", "", true), REAL);
        assert_eq!(show("", "", true), REAL);
    }

    #[test]
    fn local_handle_and_nickname_precedence() {
        let handle = NameChanger::from_fields("@winter", "", false).unwrap();
        assert_eq!(handle.label(false), Some("winter"));
        assert_eq!(handle.label(true), None);
        let replace = NameChanger::from_fields("@winter", "", true).unwrap();
        assert_eq!(replace.label(true), Some("winter"));
        assert_eq!(NameChanger::from_fields("@winter", "Winter", true).unwrap().label(true), Some("Winter"));
        assert_eq!(NameChanger::from_fields("@winter", "  ", false).unwrap().label(false), Some("winter"));
        assert_eq!(NameChanger::default().label(false), None);
        assert!(NameChanger::from_fields("fake\nname", "", true).is_none());
    }

    #[test]
    fn original_field_limits() {
        assert!(NameChanger::from_fields(&"a".repeat(32), &"😀".repeat(16), false).is_some());
        assert!(NameChanger::from_fields(&"a".repeat(33), "", false).is_none());
        assert!(NameChanger::from_fields("", &"😀".repeat(17), false).is_none());
    }
}
