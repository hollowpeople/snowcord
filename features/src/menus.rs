//! Rows in the menus of messages, people, channels and servers.

use command_core::{quote, reading, secure::{self, Key}, text as words};

use crate::{
    catalog::F,
    live, marks, more, net,
    http::Method as WebMethod,
    pages::{self, Act, Item},
    send,
    state::{self, go, id, later, list, me, note, short, shown, text, with, word},
    sunbird::plugin::{
        discord::Method,
        discord_write::WriteMethod,
        entities::{AttachmentFlags, Message},
        files::{FileError, new_folder, save_as},
        host,
        json::Value,
        rewrite,
        stores::find_message,
        ui::{self, Choice, Gesture, MenuTarget},
    },
};


/// Whether a message's row has anything to do.
pub fn shows(feature: F, message: &Message) -> bool {
    let mine = message.author().and_then(|author| author.id()) == Some(me());
    let content = message.content().unwrap_or_default();
    match feature {
        #[cfg(any(plugin = "SilentDelete", plugin = "SilentEdit"))]
        F::SilentDelete | F::SilentEdit => mine,
        #[cfg(any(plugin = "RepeatMessages", plugin = "ReplaceGoogleSearch", plugin = "Quoter"))]
        F::RepeatMessages | F::ReplaceGoogleSearch | F::Quoter => !content.is_empty(),
        #[cfg(any(plugin = "CopyEmojiMarkdown", plugin = "ExpressionManager"))]
        F::CopyEmojiMarkdown | F::ExpressionManager => !reading::emojis(&content).is_empty(),
        #[cfg(plugin = "FixImagesQuality")]
        F::FixImagesQuality => !original_images(message).is_empty(),
        #[cfg(plugin = "ValidReply")]
        F::ValidReply => message.reply_to().is_some() && message.json().get("message_reference").and_then(|r| id(&r, "type")).unwrap_or(0) == 0,
        #[cfg(plugin = "DecodeBase64")]
        F::DecodeBase64 => !reading::decoded(&content).is_empty(),
        #[cfg(plugin = "DownloadAllAttachments")]
        F::DownloadAllAttachments => !message.attachments().is_empty(),
        #[cfg(plugin = "DirectFileDownload")]
        F::DirectFileDownload => message.attachments().iter().any(|file| file.url().is_some_and(|url| command_core::files::discord_download(&url))),
        #[cfg(plugin = "CopyFileContents")]
        F::CopyFileContents => readable(message).is_some(),
        #[cfg(plugin = "ZipPreview")]
        F::ZipPreview => zipped(message).is_some(),
        #[cfg(plugin = "RevealAllSpoilers")]
        F::RevealAllSpoilers => content.contains("||") || message.attachments().iter().any(|file| file.flags().contains(AttachmentFlags::IS_SPOILER)),
        #[cfg(plugin = "ShowMessageEmbeds")]
        F::ShowMessageEmbeds => !reading::urls(&content).is_empty() && message.embeds().is_empty(),
        #[cfg(plugin = "SongLink")]
        F::SongLink => song(&content).is_some(),
        #[cfg(plugin = "OpenInApp")]
        F::OpenInApp => crate::extra::app_link(&content).is_some(),
        #[cfg(plugin = "WhoReacted")]
        F::WhoReacted => !list(&message.json(), "reactions").is_empty(),
        #[cfg(plugin = "OpenInMpv")]
        F::OpenInMpv => crate::apps::video(message).is_some(),
        #[cfg(plugin = "FileUpload")]
        F::FileUpload => !message.attachments().is_empty(),
        #[cfg(plugin = "VoiceMessageTranscriber")]
        F::VoiceMessageTranscriber => crate::apps::recording(message).is_some(),
        #[cfg(plugin = "StickerBlocker")]
        F::StickerBlocker => !message.sticker_items().is_empty(),
        #[cfg(plugin = "ReactionTimestamps")]
        F::ReactionTimestamps => message.id().is_some_and(|id| with(|state| state.reactions.iter().any(|reaction| reaction.message == id))),
        _ => true,
    }
}

pub fn menu_shows(feature: F, target: MenuTarget, id: u64) -> bool {
    match feature {
        #[cfg(plugin = "CancelFriendRequest")]
        F::CancelFriendRequest => with(|state| state.ties.get(&id).is_some_and(|tie| tie.kind == 4)),
        #[cfg(plugin = "CopyStatusUrls")]
        F::CopyStatusUrls => with(|state| state.status_links.contains_key(&id)),
        #[cfg(plugin = "VoiceChatUtilities")]
        F::VoiceChatUtilities => with(|state| state.voices.values().any(|voice| voice.channel == id && voice.guild.is_some())),
        #[cfg(plugin = "LastActive")]
        F::LastActive => target != MenuTarget::User || ui::current_place().channel.is_some(),
        _ => true,
    }
}

fn text_files(message: &Message) -> Vec<Value> {
    list(&message.json(), "attachments").into_iter().filter(|file| {
        word(file, "url").is_some() && command_core::files::text_file(&word(file, "filename").unwrap_or_default(), &word(file, "content_type").unwrap_or_default())
    }).collect()
}

fn readable(message: &Message) -> Option<(String, String)> {
    let file = text_files(message).into_iter().next()?;
    Some((word(&file, "filename").unwrap_or_else(|| "attachment".into()), word(&file, "url")?))
}

async fn choose_attachment(title: &str, files: Vec<Value>) -> Result<Option<Value>, String> {
    if files.is_empty() { return Err("There are no matching attachments".into()) }
    let selected = if files.len() == 1 { Some(0) } else {
        pick(title, files.iter().map(|file| word(file, "filename").unwrap_or_else(|| "attachment".into())).collect()).await
    };
    Ok(selected.and_then(|index| files.into_iter().nth(index)))
}

fn zipped(message: &Message) -> Option<(String, String)> {
    message.attachments().into_iter().find_map(|file| {
        let name = file.filename()?;
        if name.to_ascii_lowercase().ends_with(".zip") { Some((name, file.url()?)) } else { None }
    })
}

fn song(content: &str) -> Option<&str> {
    const SITES: &[&str] = &["open.spotify.com", "music.apple.com", "music.youtube.com", "tidal.com", "deezer.com", "soundcloud.com", "music.amazon.com", "pandora.com"];
    reading::urls(content).into_iter().find(|url| reading::host(url).is_some_and(|host| SITES.iter().any(|site| host == *site || host.ends_with(&format!(".{site}")))))
}

pub type Done = Result<(), String>;

fn failed(why: FileError) -> String {
    match why {
        FileError::NotOnThisPlatform => "Files can't be saved here".to_owned(),
        FileError::InvalidName => "That name can't be used for a file".to_owned(),
        FileError::AlreadyExists => "There already is a file with that name".to_owned(),
        FileError::Disk | FileError::Dialog => "The file couldn't be saved".to_owned(),
    }
}

async fn save(name: &str, bytes: &[u8]) -> Done {
    let Some(file) = save_as(name.to_owned()).await.map_err(failed)? else { return Ok(()) };
    for chunk in bytes.chunks(1 << 20) {
        file.write(chunk.to_vec()).await.map_err(failed)?;
    }
    ui::toast(&format!("Saved {}", file.name()));
    Ok(())
}

/// Asks before something that can't be taken back.
pub async fn sure(title: &str, about: &str, yes: &str) -> bool {
    let choice = |label: &str, danger| Choice { label: label.to_owned(), icon: None, danger };
    ui::choose(Some(title.to_owned()), Some(about.to_owned()), vec![choice(yes, true), choice("Cancel", false)]).await == Some(0)
}

async fn pick(title: &str, names: Vec<String>) -> Option<usize> {
    let rows = names.into_iter().map(|label| Choice { label, icon: None, danger: false }).collect();
    ui::choose(Some(title.to_owned()), None, rows).await.map(|at| at as usize)
}

fn original_images(message: &Message) -> Vec<(String, String)> {
    message.attachments().iter().filter_map(|file| {
        if !file.content_type()?.starts_with("image/") || file.flags().contains(AttachmentFlags::IS_SPOILER) {
            return None;
        }
        let url = file.url()?;
        let path = url.strip_prefix("https://cdn.discordapp.com/attachments/")?;
        if path.is_empty() || path.chars().any(|c| c.is_whitespace() || c.is_control()) { return None }
        Some((file.filename()?, url))
    }).collect()
}

