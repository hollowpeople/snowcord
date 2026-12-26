//! Shared autocomplete policy. No I/O or guest callbacks run in the native builder.
use std::collections::HashSet;

pub fn custom_id(text: &str) -> Option<u64> {
    let text = text.trim();
    let rest = text.strip_prefix("<:").or_else(|| text.strip_prefix("<a:"))?.strip_suffix('>')?;
    let (name, id) = rest.rsplit_once(':')?;
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') || !id.bytes().all(|c| c.is_ascii_digit()) { return None }
    id.parse().ok().filter(|id| *id != 0)
}

pub fn identity(text: &str) -> String {
    custom_id(text).map(|id| format!("custom:{id}")).unwrap_or_else(|| format!("text:{}", text.trim()))
}

pub fn aliases(text: &str) -> Vec<(String, String)> {
    let mut names = HashSet::new();
    text.lines().filter_map(|line| {
        let (name, insert) = line.split_once('=')?;
        let name = name.trim().trim_matches(':').to_lowercase();
        let insert = insert.trim();
        if !(2..=32).contains(&name.len()) || !name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') || insert.is_empty() || insert.len() > 2048 || !names.insert(name.clone()) { return None }
        Some((name, insert.into()))
    }).take(500).collect()
}

#[derive(Debug, PartialEq, Eq)]
pub enum Pick { Alias(usize), Native(usize) }

/// Restrictive registrations intersect, and aliases cannot bypass them.
pub fn plan(query: &str, aliases: &[(String, String)], native: &[String], filters: &[Vec<u64>], limit: usize) -> Vec<Pick> {
    let query = query.trim().trim_matches(':').to_lowercase();
    if query.is_empty() || limit == 0 { return Vec::new() }
    let allowed = |text: &str| custom_id(text).is_none_or(|id| filters.iter().all(|ids| ids.binary_search(&id).is_ok()));
    let mut matches: Vec<_> = aliases.iter().enumerate().filter(|(_, (name, insert))| name.starts_with(&query) && allowed(insert)).collect();
    matches.sort_by_key(|(_, (name, _))| name != &query);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (index, (_, insert)) in matches {
        if !seen.insert(identity(insert)) { continue }
        // Reuse a native item so its emoji artwork and pick behavior are preserved.
        out.push(native.iter().position(|text| identity(text) == identity(insert)).map(Pick::Native).unwrap_or(Pick::Alias(index)));
        if out.len() == limit { return out }
    }
    for (index, text) in native.iter().enumerate() {
        if allowed(text) && seen.insert(identity(text)) { out.push(Pick::Native(index)); }
        if out.len() == limit { break }
    }
    out
}

#[test]
fn policy_and_ranking() {
    let aliases = aliases("  :Party: = <:party:42>\nparrot=🦜\nparty_two=<a:renamed:42>\np=invalid\nparty=duplicate");
    assert_eq!(aliases.len(), 3);
    let native = vec!["🌟".into(), "<:party:42>".into(), "<a:other:43>".into()];
    assert_eq!(plan("party", &aliases, &native, &[], 20), [Pick::Native(1), Pick::Native(0), Pick::Native(2)]);
    assert_eq!(plan("par", &aliases, &native, &[vec![]], 20), [Pick::Alias(1), Pick::Native(0)]);
    assert_eq!(plan("par", &aliases, &native, &[vec![42]], 20), [Pick::Native(1), Pick::Alias(1), Pick::Native(0)]);
    assert_eq!(plan("par", &aliases, &native, &[vec![42], vec![43]], 20), [Pick::Alias(1), Pick::Native(0)]);
    assert_eq!(plan("party", &aliases, &native, &[], 1), [Pick::Native(1)]);
    assert_eq!(custom_id("<a:party:42> "), Some(42));
    assert_eq!(custom_id("prefix <:party:42>"), None);
    assert_eq!(custom_id("<:party:0>"), None);
    assert_eq!(plan("x", &[], &["unrecognized native format".into()], &[vec![]], 20), [Pick::Native(0)]);
    assert!(plan("party", &aliases, &native, &[], 0).is_empty());
}
