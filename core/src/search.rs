//! Illegalcord's extra search filters, for the Phoenix search command.

pub fn query(input: &str) -> Result<String, String> {
    let mut words = input.split_whitespace();
    let mut content = Vec::new();
    let mut params = Vec::new();
    while let Some(word) = words.next() {
        let Some((name, value)) = word.split_once(':') else { content.push(word); continue };
        let (key, kind) = match name.to_ascii_lowercase().as_str() {
            "includensfw" => ("include_nsfw", 0),
            "mentioneveryone" => ("mention_everyone", 0),
            "repliedtomessageid" => ("replied_to_message_id", 1),
            "repliedtouserid" => ("replied_to_user_id", 1),
            "mentionsroleid" => ("mentions_role_id", 1),
            "commandid" => ("command_id", 1),
            "embedtype" => ("embed_type", 2),
            "embedprovider" => ("embed_provider", 2),
            "commandname" => ("command_name", 2),
            "slop" => ("slop", 3),
            _ => { content.push(word); continue }
        };
        let value = if value.is_empty() { words.next().unwrap_or("") } else { value };
        let valid = match kind {
            0 => value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false"),
            1 => (17..=20).contains(&value.len()) && value.bytes().all(|c| c.is_ascii_digit()),
            2 => !value.is_empty(),
            _ => !value.is_empty() && value.bytes().all(|c| c.is_ascii_digit()) && value.parse::<u8>().is_ok_and(|n| n <= 100),
        };
        if !valid { return Err(format!("Invalid value for {name}")) }
        let value = if kind == 0 { value.to_ascii_lowercase() } else { value.to_owned() };
        params.push(format!("{key}={}", crate::text::encode(&value)));
    }
    if !content.is_empty() { params.push(format!("content={}", crate::text::encode(&content.join(" ")))); }
    if params.is_empty() { return Err("Give search words or an extra filter".to_owned()) }
    Ok(params.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_and_content() {
        let id = "123456789012345678";
        assert_eq!(query(&format!("hello & world includeNsfw: TRUE mentionEveryone:false repliedToMessageId:{id} repliedToUserId:{id} mentionsRoleId:{id} commandId:{id} embedType:image embedProvider:YouTube commandName:ping slop:100")).unwrap(),
            format!("include_nsfw=true&mention_everyone=false&replied_to_message_id={id}&replied_to_user_id={id}&mentions_role_id={id}&command_id={id}&embed_type=image&embed_provider=YouTube&command_name=ping&slop=100&content=hello%20%26%20world"));
        assert_eq!(query("EMBEDPROVIDER:x&y").unwrap(), "embed_provider=x%26y");
        assert_eq!(query("https://example.com").unwrap(), "content=https%3A%2F%2Fexample.com");
    }

    #[test]
    fn invalid_filters() {
        for input in ["", "slop:101", "slop:-1", "slop:2.5", "includeNsfw:yes", "commandId:12", "embedType:", "mentionsRoleId:12345678901234567x"] {
            assert!(query(input).is_err(), "{input}");
        }
    }
}