pub async fn message(feature: F, child: Option<u32>, message: &Message) -> Done {
    let (Some(at), Some(channel)) = (message.id(), message.channel()) else { return Err("That message can't be read".to_owned()) };
    let content = message.content().unwrap_or_default();
    let author = message.author().and_then(|author| author.id()).unwrap_or(0);
    let guild = message.guild().or_else(|| ui::current_place().guild);
    let path = format!("/channels/{channel}/messages/{at}");
    match feature {
        #[cfg(plugin = "NormalizeMessageLinks")]
        F::NormalizeMessageLinks => {
            let place = ui::current_place();
            let guild = message.guild().or_else(|| (place.channel == Some(channel)).then_some(place.guild).flatten());
            let guild = guild.map_or_else(|| "@me".to_owned(), |id| id.to_string());
            ui::copy(&format!("https://discord.com/channels/{guild}/{channel}/{at}"));
            ui::toast("Copied message link");
        }
        #[cfg(plugin = "RepeatMessages")]
        F::RepeatMessages => send::say(channel, &content).await?,
        #[cfg(plugin = "HideMessages")]
        F::HideMessages => {
            let guild = guild.map(|guild| format!(",\"guild_id\":\"{guild}\"")).unwrap_or_default();
            rewrite::enqueue("MESSAGE_DELETE", &format!("{{\"id\":\"{at}\",\"channel_id\":\"{channel}\"{guild}}}")).map_err(|_| "Discord kept the message")?;
        }
        #[cfg(plugin = "SilentDelete")]
        F::SilentDelete => {
            let placeholder = text(F::SilentDelete, "placeholder");
            if !placeholder.is_empty() {
                send::amend(channel, at, &placeholder).await?;
                host::sleep(300).await;
            }
            net::write(WriteMethod::Delete, path, None).await?;
        }
        #[cfg(plugin = "SilentEdit")]
        F::SilentEdit => pages::open("Silent Edit", vec![
            Item::Line("Enter sends this as a new message and deletes the old one.".to_owned()),
            Item::Type { initial: content, hint: "Your message", act: Act::Edit { channel, id: at } },
        ]),
        #[cfg(plugin = "FixImagesQuality")]
        F::FixImagesQuality => {
            let images = original_images(message);
            let chosen = if images.len() == 1 { Some(0) } else {
                pick("Open Original Image", images.iter().map(|(name, _)| name.clone()).collect()).await
            };
            if let Some((_, url)) = chosen.and_then(|at| images.get(at)) {
                ui::open_url(url).map_err(|_| "The original image couldn't be opened")?;
            }
        }
        #[cfg(plugin = "ValidReply")]
        F::ValidReply => {
            let target = message.reply_to().ok_or("This isn't a reply")?;
            let channel = message.json().get("message_reference").and_then(|r| id(&r, "channel_id")).unwrap_or(channel);
            let near = net::read(&format!("/channels/{channel}/messages?limit=1&around={target}")).await?;
            if !near.items().iter().any(|message| id(message, "id") == Some(target)) {
                return Err("The original message isn't available".into());
            }
            go(guild, channel, Some(target));
        }
        #[cfg(plugin = "FindReply")]
        F::FindReply => {
            let after = net::read(&format!("/channels/{channel}/messages?limit=100&after={at}")).await?;
            let replies = after.items().into_iter().filter(|other| other.get("message_reference").and_then(|to| id(&to, "message_id")) == Some(at));
            let first = replies.filter_map(|reply| id(&reply, "id")).min().ok_or("None of the 100 messages after it reply to it")?;
            go(guild, channel, Some(first));
        }
        #[cfg(plugin = "CopyEmojiMarkdown")]
        F::CopyEmojiMarkdown => {
            let all: Vec<&str> = reading::emojis(&content).into_iter().map(|(.., whole)| whole).collect();
            ui::copy(&all.join(" "));
            ui::toast("Copied");
        }
        #[cfg(plugin = "DecodeBase64")]
        F::DecodeBase64 => {
            let decoded = reading::decoded(&content).join("\n");
            ui::copy(&decoded);
            note(F::DecodeBase64, at, Some(short(&decoded, 1000)));
            ui::toast("Decoded and copied");
        }
        #[cfg(plugin = "Quoter")]
        F::Quoter => {
            let user = net::avatar(author, guild, 512).await?;
            let name = match message.json().get("author").and_then(|author| shown(&author)) {
                Some(name) => name,
                None => state::user_name(author).await,
            };
            let picture = quote::picture(&user, &content, &name, state::flag(F::Quoter, "gray"))?;
            if child == Some(1) { net::post_file(channel, "quote.png", picture).await? } else { save("quote.png", &picture).await? }
        }
        #[cfg(plugin = "ExportMessages")]
        F::ExportMessages => export(channel, at, child == Some(1), message).await?,
        #[cfg(plugin = "ExpressionManager")]
        F::ExpressionManager => clone_emoji(&content).await?,
        #[cfg(plugin = "DirectFileDownload")]
        F::DirectFileDownload => {
            let files = list(&message.json(), "attachments").into_iter().filter(|file| word(file, "url").is_some_and(|url| command_core::files::discord_download(&url))).collect();
            let Some(file) = choose_attachment("Save Attachment", files).await? else { return Ok(()) };
            let url = word(&file, "url").ok_or("There is no attachment URL")?;
            let name = command_core::files::safe_name(&word(&file, "filename").unwrap_or_else(|| "attachment".into()));
            save(&name, &net::download(&url).await?).await?;
        }
        #[cfg(plugin = "DownloadAllAttachments")]
        F::DownloadAllAttachments => {
            const LIMIT: u64 = 1 << 30;
            let all_types = state::flag(feature, "downloadAllFileTypes");
            let files: Vec<_> = list(&message.json(), "attachments").into_iter().filter(|file| {
                if all_types { return true }
                let media = command_core::files::media_file(&word(file, "filename").unwrap_or_default(), &word(file, "content_type").unwrap_or_default());
                media && word(file, "proxy_url").is_some()
            }).collect();
            if files.is_empty() { return Err("No media attachments with preview URLs. Enable non-media downloads to save other files".into()) }
            if files.iter().map(|file| id(file, "size").unwrap_or(0)).try_fold(0u64, |sum, size| sum.checked_add(size)).is_none_or(|sum| sum > LIMIT) {
                return Err("These attachments exceed 1 GiB. Save them one by one".into());
            }
            let names = command_core::files::unique_names(&files.iter().map(|file| word(file, "filename").unwrap_or_else(|| "attachment".into())).collect::<Vec<_>>());
            let folder = new_folder().map_err(failed)?;
            let mut count = 0;
            let mut size = 0u64;
            for (file, name) in files.iter().zip(names) {
                let mut sources = Vec::new();
                if let Some(url) = word(file, "proxy_url") { sources.push(url); }
                if all_types && let Some(url) = word(file, "url") && !sources.contains(&url) { sources.push(url); }
                let mut bytes = None;
                for url in sources {
                    if let Ok(data) = net::download(&url).await { bytes = Some(data); break }
                }
                let Some(bytes) = bytes else { continue };
                let next_size = size.saturating_add(bytes.len() as u64);
                if next_size > LIMIT { continue }
                size = next_size;
                let Ok(made) = folder.create(&name) else { continue };
                let mut okay = true;
                for chunk in bytes.chunks(1 << 20) {
                    if made.write(chunk.to_vec()).await.is_err() { okay = false; break }
                }
                if okay { count += 1; }
            }
            if count == 0 { return Err("Could not download any attachments".into()) }
            let failed = files.len() - count;
            ui::toast(&if failed == 0 { format!("Saved {count} files") } else { format!("Saved {count} of {} files. {failed} failed", files.len()) });
            let _ = folder.show().await;
        }
        #[cfg(plugin = "CopyFileContents")]
        F::CopyFileContents => {
            let Some(file) = choose_attachment("Copy File Contents", text_files(message)).await? else { return Ok(()) };
            if id(&file, "size").unwrap_or(0) > command_core::files::MAX_TEXT as u64 { return Err("File too large to copy (maximum 1 MiB)".into()) }
            let url = word(&file, "url").ok_or("There is no attachment URL")?;
            let bytes = net::download(&url).await?;
            ui::copy(command_core::files::copy_text(&bytes)?);
            ui::toast("Copied");
        }
        #[cfg(plugin = "ZipPreview")]
        F::ZipPreview => {
            let (name, url) = zipped(message).ok_or("There is no ZIP file")?;
            let files = reading::zip(&net::download(&url).await?).ok_or("That ZIP file can't be read")?;
            let mut items = vec![Item::Line(format!("{} files", files.len()))];
            items.extend(files.into_iter().take(500).map(|(name, size)| Item::Line(format!("{name}  ·  {}", reading::size(size.into())))));
            pages::open(&name, items);
        }
        #[cfg(plugin = "BypassPinPrompt")]
        F::BypassPinPrompt => {
            let pinned = message.json().get("pinned").and_then(|pinned| pinned.boolean()) == Some(true);
            let how = if pinned { WriteMethod::Delete } else { WriteMethod::Put };
            net::write(how, format!("/channels/{channel}/pins/{at}"), None).await?;
            ui::toast(if pinned { "Unpinned" } else { "Pinned" });
        }
        #[cfg(plugin = "GreetStickerPicker")]
        F::GreetStickerPicker => {
            let stickers = list(&net::read("/sticker-packs/847199849233514549").await?, "stickers");
            let names = stickers.iter().filter_map(|sticker| word(sticker, "name")).collect();
            let Some(sticker) = pick("Greet With", names).await.and_then(|at| id(stickers.get(at)?, "id")) else { return Ok(()) };
            let body = format!("{{\"sticker_ids\":[\"{sticker}\"],\"message_reference\":{{\"channel_id\":\"{channel}\",\"message_id\":\"{at}\"}}}}");
            net::write(WriteMethod::Post, format!("/channels/{channel}/greet"), Some(body)).await?;
        }
        #[cfg(plugin = "RevealAllSpoilers")]
        F::RevealAllSpoilers => {
            let copy = message.detach().map_err(|_| "That message can't be changed")?;
            let _ = copy.set_content(&content.replace("||", ""));
            for file in copy.attachments() {
                let _ = file.set_flags(file.flags() - AttachmentFlags::IS_SPOILER);
                if let Some(name) = file.filename().and_then(|name| name.strip_prefix("SPOILER_").map(str::to_owned)) {
                    let _ = file.set_filename(&name);
                }
            }
            rewrite::enqueue_update(&copy).map_err(|_| "Discord kept the message as it was")?;
        }
        #[cfg(plugin = "ShowMessageEmbeds")]
        F::ShowMessageEmbeds => {
            let urls: Vec<String> = reading::urls(&content).into_iter().take(5).map(state::quoted).collect();
            let found = net::write(WriteMethod::Post, "/unfurler/embed-urls".to_owned(), Some(format!("{{\"urls\":[{}]}}", urls.join(",")))).await?;
            let embeds = found.map(|found| list(&found, "embeds")).unwrap_or_default();
            if embeds.is_empty() {
                return Err("Those links have nothing to show".to_owned());
            }
            let copy = message.detach().map_err(|_| "That message can't be changed")?;
            let embeds: Vec<String> = embeds.iter().map(Value::to_text).collect();
            copy.json().set("embeds", &format!("[{}]", embeds.join(",")));
            rewrite::enqueue_update(&copy).map_err(|_| "Discord kept the message as it was")?;
        }
        #[cfg(plugin = "SongLink")]
        F::SongLink => {
            let url = song(&content).ok_or("There is no music link")?;
            ui::open_url(&format!("https://song.link/{url}")).map_err(|_| "The link can't be opened")?;
        }
        #[cfg(plugin = "OpenInApp")]
        F::OpenInApp => crate::extra::open_app(&content)?,
        #[cfg(plugin = "ReplaceGoogleSearch")]
        F::ReplaceGoogleSearch => {
            let query = words::encode(&short(&content, 300));
            ui::open_url(&format!("{}{query}", text(F::ReplaceGoogleSearch, "engine"))).map_err(|_| "The search can't be opened")?;
        }
        #[cfg(plugin = "SecureBookmarks")]
        F::SecureBookmarks => {
            let name = message.json().get("author").and_then(|author| shown(&author)).unwrap_or_default();
            let entry = format!(
                "{{\"guild\":\"{}\",\"channel\":\"{channel}\",\"id\":\"{at}\",\"name\":{},\"text\":{}}}",
                guild.unwrap_or(0), state::quoted(&name), state::quoted(&short(&content, 300))
            );
            if with(|state| state.vault.is_some()) { add_bookmark(&entry)? } else { bookmarks(Some(entry)) }
        }
        #[cfg(plugin = "WhoReacted")]
        F::WhoReacted => more::reacted(channel, at, message).await?,
        #[cfg(plugin = "ReactionTimestamps")]
        F::ReactionTimestamps => {
            let lines = with(|state| state.reactions.iter().filter(|reaction| reaction.message == at && reaction.channel == channel).map(|reaction| format!("{}  {}  {}", reading::timestamp(reaction.when, state::offset()), reaction.emoji, reaction.name)).collect::<Vec<_>>());
            pages::open("Reaction Times", lines.into_iter().map(Item::Line).collect());
        }
        #[cfg(plugin = "StickerBlocker")]
        F::StickerBlocker => {
            for sticker in message.sticker_items() {
                live::choose(F::StickerBlocker, sticker.id, "Sticker blocked", "Sticker no longer blocked");
            }
        }
        #[cfg(plugin = "TriviaAI")]
        F::TriviaAI => crate::apps::answer(message, channel).await?,
        #[cfg(plugin = "OpenInMpv")]
        F::OpenInMpv => crate::apps::mpv(message)?,
        #[cfg(plugin = "FileUpload")]
        F::FileUpload => crate::apps::upload(message).await?,
        #[cfg(plugin = "VoiceMessageTranscriber")]
        F::VoiceMessageTranscriber => crate::apps::transcribe(message, at).await?,
        #[cfg(plugin = "Husk")]
        F::Husk => send::react_to(channel, at, text(F::Husk, "emoji").trim()).await?,
        _ => {}
    }
    Ok(())
}

