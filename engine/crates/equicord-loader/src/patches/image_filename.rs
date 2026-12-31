//! ImageFilename: the native tooltip of a picture in a message is its file name, or the link of a GIF.

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use super::locate::{functions_referencing, x86_entry};
use crate::api::{settings_model, state};
use crate::plugin_api::member_list_decorators::rows::with_tooltip;
use crate::plugin_api::message_decorations::rendered_channel;
use crate::plugins::natives;
use crate::utils::hook::Hook;
use crate::utils::image::{Callees, Image};

static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static ATTACHMENTS: OnceLock<usize> = OnceLock::new();

thread_local! {
    /// The message whose pictures are drawn.
    pub(crate) static MESSAGE: Cell<u64> = const { Cell::new(0) };
}

#[repr(C)]
struct Tile {
    has_attachment: u32,
    attachment: u64,
    _context: [usize; 2],
    message: *const u64,
}

fn title(src: &str) -> Option<String> {
    let rest = src.strip_prefix("https://").or_else(|| src.strip_prefix("http://"))?;
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let path = &path[..path.find(['?', '#']).unwrap_or(path.len())];
    let gif = ["tenor.com", "giphy.com", "imgur.com"]
        .iter()
        .any(|gif| host == *gif || host.strip_suffix(gif).is_some_and(|sub| sub.ends_with('.')));
    let picture = path.rsplit_once('.').is_some_and(|(_, kind)| {
        ["png", "jpg", "jpeg", "gif", "webp", "avif"]
            .iter()
            .any(|known| kind.eq_ignore_ascii_case(known))
    });
    if !gif && !picture || host.contains('@') {
        return None;
    }
    if gif || settings_model::get_or("plugins.ImageFilename.showFullUrl", false) {
        return Some(src.to_owned());
    }
    path.rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

fn message(id: u64) -> Option<Value> {
    if id == 0 || !settings_model::get_or("plugins.ImageFilename.enabled", false) {
        return None;
    }
    let message = state::query("message", &rendered_channel(id)?.to_string(), &id.to_string());
    message.is_object().then_some(message)
}

/// The message itself and what it forwards.
fn parts<'a>(message: &'a Value) -> impl Iterator<Item = &'a Value> {
    let forwarded = message["message_snapshots"].as_array().into_iter().flatten();
    std::iter::once(message).chain(forwarded.map(|part| &part["message"]))
}

fn attachment_title(message: &Value, attachment: u64) -> Option<String> {
    let id = attachment.to_string();
    let file = parts(message)
        .filter_map(|part| part["attachments"].as_array())
        .flatten()
        .find(|file| file["id"] == id)?;
    title(file["url"].as_str()?)
}

/// Discord doesn't say which embed a tile is for, so only a message with one picture in its embeds gets a name.
fn embed_title(message: &Value) -> Option<String> {
    let mut pictures = parts(message)
        .filter_map(|part| part["embeds"].as_array())
        .flatten()
        .filter(|embed| embed["image"].is_object() || embed["thumbnail"].is_object() || embed["video"].is_object());
    let (Some(embed), None) = (pictures.next(), pictures.next()) else {
        return None;
    };
    let picture = || {
        let media = if embed["image"].is_object() {
            &embed["image"]
        } else {
            &embed["thumbnail"]
        };
        title(media["url"].as_str()?)
    };
    embed["url"].as_str().and_then(title).or_else(picture)
}

extern "C-unwind" fn tile(node: usize, tile: *const Tile) -> usize {
    // SAFETY: the caller keeps the tile and the message ID it points to on its stack for the call.
    let (attachment, shown) = unsafe {
        let tile = &*tile;
        let shown = if tile.message.is_null() { 0 } else { tile.message.read() };
        ((tile.has_attachment == 1).then_some(tile.attachment), shown)
    };
    // SAFETY: set before the entry is patched.
    let original: extern "C-unwind" fn(usize, *const Tile) -> usize =
        unsafe { std::mem::transmute(TRAMPOLINE.load(Ordering::Acquire)) };
    let node = original(node, tile);
    match attachment.and_then(|id| attachment_title(&message(shown)?, id)) {
        // SAFETY: the tile returns the owned node, and the tooltip setter gives it back.
        Some(name) => unsafe { with_tooltip(node, &name) },
        None => node,
    }
}

