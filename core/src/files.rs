//! Attachment names, labels and text handling without Discord or file access.

pub const MAX_TEXT: usize = 1 << 20;

pub fn discord_download(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let Some((host, path)) = rest.split_once('/') else { return false };
    ["cdn.discordapp.com", "media.discordapp.net"].contains(&host) && !path.is_empty() && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub fn safe_name(name: &str) -> String {
    let name: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect();
    let name = name.trim_matches(' ').trim_end_matches('.');
    let name = if name.starts_with("..") { name.trim_start_matches('.') } else { name };
    if name.is_empty() { return "attachment".into() }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || ["COM", "LPT"].iter().any(|prefix| stem.strip_prefix(prefix).is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9')));
    crate::text::clip(&if reserved { format!("_{name}") } else { name.to_owned() }, 180)
}

pub fn unique_names(names: &[String]) -> Vec<String> {
    let mut used = std::collections::HashSet::new();
    names.iter().map(|name| {
        let name = safe_name(name);
        let (base, ext) = name.rsplit_once('.').filter(|(base, _)| !base.is_empty()).map(|(a, b)| (a, format!(".{b}"))).unwrap_or((&name, String::new()));
        let mut next = name.clone();
        let mut i = 1;
        while !used.insert(next.to_lowercase()) { next = format!("{base}_{i}{ext}"); i += 1; }
        next
    }).collect()
}

pub fn media_file(name: &str, mime: &str) -> bool {
    let mime = mime.to_ascii_lowercase();
    if ["image/", "video/", "audio/"].iter().any(|prefix| mime.starts_with(prefix)) { return true }
    if !mime.is_empty() && mime != "application/octet-stream" { return false }
    let name = name.to_ascii_lowercase();
    ["png", "jpg", "jpeg", "gif", "webp", "avif", "mp4", "webm", "mov", "mp3", "m4a", "wav", "ogg", "flac"].iter().any(|ext| name.ends_with(&format!(".{ext}")))
}

pub fn text_file(name: &str, mime: &str) -> bool {
    let mime = mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    if mime.starts_with("text/") || mime.ends_with("+json") || mime.ends_with("+xml") || ["application/json", "application/xml", "application/javascript", "application/toml", "application/yaml", "application/sql", "application/x-sh"].contains(&mime.as_str()) { return true }
    let name = name.to_ascii_lowercase();
    ["txt", "log", "md", "rs", "ini", "cfg", "csv", "json", "xml", "js", "ts", "tsx", "py", "c", "cpp", "h", "cs", "java", "kt", "sh", "ps1", "toml", "yaml", "yml"].iter().any(|ext| name.ends_with(&format!(".{ext}")))
}

pub fn copy_text(bytes: &[u8]) -> Result<&str, &'static str> {
    if bytes.len() > MAX_TEXT { return Err("File too large to copy (maximum 1 MiB)") }
    let text = std::str::from_utf8(bytes).map_err(|_| "That file isn't UTF-8 text")?;
    if text.contains('\0') { return Err("That file contains binary data") }
    Ok(text.strip_prefix('\u{feff}').unwrap_or(text))
}

pub fn image_title(url: &str, full: bool) -> Option<String> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let (_, path) = rest.split_once('/')?;
    let host = crate::reading::host(url)?;
    let gif = ["tenor.com", "giphy.com", "imgur.com"].iter().any(|base| host == *base || host.ends_with(&format!(".{base}")));
    let path = path.split(['?', '#']).next()?;
    let name = path.rsplit('/').next()?;
    if !gif && !["png", "jpg", "jpeg", "gif", "webp", "avif"].iter().any(|ext| name.to_ascii_lowercase().ends_with(&format!(".{ext}"))) { return None }
    Some(if gif || full { url.to_owned() } else { name.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_hosts() {
        assert!(discord_download("https://cdn.discordapp.com/attachments/1/a.txt?ex=2"));
        assert!(discord_download("https://media.discordapp.net/attachments/1/a.png"));
        for url in ["http://cdn.discordapp.com/a", "https://cdn.discordapp.com.evil.test/a", "https://evil@cdn.discordapp.com/a", "https://cdn.discordapp.com/\nx", "https://example.com/a"] { assert!(!discord_download(url), "{url}"); }
    }

    #[test]
    fn portable_unique_names() {
        let names = ["Cat.png", "cat.PNG", "Cat_1.PNG", "../bad.png", "CON.txt", "..."].map(str::to_owned);
        assert_eq!(unique_names(&names), ["Cat.png", "cat_1.PNG", "Cat_1_1.PNG", "_bad.png", "_CON.txt", "attachment"]);
        assert_eq!(safe_name(".env"), ".env");
    }

    #[test]
    fn text_validation() {
        assert!(media_file("PHOTO.PNG", ""));
        assert!(media_file("voice.ogg", "application/octet-stream"));
        assert!(!media_file("report.doc", ""));
        assert!(!media_file("fake.png", "application/msword"));
        assert!(text_file("NOTES.TXT", "application/octet-stream"));
        assert!(text_file("data", "application/problem+json"));
        assert!(!text_file("picture.png", "image/png"));
        assert!(!text_file("binary", "application/not-json-at-all"));
        assert_eq!(copy_text(b"\xef\xbb\xbfnotes").unwrap(), "notes");
        assert!(copy_text(b"a\0b").is_err());
        assert!(copy_text(&[255]).is_err());
        assert!(copy_text(&vec![b'a'; MAX_TEXT + 1]).is_err());
    }

    #[test]
    fn image_labels() {
        assert_eq!(image_title("https://cdn.example/cat.PNG?width=20", false).as_deref(), Some("cat.PNG"));
        assert_eq!(image_title("https://tenor.com/view/cat-123", false).as_deref(), Some("https://tenor.com/view/cat-123"));
        assert_eq!(image_title("https://example.com/a.webp", true).as_deref(), Some("https://example.com/a.webp"));
        assert_eq!(image_title("https://eviltenor.com/view/x", false), None);
        assert_eq!(image_title("https://example.com/a.mp4", false), None);
    }
}