async fn export(channel: u64, at: u64, many: bool, message: &Message) -> Done {
    let line = |json: &Value| {
        let name = json.get("author").and_then(|author| shown(&author)).unwrap_or_default();
        let files: String = list(json, "attachments").iter().filter_map(|file| word(file, "url")).map(|url| format!("\n    {url}")).collect();
        format!("[{}] {name}: {}{files}\n", word(json, "timestamp").unwrap_or_default(), word(json, "content").unwrap_or_default())
    };
    let text = if many {
        let mut all = net::read(&format!("/channels/{channel}/messages?limit=100&before={}", at + 1)).await?.items();
        all.reverse();
        all.iter().map(line).collect()
    } else {
        line(&message.json())
    };
    save("messages.txt", text.as_bytes()).await
}

async fn clone_emoji(content: &str) -> Done {
    let found = reading::emojis(content);
    let at = if found.len() == 1 { Some(0) } else { pick("Which Emoji?", found.iter().map(|(_, name, ..)| (*name).to_owned()).collect()).await };
    let Some((moves, name, emoji, _)) = at.and_then(|at| found.get(at)) else { return Ok(()) };
    state::learn_guilds().await;
    let mut guilds: Vec<(u64, String)> = with(|state| state.guild_names.iter().map(|(id, name)| (*id, name.clone())).collect());
    guilds.sort_by_key(|(_, name)| name.to_lowercase());
    let Some(at) = pick("Clone To", guilds.iter().map(|(_, name)| name.clone()).collect()).await else { return Ok(()) };
    let kind = if *moves { "gif" } else { "png" };
    let image = net::download(&format!("https://cdn.discordapp.com/emojis/{emoji}.{kind}?size=128")).await?;
    let body = format!("{{\"name\":{},\"image\":\"data:image/{kind};base64,{}\"}}", state::quoted(name), reading::base64(&image));
    net::write(WriteMethod::Post, format!("/guilds/{}/emojis", guilds[at].0), Some(body)).await?;
    ui::toast(&format!("Added {name} to {}", guilds[at].1));
    Ok(())
}

// Bookmarks.

fn kept_bookmarks() -> Vec<String> {
    state::kept("bookmarks").map(|kept| kept.items().iter().filter_map(|item| item.text()).collect()).unwrap_or_default()
}

fn keep_bookmarks(all: &[String]) {
    state::keep("bookmarks", &format!("[{}]", all.iter().map(|item| state::quoted(item)).collect::<Vec<_>>().join(",")));
}

fn add_bookmark(entry: &str) -> Done {
    let (key, count) = with(|state| {
        state.next += 1;
        (state.vault.clone(), state.next)
    });
    let sealed = key.ok_or("The bookmarks are locked")?.seal(entry, &[host::now(), count])?;
    let mut all = kept_bookmarks();
    all.push(sealed);
    keep_bookmarks(&all);
    ui::toast("Bookmarked");
    Ok(())
}