/// Called for the tiles of embeds, whose function has no word for the picture.
pub(crate) unsafe fn embed_tile(node: usize) -> usize {
    match message(MESSAGE.get()).as_ref().and_then(embed_title) {
        Some(name) => with_tooltip(node, &name),
        None => node,
    }
}

/// Whether the call at this place is in the function that draws attachments, which has their names itself.
pub(crate) fn draws_attachments(image: &Image, site: usize) -> bool {
    image
        .function_start(site)
        .zip(ATTACHMENTS.get())
        .is_some_and(|(function, tile)| image.callees(function, Callees::CALLS).contains(tile))
}

fn locate(image: &Image) -> Result<usize, String> {
    let found: Vec<usize> = functions_referencing(image, b"attachments:media").into_iter().collect();
    let [tile] = found[..] else {
        return Err(format!("attachment tile not unique ({} matches)", found.len()));
    };
    x86_entry(image, tile, 2)
}

pub fn install(image: &Image) -> String {
    let at = match locate(image) {
        Ok(at) => at,
        Err(error) => return format!("ImageFilename: {error}"),
    };
    // SAFETY: locate checked that the tile function takes the two arguments the detour forwards.
    if let Err(error) = unsafe { Hook::install(at, tile as *const () as usize, &TRAMPOLINE) } {
        return format!("ImageFilename: hook failed: {error}");
    }
    let _ = ATTACHMENTS.set(at);
    natives::register("imageTooltips", |_| Ok(true.into()));
    format!("ImageFilename: hooked at {:#x}", at - image.base)
}

#[test]
fn image_filename_names_pictures_and_links_gifs() {
    use serde_json::json;

    let _lock = settings_model::tests::LOCK.lock().unwrap_or_else(|e| e.into_inner());
    settings_model::remove("plugins.ImageFilename.showFullUrl");
    let cdn = "https://cdn.discordapp.com/attachments/1/2/cat.PNG?ex=1";
    assert_eq!(title(cdn).as_deref(), Some("cat.PNG"));
    assert_eq!(title("https://cdn.discordapp.com/attachments/1/2/cat.mp4"), None);
    assert_eq!(
        title("https://tenor.com/view/cat-1").as_deref(),
        Some("https://tenor.com/view/cat-1")
    );
    assert_eq!(title("https://nottenor.com/view/cat-1"), None);
    let message = json!({"attachments": [{"id": "2", "url": cdn}], "message_snapshots": [{"message":
        {"attachments": [{"id": "3", "url": "https://a.b/dog.webp"}]}}]});
    assert_eq!(attachment_title(&message, 2).as_deref(), Some("cat.PNG"));
    assert_eq!(attachment_title(&message, 3).as_deref(), Some("dog.webp"));
    assert_eq!(attachment_title(&message, 4), None);
    let gif = json!({"url": "https://media.giphy.com/x", "thumbnail": {"url": "https://media.giphy.com/x.gif"}});
    let picture = json!({"image": {"url": "https://a.b/c/one.jpg"}});
    assert_eq!(
        embed_title(&json!({"embeds": [gif]})).as_deref(),
        Some("https://media.giphy.com/x")
    );
    assert_eq!(embed_title(&json!({"embeds": [picture]})).as_deref(), Some("one.jpg"));
    assert_eq!(embed_title(&json!({"embeds": [gif, picture]})), None);
}

#[test]
fn image_filename_locates_the_attachment_tile() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    crate::utils::pins::Pins::open(&image, "image_filename").address("tile", locate(&image).unwrap());
}
