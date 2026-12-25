// Names and image paths from Illegalcord's sekaiStickers/characters.json.ts.
// Copyright (c) 2024 Vendicated and contributors, GPL-3.0-or-later.
pub fn search(query: &str) -> impl Iterator<Item = (&'static str, String)> + use<> {
    let query = query.trim().to_lowercase();
    include_str!("sekai.tsv").lines().filter_map(move |line| {
        let (name, rest) = line.split_once('\t')?;
        let (character, path) = rest.split_once('\t')?;
        (name.to_lowercase().contains(&query) || character.to_lowercase().contains(&query))
            .then(|| (name, format!("https://st.ayaka.one/img/{path}")))
    })
}

#[test]
fn sticker_search() {
    assert_eq!(search("").count(), 359);
    assert_eq!(search(" AIRI 01 ").next(), Some(("Airi 01", "https://st.ayaka.one/img/airi/Airi_01.png".into())));
    assert!(search("no such character").next().is_none());
}