/// The list, or the box for its password while it is locked. `adding` is kept once it opens.
pub fn bookmarks(adding: Option<String>) {
    let Some(key) = with(|state| state.vault.clone()) else {
        let new = kept_bookmarks().is_empty();
        let hint = if new { "Choose a password, 12 characters or more" } else { "Password" };
        let about = if new { "Your bookmarks are locked with this password. It isn't saved, so keep it somewhere." } else { "Your bookmarks are locked." };
        return pages::open("Bookmarks", vec![Item::Line(about.to_owned()), Item::Type { initial: String::new(), hint, act: Act::Unlock(adding) }]);
    };
    let mut items = vec![Item::Row("Saved on this computer, locked with your password.".to_owned(), vec![("Lock", Act::Lock)])];
    for (at, sealed) in kept_bookmarks().iter().enumerate() {
        let entry = secure::Sealed::read(sealed).and_then(|sealed| key.open(&sealed)).and_then(|entry| Value::parse(&entry));
        let Some(entry) = entry else { continue };
        let label = format!("{}: {}", word(&entry, "name").unwrap_or_default(), word(&entry, "text").unwrap_or_else(|| "(no text)".to_owned()));
        let to = Act::Go(id(&entry, "guild"), id(&entry, "channel").unwrap_or(0), id(&entry, "id"));
        items.push(Item::Row(label, vec![("Go to Message", to), ("Remove", Act::Forget(at))]));
    }
    pages::open("Bookmarks", items);
}

fn unlock(password: &str, adding: Option<String>) -> Done {
    // Every bookmark shares one salt, so one stretch opens them all.
    let first = kept_bookmarks().first().and_then(|sealed| secure::Sealed::read(sealed));
    let key = match &first {
        Some(first) => Some(Key::stretch(password, first.salt, first.rounds)).filter(|key| key.open(first).is_some()).ok_or("That isn't the password")?,
        None => Key::new(password, &[host::now(), me()], secure::ROUNDS)?,
    };
    with(|state| state.vault = Some(key));
    if let Some(entry) = adding {
        add_bookmark(&entry)?;
    }
    bookmarks(None);
    Ok(())
}

// People, channels and servers.

pub async fn profile(user: u64) -> Result<Value, String> {
    net::read(&format!("/users/{user}/profile?with_mutual_guilds=false&with_mutual_friends=false")).await
}

pub async fn menu(feature: F, child: Option<u32>, target: MenuTarget, at: u64) -> Done {
    match target {
        MenuTarget::User => user(feature, child, at).await,
        MenuTarget::Channel => channel(feature, child, at).await,
        MenuTarget::Guild => server(feature, child, at).await,
    }
}

async fn choose_role(guild: u64, held: Option<&[u64]>) -> Result<Option<(u64, state::Role, Option<String>)>, String> {
    let json = net::read(&format!("/guilds/{guild}/roles")).await?;
    let mut roles: Vec<_> = json.items().iter().filter_map(|value| {
        let (id, role) = live::role(value)?;
        (id != guild && held.is_none_or(|ids| ids.contains(&id))).then(|| (id, role, word(value, "icon")))
    }).collect();
    roles.sort_by_key(|(_, role, _)| std::cmp::Reverse(role.place));
    if roles.is_empty() {
        return Err(if held.is_some() { "They have no roles here" } else { "The server has no other roles" }.into());
    }
    let names = roles.iter().map(|(_, role, _)| role.name.clone()).collect();
    Ok(pick("Which Role?", names).await.and_then(|at| roles.into_iter().nth(at)))
}

fn role_details(id: u64, role: state::Role, icon: Option<String>) {
    let mut items = vec![Item::Row(id.to_string(), vec![("Copy Role ID", Act::Copy(id.to_string()))])];
    if role.color != 0 {
        let color = format!("#{:06x}", role.color);
        items.push(Item::Row(color.clone(), vec![("Copy Role Color", Act::Copy(color))]));
    }
    if let Some(hash) = icon {
        let format = text(F::BetterRoleContext, "roleIconFileFormat");
        let url = format!("https://cdn.discordapp.com/role-icons/{id}/{hash}.{format}");
        items.push(Item::Row("Icon".into(), vec![("View Role Icon", Act::Open(url.clone())), ("Copy Link", Act::Copy(url))]));
    }
    pages::open(&role.name, items);
}

pub async fn in_role(guild: u64, raw: &str) -> Done {
    let raw = raw.trim();
    let raw = raw.strip_prefix("<@&").and_then(|raw| raw.strip_suffix('>')).unwrap_or(raw);
    let role: u64 = raw.parse().map_err(|_| "Give a role ID or mention")?;
    let roles = net::read(&format!("/guilds/{guild}/roles")).await?;
    let name = roles.items().iter().find(|item| id(item, "id") == Some(role)).and_then(|item| word(item, "name")).ok_or("That role isn't in this server")?;
    role_members(guild, role, &name, 300).await
}

async fn role_members(guild: u64, role: u64, name: &str, limit: usize) -> Done {
    let filter = if role == guild { String::new() } else {
        format!(" AND EXISTS (SELECT 1 FROM json_each(CAST(v AS TEXT), '$.roles') AS role WHERE CAST(role.value AS TEXT) = '{role}')")
    };
    let query = format!("SELECT substr(k, 22) AS role_member_id FROM members WHERE k LIKE '{guild:020}:%'{filter} LIMIT {}", limit + 1);
    let members = net::column(&query, &[]).await?;
    let mut unique = std::collections::HashSet::new();
    let members: Vec<u64> = members.into_iter().filter_map(|id| id.parse().ok()).filter(|id| *id != 0 && unique.insert(*id)).collect();
    let mut items = vec![Item::Line(format!("{} loaded members{}. Offline or unloaded members can be missing.", members.len().min(limit), if members.len() > limit { " shown" } else { "" }))];
    for user in members.iter().take(limit).copied() {
        items.push(Item::Row(state::user_name(user).await, vec![("Copy Mention", Act::Copy(format!("<@{user}>"))), ("Copy ID", Act::Copy(user.to_string()))]));
    }
    if members.is_empty() { items.push(Item::Line("No members found.".into())); }
    if members.len() > limit { items.push(Item::Line(format!("Showing the first {limit} members."))); }
    pages::open(name, items);
    Ok(())
}

async fn user(feature: F, child: Option<u32>, user: u64) -> Done {
    match feature {
        #[cfg(plugin = "ShowHiddenThings")]
        F::ShowHiddenThings => {
            if !state::flag(feature, "showTimeouts") { return Err("Timeout details are disabled in this plugin's settings".to_owned()) }
            let guild = ui::current_place().guild.ok_or("Open a server first")?;
            let member = net::read(&format!("/guilds/{guild}/members/{user}")).await?;
            let timeout = word(&member, "communication_disabled_until").map(|until| format!("Timeout recorded until {until}")).unwrap_or_else(|| "No timeout recorded".to_owned());
            pages::open("Member Timeout", vec![Item::Line(timeout)]);
        }

        #[cfg(plugin = "ClientSideBlock")]
        F::ClientSideBlock => live::choose(feature, user, "Their new messages are hidden. Reopen a channel to hide old ones", "Their messages show again"),
        #[cfg(plugin = "MessageNotifier")]
        F::MessageNotifier => live::choose(feature, user, "You'll be told of their messages", "You won't be told of their messages"),
        #[cfg(plugin = "SilenceUsers")]
        F::SilenceUsers => live::choose(feature, user, "They can't ping you", "They can ping you again"),
        #[cfg(plugin = "AutoJumpToMessage")]
        F::AutoJumpToMessage => live::choose(feature, user, "Discord will open their messages", "Discord won't open their messages"),
        #[cfg(plugin = "FollowVoiceUser")]
        F::FollowVoiceUser => live::choose(feature, user, "Discord will open the calls they join", "You no longer follow them"),
        #[cfg(plugin = "DetectBlock")]
        F::DetectBlock => crate::calls::check_block(user).await?,
        #[cfg(plugin = "BadgeSelector")]
        F::BadgeSelector => crate::apps::badges(user),
        #[cfg(plugin = "VoiceButtons")]
        F::VoiceButtons => {
            let body = match child {
                Some(0) => {
                    let made = net::write(WriteMethod::Post, "/users/@me/channels".to_owned(), Some(format!("{{\"recipients\":[\"{user}\"]}}"))).await?;
                    go(None, made.and_then(|made| id(&made, "id")).ok_or("Discord's answer can't be read")?, None);
                    return Ok(());
                }
                Some(1) => "{\"mute\":true}",
                Some(2) => "{\"mute\":false}",
                Some(3) => "{\"deaf\":true}",
                Some(4) => "{\"deaf\":false}",
                _ => return Ok(()),
            };
            let guild = with(|state| state.voices.get(&user)?.guild).ok_or("They aren't in a server's voice channel")?;
            net::write(WriteMethod::Patch, format!("/guilds/{guild}/members/{user}"), Some(body.to_owned())).await?;
            ui::toast("Done");
        }
        #[cfg(plugin = "FriendTags")]
        F::FriendTags => crate::extra::tag(user).await,
        #[cfg(plugin = "CopyUserMention")]
        F::CopyUserMention => {
            ui::copy(&format!("<@{user}>"));
            ui::toast("Copied");
        }
        #[cfg(plugin = "CopyStatusUrls")]
        F::CopyStatusUrls => {
            if let Some(link) = with(|state| state.status_links.get(&user).cloned()) {
                ui::copy(&link);
                ui::toast("Copied");
            }
        }
        #[cfg(plugin = "BetterRoleContext")]
        F::BetterRoleContext => {
            let guild = ui::current_place().guild.ok_or("Open a server first")?;
            let member = net::read(&format!("/guilds/{guild}/members/{user}")).await?;
            let held: Vec<_> = list(&member, "roles").iter().filter_map(Value::unsigned).collect();
            if let Some((id, role, icon)) = choose_role(guild, Some(&held)).await? {
                role_details(id, role, icon);
            }
        }
        #[cfg(plugin = "ClickableRoles")]
        F::ClickableRoles => {
            let guild = ui::current_place().guild.ok_or("Open a server first")?;
            let member = net::read(&format!("/guilds/{guild}/members/{user}")).await?;
            let held: Vec<_> = list(&member, "roles").iter().filter_map(Value::unsigned).collect();
            if let Some((id, role, _)) = choose_role(guild, Some(&held)).await? {
                role_members(guild, id, &role.name, 20).await?;
            }
        }
        #[cfg(plugin = "CustomUserColors")]
        F::CustomUserColors => {
            let initial = with(|state| state.user_colors.get(&user).cloned()).unwrap_or_default();
            pages::open("Custom Color", vec![
                Item::Line("Enter a hex color or leave it empty to remove the color.".into()),
                Item::Type { initial, hint: "#05AFFF", act: Act::UserColor(user) },
            ]);
        }
        #[cfg(plugin = "Timezones")]
        F::Timezones => {
            let initial = with(|state| state.zones.get(&user).cloned()).unwrap_or_default();
            pages::open("Local Time", vec![
                Item::Line(format!("How far is {} from UTC? For example +2, -5 or +5:30. Leave it empty to forget it.", state::user_name(user).await)),
                Item::Type { initial, hint: "+2", act: Act::Zone(user) },
            ]);
        }
        #[cfg(plugin = "VoiceStats")]
        F::VoiceStats => {
            let minutes = state::kept("voice_minutes").and_then(|kept| id(&kept, &user.to_string())).unwrap_or(0);
            let name = state::user_name(user).await;
            ui::toast(&if minutes == 0 { format!("No time in voice with {name} yet") } else { format!("{} in voice with {name}", reading::lasting(minutes * 60)) });
        }
        #[cfg(plugin = "CopyProfileColors")]
        F::CopyProfileColors => {
            let profile = profile(user).await?;
            let colors: Vec<String> = profile.get("user_profile").map(|profile| list(&profile, "theme_colors")).unwrap_or_default().iter().filter_map(|color| Some(format!("#{:06x}", color.unsigned()?))).collect();
            if colors.is_empty() {
                return Err("Their profile has no colors".to_owned());
            }
            ui::copy(&colors.join(" "));
            ui::toast(&format!("Copied {}", colors.join(" ")));
        }
        #[cfg(plugin = "LastActive")]
        F::LastActive => {
            let place = ui::current_place();
            last_message(place.guild, place.channel.ok_or("No channel is open")?, user).await?;
        }
        #[cfg(plugin = "ShowConnections")]
        F::ShowConnections => {
            let accounts = list(&profile(user).await?, "connected_accounts");
            let mut items: Vec<Item> = accounts.iter().filter_map(|account| {
                let (kind, name) = (word(account, "type")?, word(account, "name")?);
                let checked = account.get("verified").and_then(|checked| checked.boolean()) == Some(true);
                let mut buttons = vec![("Copy", Act::Copy(name.clone()))];
                buttons.extend(site(&kind, &name, &word(account, "id").unwrap_or_default()).map(|url| ("Open", Act::Open(url))));
                Some(Item::Row(format!("{kind}: {name}{}", if checked { " ✓" } else { "" }), buttons))
            }).collect();
            if items.is_empty() {
                return Err("They show no linked accounts".to_owned());
            }
            #[cfg(plugin = "ShowConnections")]
            if state::flag(F::ShowConnections, "showGithubOrgs") {
                for account in accounts.iter().filter(|account| word(account, "type").as_deref() == Some("github")) {
                    if let Some(name) = word(account, "name") { items.extend(crate::apps::github_orgs(&name).await); }
                }
            }
            pages::open("Connections", items);
        }
        #[cfg(plugin = "BetterMutualServers")]
        F::BetterMutualServers => more::shared(user).await?,
        #[cfg(plugin = "MutualGroupDMs")]
        F::MutualGroupDMs => {
            if user == me() { return Err("Choose another person to see shared group chats".into()) }
            let query = format!(
                "SELECT CAST(v AS TEXT) FROM channels WHERE json_extract(CAST(v AS TEXT), '$.type') = 3 AND EXISTS \
                 (SELECT 1 FROM json_each(CAST(v AS TEXT), '$.recipient_ids') AS person WHERE CAST(person.value AS TEXT) = '{user}') ORDER BY json_extract(CAST(v AS TEXT), '$.last_message_id') DESC"
            );
            let groups = net::column(&query, &[]).await?;
            let mut items = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for group in groups.iter().filter_map(|group| Value::parse(group)) {
                let Some(channel) = id(&group, "id").filter(|id| *id != 0 && seen.insert(*id)) else { continue };
                let mut recipients = std::collections::BTreeSet::new();
                for person in list(&group, "recipient_ids") {
                    if let Some(id) = person.unsigned().or_else(|| person.text()?.parse().ok()).filter(|id| *id != 0 && *id != me()) { recipients.insert(id); }
                }
                let mut name = word(&group, "name").unwrap_or_default();
                if name.is_empty() {
                    let mut names = Vec::new();
                    for person in &recipients {
                        names.push(state::user_name(*person).await);
                    }
                    name = names.join(", ");
                }
                if name.is_empty() { name = "Unnamed Group".into(); }
                items.push(Item::Row(name, vec![("Open", Act::Go(None, channel, None)), ("Copy ID", Act::Copy(channel.to_string()))]));
                items.push(Item::Line(format!("{} Members", recipients.len() + 1)));
            }
            if items.is_empty() {
                return Err("You share no group chats".to_owned());
            }
            items.insert(0, Item::Line(format!("{} Mutual Groups · locally loaded chats only", seen.len())));
            pages::open("Shared Group Chats", items);
        }
        #[cfg(plugin = "GitHubRepos")]
        F::GitHubRepos => {
            let accounts = list(&profile(user).await?, "connected_accounts");
            let account = accounts.iter().find(|account| word(account, "type").as_deref() == Some("github")).ok_or("They haven't linked GitHub")?;
            let number = id(account, "id").ok_or("Their GitHub account can't be read")?;
            let repos = net::web_json(&format!("https://api.github.com/user/{number}/repos?sort=pushed&per_page=50")).await?;
            let items: Vec<Item> = repos.items().iter().filter_map(|repo| {
                let about = word(repo, "description").map(|about| format!(": {}", short(&about, 120))).unwrap_or_default();
                let label = format!("{} ★{}{about}", word(repo, "name")?, id(repo, "stargazers_count").unwrap_or(0));
                Some(Item::Row(label, vec![("Open", Act::Open(word(repo, "html_url")?))]))
            }).collect();
            if items.is_empty() {
                return Err("They have no public repositories".to_owned());
            }
            pages::open("GitHub Repositories", items);
        }
        #[cfg(plugin = "CancelFriendRequest")]
        F::CancelFriendRequest => {
            net::write(WriteMethod::Delete, format!("/users/@me/relationships/{user}"), None).await?;
            ui::toast("Friend request cancelled");
        }
        _ => {}
    }
    Ok(())
}

fn site(kind: &str, name: &str, id: &str) -> Option<String> {
    let name = words::encode(name);
    Some(match kind {
        "github" => format!("https://github.com/{name}"),
        "twitch" => format!("https://twitch.tv/{name}"),
        "xbox" => format!("https://www.xbox.com/en-US/play/user/{name}"),
        "twitter" | "twitter_legacy" => format!("https://x.com/{name}"),
        "reddit" => format!("https://reddit.com/u/{name}"),
        "tiktok" => format!("https://tiktok.com/@{name}"),
        "instagram" => format!("https://instagram.com/{name}"),
        "steam" => format!("https://steamcommunity.com/profiles/{}", words::encode(id)),
        "youtube" => format!("https://youtube.com/channel/{}", words::encode(id)),
        "spotify" => format!("https://open.spotify.com/user/{}", words::encode(id)),
        "domain" => format!("https://{id}"),
        "bluesky" => format!("https://bsky.app/profile/{}", words::encode(id)),
        _ => return None,
    })
}

async fn last_message(guild: Option<u64>, channel: u64, user: u64) -> Done {
    let query = format!(
        "SELECT substr(k, -20) FROM messages WHERE k LIKE '{channel:020}:%' AND CAST(json_extract(CAST(v AS TEXT), '$.author.id') AS TEXT) = '{user}' ORDER BY k DESC LIMIT 1"
    );
    let near = with(|state| state.recent.get(&channel)?.iter().rev().find(|seen| seen.author == user).map(|seen| seen.id));
    let kept = net::column(&query, &[]).await.unwrap_or_default().first().and_then(|id| id.parse().ok());
    let mut found = near.max(kept);
    if found.is_none() {
        let list = net::read(&format!("/channels/{channel}/messages?limit=100")).await?;
        found = list.items().iter().find(|message| message.get("author").and_then(|author| id(&author, "id")) == Some(user)).and_then(|message| id(message, "id"));
    }
    go(guild, channel, Some(found.ok_or("No recent message was found")?));
    Ok(())
}

async fn cached(table: &str, at: u64) -> Option<Value> {
    let rows = net::column(&format!("SELECT CAST(v AS TEXT) FROM {table} WHERE k LIKE '%{at:020}'"), &[]).await.ok()?;
    Value::parse(rows.first()?)
}

async fn channel(feature: F, child: Option<u32>, channel: u64) -> Done {
    let json = cached("channels", channel).await;
    let guild = json.as_ref().and_then(|json| id(json, "guild_id")).or_else(|| with(|state| state.voices.values().find(|voice| voice.channel == channel)?.guild));
    let kind = json.as_ref().and_then(|json| id(json, "type")).unwrap_or(0);
    match feature {
        #[cfg(plugin = "AdvancedPermissions")]
        F::AdvancedPermissions => crate::servers::overrides(channel).await?,
        #[cfg(plugin = "ChannelTabs")]
        F::ChannelTabs => {
            live::choose(feature, channel, "Pinned over the chat", "Unpinned");
            crate::looks::tabs().await;
        }
        // The message with the channel's own id is where it begins.
        #[cfg(plugin = "JumpTo")]
        F::JumpTo => go(guild, channel, Some(channel)),
        #[cfg(plugin = "LastActive")]
        F::LastActive => last_message(guild, channel, me()).await?,
        #[cfg(plugin = "WaitForSlot")]
        F::WaitForSlot => {
            let limit = json.as_ref().and_then(|json| id(json, "user_limit")).unwrap_or(0) as usize;
            if !matches!(kind, 2 | 13) || limit == 0 {
                return Err("That channel has no limit on people".to_owned());
            }
            if with(|state| state.voices.values().filter(|voice| voice.channel == channel).count()) < limit {
                return Err("There is room already".to_owned());
            }
            with(|state| state.waiting = Some((channel, limit)));
            ui::toast("You'll be told when there's room");
        }
        #[cfg(plugin = "VoiceChatUtilities")]
        F::VoiceChatUtilities => everyone(guild.ok_or("That isn't a server's channel")?, channel, child.unwrap_or(u32::MAX)).await?,
        #[cfg(plugin = "FastDeleteChannels")]
        F::FastDeleteChannels => more::delete_channel(channel).await?,
        #[cfg(plugin = "DuplicateCategory")]
        F::DuplicateCategory => {
            if kind != 4 {
                return Err("That isn't a category".to_owned());
            }
            let guild = guild.ok_or("That category's server isn't known")?;
            let all = net::read(&format!("/guilds/{guild}/channels")).await?.items();
            let category = all.iter().find(|other| id(other, "id") == Some(channel)).ok_or("That category is gone")?;
            let inside: Vec<&Value> = all.iter().filter(|other| id(other, "parent_id") == Some(channel)).collect();
            if !sure("Duplicate Category", &format!("This makes a category and {} channels in the server.", inside.len()), "Duplicate").await {
                return Ok(());
            }
            let made = make_channel(guild, category, None).await?;
            for other in inside {
                host::sleep(1000).await;
                make_channel(guild, other, Some(made)).await?;
            }
            ui::toast("Category duplicated");
        }
        _ => {}
    }
    Ok(())
}

async fn make_channel(guild: u64, like: &Value, parent: Option<u64>) -> Result<u64, String> {
    const SAME: &[&str] = &["name", "type", "topic", "nsfw", "bitrate", "user_limit", "rate_limit_per_user", "permission_overwrites", "default_auto_archive_duration"];
    let mut parts: Vec<String> = SAME.iter().filter_map(|key| like.get(key).map(|value| (key, value.to_text()))).filter(|(_, text)| text != "null").map(|(key, text)| format!("\"{key}\":{text}")).collect();
    parts.extend(parent.map(|parent| format!("\"parent_id\":\"{parent}\"")));
    let made = net::write(WriteMethod::Post, format!("/guilds/{guild}/channels"), Some(format!("{{{}}}", parts.join(",")))).await?;
    made.and_then(|made| id(&made, "id")).ok_or_else(|| "Discord's answer can't be read".to_owned())
}

async fn everyone(guild: u64, channel: u64, what: u32) -> Done {
    let (what, body) = match what {
        0 => ("Mute", "{\"mute\":true}"),
        1 => ("Unmute", "{\"mute\":false}"),
        2 => ("Deafen", "{\"deaf\":true}"),
        3 => ("Undeafen", "{\"deaf\":false}"),
        4 => ("Disconnect", "{\"channel_id\":null}"),
        _ => return Ok(()),
    };
    let me = me();
    let people: Vec<u64> = with(|state| state.voices.iter().filter(|(user, voice)| voice.channel == channel && **user != me).map(|(user, _)| *user).collect());
    if people.is_empty() {
        return Err("Nobody else is there".to_owned());
    }
    if !sure(what, &format!("{what} {} people in this channel?", people.len()), what).await {
        return Ok(());
    }
    for (at, user) in people.iter().enumerate() {
        if at > 0 {
            host::sleep(500).await;
        }
        net::write(WriteMethod::Patch, format!("/guilds/{guild}/members/{user}"), Some(body.to_owned())).await?;
    }
    ui::toast("Done");
    Ok(())
}

async fn server(feature: F, child: Option<u32>, guild: u64) -> Done {
    match feature {
        #[cfg(plugin = "ShowHiddenThings")]
        F::ShowHiddenThings => {
            if !state::flag(feature, "showInvitesPaused") { return Err("Invite pause status is disabled in this plugin's settings".to_owned()) }
            let server = net::read(&format!("/guilds/{guild}")).await?;
            let paused = list(&server, "features").iter().any(|value| value.text().as_deref() == Some("INVITES_DISABLED"));
            pages::open("Invite Pause Status", vec![Item::Line(if paused { "Invites are paused" } else { "Invites are not paused" }.to_owned())]);
        }

        #[cfg(plugin = "ServerInfo")]
        F::ServerInfo => {
            let json = net::read(&format!("/guilds/{guild}?with_counts=true")).await?;
            let count = |key: &str| id(&json, key).map(|value| value.to_string()).unwrap_or_else(|| "Unknown".into());
            let owner = id(&json, "owner_id");
            let made = host::now().saturating_sub(reading::made(guild)) / 1000;
            let mut items = vec![
                Item::Heading(word(&json, "name").unwrap_or_default()),
                Item::Line(word(&json, "description").unwrap_or_else(|| "No description".to_owned())),
                Item::Row(format!("Owner: {}", match owner { Some(owner) => state::user_name(owner).await, None => "Unknown".into() }), owner.map(|owner| vec![("Copy ID", Act::Copy(owner.to_string()))]).unwrap_or_default()),
                Item::Row(format!("Server ID: {guild}"), vec![("Copy ID", Act::Copy(guild.to_string()))]),
                Item::Line(format!("Made {} ago", reading::lasting(made))),
                Item::Line(format!("{} members, {} online", count("approximate_member_count"), count("approximate_presence_count"))),
                Item::Line(format!("{} boosts, level {}", count("premium_subscription_count"), count("premium_tier"))),
                Item::Line(format!("{} roles, {} emojis, {} stickers", list(&json, "roles").len(), list(&json, "emojis").len(), list(&json, "stickers").len())),
            ];
            let features: Vec<String> = list(&json, "features").iter().filter_map(Value::text).collect();
            items.push(Item::Line(format!("Features: {}", features.join(", ").to_lowercase().replace('_', " "))));
            for (what, key, part) in [("Icon", "icon", "icons"), ("Banner", "banner", "banners"), ("Splash", "splash", "splashes")] {
                if let Some(hash) = word(&json, key) {
                    items.push(Item::Row(what.to_owned(), vec![("Open", Act::Open(command_core::reading::guild_image(part, guild, &hash)))]));
                }
            }
            if let Some(locale) = word(&json, "preferred_locale") { items.push(Item::Line(format!("Preferred Locale: {locale}"))); }
            if let Some(level) = id(&json, "verification_level") { items.push(Item::Line(format!("Verification Level: {}", ["None", "Low", "Medium", "High", "Highest"].get(level as usize).unwrap_or(&"Unknown")))); }
            if let Some(code) = word(&json, "vanity_url_code") { items.push(Item::Row("Vanity Link".into(), vec![("Copy Link", Act::Copy(format!("https://discord.gg/{code}")))])); }
            match crate::servers::people(guild).await { Ok(people) => items.extend(people), Err(_) => items.push(Item::Line("Cached relationship lists are unavailable".into())) }
            pages::open("Server Info", items);
        }
        #[cfg(plugin = "FlattenCopyServerInfo")]
        F::FlattenCopyServerInfo => {
            let json = net::read(&format!("/guilds/{guild}?with_counts=true")).await?;
            let picture = |key: &str, part: &str| word(&json, key).map(|hash| command_core::reading::guild_image(part, guild, &hash));
            let copied = match child {
                Some(0) => word(&json, "name"),
                Some(1) => picture("icon", "icons"),
                Some(2) => picture("banner", "banners"),
                Some(3) => id(&json, "owner_id").map(|owner| owner.to_string()),
                Some(4) => id(&json, "approximate_member_count").map(|count| count.to_string()),
                _ => return Ok(()),
            };
            ui::copy(&copied.ok_or("The server has none")?);
            ui::toast("Copied");
        }
        #[cfg(plugin = "BoostCounts")]
        F::BoostCounts => {
            let boosts = net::read(&format!("/guilds/{guild}/premium/subscriptions")).await?.items();
            let mut people: Vec<(String, u32)> = Vec::new();
            for boost in &boosts {
                let name = boost.get("user").and_then(|user| shown(&user)).unwrap_or_else(|| "Someone".to_owned());
                match people.iter_mut().find(|(known, _)| *known == name) {
                    Some((_, count)) => *count += 1,
                    None => people.push((name, 1)),
                }
            }
            people.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
            let mut items = vec![Item::Line(format!("{} boosts from {} people", boosts.len(), people.len()))];
            items.extend(people.into_iter().map(|(name, count)| Item::Line(format!("{name}: {count}"))));
            pages::open("Boosters", items);
        }
        #[cfg(plugin = "CleanChannelName")]
        F::CleanChannelName => {
            let ignored = state::ids(feature, "ignoredChannels");
            let query = format!("SELECT CAST(v AS TEXT) FROM channels WHERE k LIKE '{guild:020}:%' ORDER BY json_extract(CAST(v AS TEXT), '$.position')");
            let mut rows = Vec::new();
            for entry in net::column(&query, &[]).await? {
                let Some(channel) = Value::parse(&entry) else { continue };
                let (Some(at), Some(name)) = (id(&channel, "id"), word(&channel, "name")) else { continue };
                let kind = id(&channel, "type").unwrap_or(0);
                if matches!(kind, 1 | 3 | 4) { continue }
                let shown = if ignored.contains(&at) { name } else { reading::channel_name(&name, kind) };
                rows.push(Item::Row(shown, vec![("Open", Act::Go(Some(guild), at, None))]));
            }
            if rows.is_empty() { return Err("No channels loaded here".into()) }
            pages::open("Clean Channel List", rows);
        }
        #[cfg(plugin = "BetterRoleContext")]
        F::BetterRoleContext => {
            let Some((id, role, icon)) = choose_role(guild, None).await? else { return Ok(()) };
            role_details(id, role, icon);
        }
        #[cfg(plugin = "ShowRolesInChat")]
        F::ShowRolesInChat => {
            if let Some((id, _, _)) = choose_role(guild, None).await? {
                let mut excluded = marks::excluded_roles();
                let hidden = !excluded.contains(&id);
                if hidden { excluded.push(id); } else { excluded.retain(|role| *role != id); }
                state::choose_text(feature, "excludedRoles", &excluded.iter().map(u64::to_string).collect::<Vec<_>>().join(", "));
                state::redraw(feature, None);
                ui::toast(if hidden { "Role hidden in chat" } else { "Role shown in chat" });
            }
        }
        #[cfg(plugin = "InRole")]
        F::InRole => {
            if let Some((id, role, _)) = choose_role(guild, None).await? {
                role_members(guild, id, &role.name, 300).await?;
            }
        }
        #[cfg(plugin = "ShowHiddenChannels")]
        F::ShowHiddenChannels => more::hidden(guild).await?,
        #[cfg(plugin = "ServerCloner")]
        F::ServerCloner => more::clone_server(guild).await?,
        #[cfg(plugin = "GuildPickerDumper")]
        F::GuildPickerDumper => {
            ui::toast("Saving, this can take a while");
            later(state::Job::Dump(guild));
        }
        #[cfg(plugin = "PauseInvitesForever")]
        F::PauseInvitesForever => {
            let json = net::read(&format!("/guilds/{guild}")).await?;
            let mut features: Vec<String> = list(&json, "features").iter().filter_map(Value::text).collect();
            let paused = features.iter().any(|feature| feature == "INVITES_DISABLED");
            if paused { features.retain(|feature| feature != "INVITES_DISABLED") } else { features.push("INVITES_DISABLED".to_owned()) }
            let features: Vec<String> = features.iter().map(|feature| state::quoted(feature)).collect();
            net::write(WriteMethod::Patch, format!("/guilds/{guild}"), Some(format!("{{\"features\":[{}]}}", features.join(",")))).await?;
            ui::toast(if paused { "Invites work again" } else { "Invites are paused until you resume them" });
        }
        _ => {}
    }
    Ok(())
}

pub async fn dump(guild: u64) -> Done {
    let emojis = net::read(&format!("/guilds/{guild}/emojis")).await?.items();
    let stickers = net::read(&format!("/guilds/{guild}/stickers")).await?.items();
    let folder = new_folder().map_err(failed)?;
    let mut count = 0;
    let all = emojis.iter().map(|emoji| (emoji, true)).chain(stickers.iter().map(|sticker| (sticker, false)));
    for (item, emoji) in all {
        let (Some(at), Some(name)) = (id(item, "id"), word(item, "name")) else { continue };
        let moves = item.get("animated").and_then(|moves| moves.boolean()) == Some(true);
        let (part, end) = match (emoji, moves, id(item, "format_type")) {
            (true, true, _) => ("emojis", "gif"),
            (true, false, _) => ("emojis", "png"),
            (false, _, Some(3)) => ("stickers", "json"),
            (false, _, Some(4)) => ("stickers", "gif"),
            (false, ..) => ("stickers", "png"),
        };
        let Ok((200, bytes)) = net::web(WebMethod::Get, &format!("https://cdn.discordapp.com/{part}/{at}.{end}")).await else { continue };
        let name: String = name.chars().filter(|c| c.is_alphanumeric() || "_- ".contains(*c)).collect();
        let file = folder.create(&format!("{name}-{at}.{end}")).map_err(failed)?;
        file.write(bytes).await.map_err(failed)?;
        count += 1;
        host::sleep(100).await;
    }
    ui::toast(&format!("Saved {count} files"));
    let _ = folder.show().await;
    Ok(())
}

// Parts of pages.

/// Deletes those of `ids` that you sent since Discord started, after asking.
pub async fn delete_mine(ids: Vec<u64>) -> Done {
    let chosen: Vec<(u64, u64)> = with(|state| state.mine.iter().filter(|seen| ids.contains(&seen.id)).map(|seen| (seen.channel, seen.id)).collect());
    if chosen.is_empty() {
        return Err("Tick the messages to delete first".to_owned());
    }
    // One every 1.2 seconds, which Discord takes without complaint.
    let about = format!("Delete {} of your messages for everyone? It takes about {} and can't be undone.", chosen.len(), reading::lasting(chosen.len() as u64 * 6 / 5));
    if !sure("Delete Messages", &about, "Delete").await {
        return Ok(());
    }
    pages::close();
    for (at, (channel, id)) in chosen.iter().enumerate() {
        if at > 0 {
            host::sleep(1200).await;
        }
        net::write(WriteMethod::Delete, format!("/channels/{channel}/messages/{id}"), None).await?;
        with(|state| {
            state.mine.retain(|seen| seen.id != *id);
            state.ticked.remove(id);
        });
    }
    ui::toast(&format!("Deleted {}", chosen.len()));
    Ok(())
}

pub async fn act(act: Act, typed: Option<String>) -> Done {
    if pages::simple(&act) {
        return Ok(());
    }
    match (act, typed) {
        #[cfg(plugin = "MessageLogger")]
        (Act::MessageLogs(page), _) => crate::logger::show(page),
        #[cfg(plugin = "MessageLogger")]
        (Act::ClearMessageLogs, _) => { crate::logger::clear(); crate::logger::show(0); }
        #[cfg(plugin = "BetterSessions")]
        (Act::DeviceName(key), typed) => crate::devices::rename(key, typed).await?,
        #[cfg(tab)]
        (Act::Tab(what, arg), typed) => crate::tabs::act(what, arg, typed).await?,
        #[cfg(any(plugin = "ServerSearch", plugin = "CommandPalette", plugin = "FriendTags"))]
        (Act::Tab(what, arg), typed) => crate::extra::act(what, arg, typed).await?,
        #[cfg(any(plugin = "BadgeSelector", plugin = "MoreStickers"))]
        (Act::Tab(what, arg), typed) => crate::apps::act(what, arg, typed).await?,
        #[cfg(plugin = "SendTrail")]
        (Act::Tick(id), _) => with(|state| if !state.ticked.remove(&id) { state.ticked.insert(id); }),
        #[cfg(plugin = "SendTrail")]
        (Act::DeleteTicked, _) => {
            let ticked = with(|state| state.ticked.clone());
            delete_mine(ticked.into_iter().collect()).await?;
        }
        #[cfg(plugin = "ScheduledMessages")]
        (Act::Cancel(at), _) => {
            let mut all = live::schedule();
            all.retain(|(when, ..)| *when != at);
            live::keep_schedule(&all);
            scheduled().await;
        }
        #[cfg(plugin = "ThemeLibrary")]
        (Act::Theme(id), _) => crate::looks::choose(&id).await,
        #[cfg(plugin = "ThemeLibrary")]
        (Act::NoTheme, _) => crate::looks::unchoose(),
        #[cfg(plugin = "SecureBookmarks")]
        (Act::Unlock(adding), Some(password)) => unlock(&password, adding)?,
        #[cfg(plugin = "SecureBookmarks")]
        (Act::Lock, _) => {
            with(|state| state.vault = None);
            pages::close();
        }
        #[cfg(plugin = "SecureBookmarks")]
        (Act::Forget(at), _) => {
            let mut all = kept_bookmarks();
            if at < all.len() {
                all.remove(at);
            }
            keep_bookmarks(&all);
            bookmarks(None);
        }
        #[cfg(plugin = "CustomUserColors")]
        (Act::UserColor(user), Some(value)) => {
            if value.trim().is_empty() {
                with(|state| state.user_colors.remove(&user));
            } else {
                let color = reading::hex(&value).ok_or("Write a color like #05AFFF")?;
                with(|state| state.user_colors.insert(user, format!("#{color:06X}")));
            }
            marks::keep_words("user-colors", &with(|state| state.user_colors.clone()));
            state::redraw(F::CustomUserColors, Some(user));
            pages::close();
        }
        #[cfg(plugin = "Timezones")]
        (Act::Zone(user), Some(zone)) => {
            if zone.trim().is_empty() {
                with(|state| state.zones.remove(&user));
            } else {
                reading::zone(&zone).ok_or("Write it like +2, -5 or +5:30")?;
                with(|state| state.zones.insert(user, zone.trim().to_owned()));
            }
            marks::keep_words("zones", &with(|state| state.zones.clone()));
            state::redraw(F::Timezones, Some(user));
            pages::close();
        }
        #[cfg(plugin = "SilentEdit")]
        (Act::Edit { channel, id }, Some(new)) => {
            if new.trim().is_empty() {
                return Err("The message is empty".to_owned());
            }
            pages::close();
            // The new one first, so that a refusal loses nothing.
            send::say(channel, &new).await?;
            net::write(WriteMethod::Delete, format!("/channels/{channel}/messages/{id}"), None).await?;
        }
        #[cfg(plugin = "BetterBlockedUsers")]
        (Act::BlockedSearch, Some(search)) => more::blocked(&search).await,
        #[cfg(plugin = "BetterBlockedUsers")]
        (Act::Unblock(user), _) => {
            more::unblock(user).await?;
            pages::close();
        }
        #[cfg(plugin = "VoiceChannelLog")]
        (Act::ClearLog, _) => {
            with(|state| state.log.clear());
            pages::close();
        }
        _ => {}
    }
    Ok(())
}

pub async fn scheduled() {
    let mut items = Vec::new();
    for (at, channel, text) in live::schedule() {
        let wait = at.saturating_sub(host::now()) / 1000;
        items.push(Item::Row(format!("In {}, to {}: {}", reading::lasting(wait), state::channel(channel).await.0, short(&text, 200)), vec![("Cancel", Act::Cancel(at))]));
    }
    if items.is_empty() {
        items.push(Item::Line("Nothing is scheduled.".to_owned()));
    }
    pages::open("Scheduled Messages", items);
}

pub async fn trail() {
    with(|state| state.ticked.clear());
    let mine = with(|state| state.mine.clone());
    let mut items = vec![Item::Row("What you sent since Discord started.".to_owned(), vec![("Delete Ticked", Act::DeleteTicked)])];
    for seen in mine.iter().rev().take(200) {
        items.push(Item::Tick(format!("{}: {}", state::channel(seen.channel).await.0, short(&seen.text, 150)), Act::Tick(seen.id)));
    }
    pages::open("Sent Messages", items);
}

pub fn people() {
    let kept = state::kept("people").map(|kept| kept.entries()).unwrap_or_default();
    let mut all: Vec<(u64, u64, String, String)> = kept.into_iter().filter_map(|(user, entry)| Some((id(&entry, "last")?, id(&entry, "channel")?, word(&entry, "name")?, user))).collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    let mut items = vec![Item::Line("Everyone who wrote to you directly since this was turned on. The list stays on this computer.".to_owned())];
    for (last, channel, name, user) in all {
        let ago = host::now().saturating_sub(reading::made(last)) / 1000;
        items.push(Item::Row(format!("{name}, {} ago", reading::lasting(ago)), vec![("Open", Act::Go(None, channel, Some(last))), ("Copy Mention", Act::Copy(format!("<@{user}>")))]));
    }
    pages::open("People", items);
}

pub fn voice_log() {
    let mut items = vec![Item::Row("Your voice channels since Discord started.".to_owned(), vec![("Clear", Act::ClearLog)])];
    items.extend(with(|state| state.log.iter().rev().cloned().map(Item::Line).collect::<Vec<_>>()));
    pages::open("Voice Log", items);
}

/// QuickReply: `step` 1 goes to an earlier message, -1 to a later one.
pub async fn quick(step: isize, edit: bool) -> Done {
    let channel = ui::current_place().channel.ok_or("No channel is open")?;
    let me = me();
    let known = with(|state| state.quick.0 == channel && !state.quick.1.is_empty());
    if !known {
        let list = net::read(&format!("/channels/{channel}/messages?limit=50")).await?;
        let list = list.items().iter().filter_map(|message| Some((id(message, "id")?, message.get("author").and_then(|author| id(&author, "id")) == Some(me)))).collect();
        with(|state| state.quick = (channel, list, usize::MAX));
    }
    // Messages that came since go first.
    let target = with(|state| {
        let newest = state.quick.1.iter().map(|(id, _)| *id).max().unwrap_or(0);
        let new: Vec<(u64, bool)> = state.recent.get(&channel).map(|list| list.iter().rev().filter(|seen| seen.id > newest).map(|seen| (seen.id, seen.author == me)).collect()).unwrap_or_default();
        if !new.is_empty() {
            state.quick.1.splice(0..0, new);
            state.quick.2 = usize::MAX;
        }
        if edit {
            return state.quick.1.iter().find(|(_, mine)| *mine).map(|(id, _)| *id);
        }
        let next = if state.quick.2 == usize::MAX { 0 } else { state.quick.2.saturating_add_signed(step) };
        let next = next.min(state.quick.1.len().saturating_sub(1));
        state.quick.2 = next;
        state.quick.1.get(next).map(|(id, _)| *id)
    });
    let target = target.ok_or("There is no message to use")?;
    ui::start_gesture(target, if edit { Gesture::Edit } else { Gesture::Reply }).map_err(|_| "That message isn't on screen".to_owned())
}

/// Reads the text of a locked message and shows it.
pub async fn open_locked(at: u64) {
    let content = find_message(at).await.and_then(|message| message.content()).unwrap_or_default();
    send::open(at, &content).await;
}

/// What the user removed or left themself, so it isn't reported as a loss.
pub fn left(method: Method, path: &str) {
    let path = path.split('?').next().unwrap_or(path);
    let own = ["/users/@me/relationships/", "/users/@me/guilds/", "/channels/"].iter().find_map(|start| path.strip_prefix(start));
    if let (Method::Delete | Method::Put, Some(Ok(id))) = (method, own.map(str::parse)) {
        with(|state| state.parted.insert(id));
    }
}
