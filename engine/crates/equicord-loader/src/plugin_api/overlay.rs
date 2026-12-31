mod pictures;
mod scene;
pub(crate) use scene::vector;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::components::gpui::{self, Gpui};
use crate::components::plugin_modal::parse_color;
pub(crate) use scene::Pointer;
use scene::Node;

/// From the right end of the title bar's button row to the window's, measured on a signed-in window.
#[cfg(all(windows, target_arch = "x86_64"))]
const TITLE_ROW_RIGHT: f32 = 129.0;
static VIEW: AtomicU64 = AtomicU64::new(0);
static QUEUED: AtomicBool = AtomicBool::new(false);
static METRICS: Mutex<Option<(usize, [f32; 4])>> = Mutex::new(None);
static FRAMES: Mutex<BTreeMap<String, Arc<Vec<Drawn>>>> = Mutex::new(BTreeMap::new());

#[cfg(any(test, not(all(windows, target_arch = "x86_64"))))]
pub(crate) fn locate_cursor(image: &crate::utils::image::Image, viewport: usize) -> Result<usize, String> {
    use crate::utils::ops::{self, Op, Operand, Reg};

    let dispatch = crate::patches::middle_click_tweaks::locate_dispatch_event(image)?;
    let (_, end) = image.function_bounds(dispatch).ok_or("mouse dispatch has no bounds")?;
    let code = ops::code(image, dispatch, end);
    let mut copies = BTreeMap::new();
    for (i, ins) in code.iter().enumerate() {
        let Op::Store {
            src: Operand::Reg(src),
            mem,
            size,
            pair: None,
        } = ins.op
        else {
            continue;
        };
        let offset = mem.offset as usize;
        if src.0 < 32
            || matches!(mem.base, None | Some(Reg::SP))
            || !matches!(offset.checked_sub(viewport), Some(0x6b0 | 0x6b8 | 0x6c0))
        {
            continue;
        }
        let Some(load) = code[i.saturating_sub(10)..i]
            .iter()
            .rev()
            .find(|op| op.writes & src.bit() != 0)
        else {
            continue;
        };
        let Op::Load {
            dst,
            pair,
            mem: event,
            size: bytes,
        } = load.op
        else {
            continue;
        };
        if dst != src || bytes != size || !matches!(event.offset, 4 | 8) || matches!(event.base, None | Some(Reg::SP)) {
            continue;
        }
        if let (4, Some(y)) = (size, pair) {
            let Some(Op::Store {
                src: Operand::Reg(r),
                mem: next,
                size: 4,
                pair: None,
            }) = code.get(i + 1).map(|ins| ins.op)
            else {
                continue;
            };
            if r != y || next.base != mem.base || next.offset != mem.offset + 4 {
                continue;
            }
        } else if (size, pair) != (8, None) {
            continue;
        }
        *copies.entry(offset).or_insert(0) += 1;
    }
    copies.retain(|_, count| *count >= 3);
    if copies.len() > 1 {
        return Err(format!("mouse position: {} candidates", copies.len()));
    }
    copies.into_keys().next().ok_or_else(|| "mouse position missing".into())
}

enum Drawn {
    Item(Item),
    Node(Node),
}

impl Drawn {
    fn parse(value: &Value, count: &mut usize) -> Option<Self> {
        if value.get("width").is_some() {
            Node::parse(value, 0, count).map(Self::Node)
        } else {
            Item::parse(value).map(Self::Item)
        }
    }
}

struct Item {
    x: f32,
    y: f32,
    size: f32,
    opacity: f32,
    color: [f32; 4],
    round: bool,
    text: Option<String>,
    icon: Option<&'static str>,
    sprite: Option<(String, [f32; 4])>,
}

impl Item {
    fn parse(value: &Value) -> Option<Self> {
        let number = |v: &Value, min: f32, max: f32| {
            let n = v.as_f64()? as f32;
            (min..=max).contains(&n).then_some(n)
        };
        let icon = if value.get("icon").is_some() {
            if value.get("sprite").is_some() || value.get("text").is_some() {
                return None;
            }
            Some(Gpui.valid_icon(value)?)
        } else {
            None
        };
        let sprite = if let Some(sheet) = value.get("sprite") {
            let url = sheet["url"].as_str()?;
            if !url.starts_with("https://") || url.len() > 2048 {
                return None;
            }
            let columns = sheet["columns"].as_u64()?;
            let rows = sheet["rows"].as_u64()?;
            let column = sheet["column"].as_u64()?;
            let row = sheet["row"].as_u64()?;
            if columns > 32 || rows > 32 || column >= columns || row >= rows {
                return None;
            }
            Some((url.to_owned(), [columns, rows, column, row].map(|n| n as f32)))
        } else {
            None
        };
        Some(Self {
            x: number(&value["x"], -100000.0, 100000.0)?,
            y: number(&value["y"], -100000.0, 100000.0)?,
            size: number(&value["size"], 1.0, 512.0)?,
            opacity: number(&value["opacity"], 0.0, 1.0).unwrap_or(1.0),
            color: parse_color(value["color"].as_str(), [0.0, 0.0, 1.0, 1.0]),
            round: value["round"].as_bool().unwrap_or(false),
            text: value["text"].as_str().map(|s| s.chars().take(32).collect()),
            icon,
            sprite,
        })
    }
}

pub(crate) fn update(owner: &str, frame: &str) -> String {
    let answer = accept(owner, frame);
    if answer == "false" {
        static TOLD: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());
        if TOLD.lock().unwrap_or_else(|e| e.into_inner()).insert(owner.to_owned()) {
            crate::log(&format!("overlay: a picture of {owner} was refused"));
        }
        #[cfg(test)]
        tests::REFUSED.lock().unwrap().push(frame.to_owned());
    }
    answer
}

/// Each picture makes Discord draw its whole window again, so one that repeats does that once a second at most.
fn same_as_drawn(owner: &str, frame: &str) -> bool {
    static DRAWN: Mutex<BTreeMap<String, (String, Instant)>> = Mutex::new(BTreeMap::new());
    let mut drawn = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    if drawn.get(owner).is_some_and(|(last, at)| last == frame && at.elapsed() < Duration::from_secs(1)) {
        return true;
    }
    drawn.insert(owner.to_owned(), (frame.to_owned(), Instant::now()));
    false
}

#[test]
fn a_picture_that_repeats_is_not_drawn_again_at_once() {
    assert!(!same_as_drawn("OverlayTest", "[1]"));
    assert!(same_as_drawn("OverlayTest", "[1]"));
    assert!(!same_as_drawn("OverlayTest", "[2]"));
    assert!(!same_as_drawn("AnotherTest", "[2]"));
}

fn accept(owner: &str, frame: &str) -> String {
    #[cfg(test)]
    if let (true, Some([width, height])) = (frame.is_empty(), *tests::VIEWPORT.lock().unwrap()) {
        return json!({ "width": width, "height": height, "x": 0, "y": 0, "colors": {} }).to_string();
    }
    if frame.is_empty() {
        let metrics = *METRICS.lock().unwrap_or_else(|e| e.into_inner());
        return match metrics {
            Some((window, [width, height, x, y]))
                if window == Gpui::main_window() && super::notifications::card::focused() =>
            {
                json!({ "width": width, "height": height, "x": x, "y": y, "colors": scene::colors() }).to_string()
            }
            _ => "null".into(),
        };
    }
    if frame.len() > 131072 {
        return "false".into();
    }
    let Ok(values) = serde_json::from_str::<Vec<Value>>(frame) else {
        return "false".into();
    };
    if values.len() > 512 {
        return "false".into();
    }
    let mut count = 0;
    let Some(items) = values
        .iter()
        .map(|value| Drawn::parse(value, &mut count))
        .collect::<Option<Vec<_>>>()
    else {
        return "false".into();
    };
    #[cfg(any(
        all(any(windows, target_os = "linux"), target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    ))]
    if owner == "CursorBuddy" && items.is_empty() {
        gpui::surface_offset::set_cursor_buddy_offset(0, 0);
    }
    {
        let mut frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
        if items.is_empty() {
            if frames.remove(owner).is_none() {
                return "true".into();
            }
        } else {
            let known = frames.insert(owner.to_owned(), Arc::new(items)).is_some();
            if same_as_drawn(owner, frame) && known {
                return "true".into();
            }
        }
    }
    if VIEW.load(Ordering::Acquire) != 0 && !QUEUED.swap(true, Ordering::AcqRel) {
        if super::notifications::on_app(|app| {
            QUEUED.store(false, Ordering::Release);
            Gpui::notify_view(app, VIEW.load(Ordering::Acquire));
        })
        .is_ok()
        {
            #[cfg(all(windows, target_arch = "x86_64"))]
            gpui::surface_hooks::redraw_surfaces();
        } else {
            QUEUED.store(false, Ordering::Release);
        }
    }
    "true".into()
}

/// Notes once that the main window is up but could not be measured, since nothing a plugin draws over it shows then.
#[cfg(all(windows, target_arch = "x86_64"))]
pub(crate) fn no_window<T>() -> Option<T> {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if Gpui::main_window() != 0 && gpui::is_ready() && !TOLD.swap(true, Ordering::Relaxed) {
        crate::log("overlay: a title bar was drawn without the main window's size, plugins can't draw over it");
    }
    None
}

pub(crate) fn render(window: usize, view: u64, metrics: [f32; 4]) -> Option<[u64; 4]> {
    let main = Gpui::main_window();
    if window == 0 || view == 0 || main != 0 && window != main {
        return None;
    }
    VIEW.store(view, Ordering::Release);
    *METRICS.lock().unwrap_or_else(|e| e.into_inner()) = Some((window, metrics));
    if main == 0 {
        return None;
    }
    let frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if frames.is_empty() {
        return None;
    }
    static TOLD: AtomicBool = AtomicBool::new(false);
    if !TOLD.swap(true, Ordering::Relaxed) {
        let owners: Vec<_> = frames.keys().map(String::as_str).collect();
        crate::log(&format!("overlay: first drawing for {} on {}x{}", owners.join(", "), metrics[0], metrics[1]));
    }
    scene::note_colors(gpui::render_app() as usize);
    let g = Gpui;
    let position = |style: gpui::locate::Style, x, y| {
        style.put(style.layout.position, 1u8);
        style.px::<1>(style.layout.inset, y);
        style.px::<1>(style.layout.inset + 24, x);
    };
    let mut layer = g.style(g.div(), |style| {
        style.px::<1>(style.layout.size, metrics[0]);
        style.px::<1>(style.layout.size + 8, metrics[1]);
        style.put(style.layout.overflow, [2u8; 2]);
        // The layer hangs in the title bar's button row, which only reaches from the buttons to the window's own.
        // Measured from the row's left it starts near the window's right edge, so nothing on it is seen.
        #[cfg(all(windows, target_arch = "x86_64"))]
        {
            style.put(style.layout.position, 1u8);
            style.px::<1>(style.layout.inset, 0.0);
            style.px::<1>(style.layout.inset + 8, -TITLE_ROW_RIGHT);
        }
        #[cfg(not(all(windows, target_arch = "x86_64")))]
        position(style, 0.0, 0.0);
    });
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    {
        layer = g.child(layer, super::notifications::card::animation_tick(&g, view));
    }
    for drawn in frames.values().flat_map(|items| items.iter()) {
        let item = match drawn {
            Drawn::Item(item) => item,
            Drawn::Node(node) => {
                layer = g.child(layer, node.build(&g));
                continue;
            }
        };
        let size = item.size;
        let node = if let Some((url, [cols, rows, col, row])) = &item.sprite {
            let image = g.style(g.wide_image(url, cols * size, rows * size), |style| {
                position(style, -col * size, -row * size);
            });
            g.child(g.div(), image)
        } else if let Some(icon) = item.icon {
            g.hover_icon(icon, size, item.color, item.color)
        } else if let Some(text) = &item.text {
            g.text(text, size, 400.0, item.color)
        } else {
            g.style(g.div(), |style| {
                style.background(item.color);
                if item.round {
                    style.px::<4>(style.layout.corner_radii, size / 2.0);
                }
            })
        };
        let node = g.style(node, |style| {
            if item.text.is_none() {
                style.px::<2>(style.layout.size, size);
            }
            if item.sprite.is_some() {
                style.put(style.layout.overflow, [2u8; 2]);
            }
            style.put(style.layout.opacity, 1u32);
            style.put(style.layout.opacity + 4, item.opacity);
            position(style, item.x, item.y);
        });
        layer = g.child(layer, node);
    }
    g.deferred(layer)
}

/// Tells the plugins that drew a box with `mouse` about presses and moves over it, in the coordinates they draw in.
pub(crate) fn pointer(window: usize, kind: Pointer, position: [f32; 2]) {
    if VIEW.load(Ordering::Acquire) == 0 || window != Gpui::main_window() {
        return;
    }
    let scale = gpui::locate::zoom();
    let point = position.map(|n| n / scale);
    let owners: Vec<(String, bool)> = {
        let frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
        let boxes = |items: &[Drawn]| {
            let mut boxes = items.iter().filter_map(|drawn| match drawn {
                Drawn::Node(node) if node.mouse => Some(node.contains(point)),
                _ => None,
            });
            boxes.clone().next().is_some().then(|| boxes.any(|over| over))
        };
        frames
            .iter()
            .filter_map(|(owner, items)| Some((owner.clone(), boxes(items)?)))
            .collect()
    };
    if owners.is_empty() {
        return;
    }
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let now = START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u32;
    let Some(event) = scene::pointer_event(kind, owners.iter().any(|(_, over)| *over), now) else {
        return;
    };
    let data = json!({ "type": event, "x": point[0], "y": point[1] });
    crate::bridge::dispatch_event("equicord:overlay-pointer", data);
}

#[cfg(all(test, feature = "quickjs"))]
pub(crate) fn has_frame(owner: &str) -> bool {
    FRAMES.lock().unwrap().contains_key(owner)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) static VIEWPORT: Mutex<Option<[u32; 2]>> = Mutex::new(None);
    pub(crate) static REFUSED: Mutex<Vec<String>> = Mutex::new(Vec::new());

    #[test]
    fn locates_overlay_cursor() {
        use crate::utils::pins::{Offset, Pins};

        for variable in ["EQUICORD_TEST_PE", "EQUICORD_TEST_ELF", "EQUICORD_TEST_MACHO"] {
            let Some((_memory, image)) = crate::utils::image::testing::load(variable) else {
                continue;
            };
            if variable == "EQUICORD_TEST_PE" && !image.arm64 {
                continue;
            }
            let viewport = crate::plugin_api::notifications::card::locate_viewport(&image).unwrap();
            let offset = locate_cursor(&image, viewport).unwrap_or_else(|err| panic!("{variable}: {err}"));
            assert!(locate_cursor(&image, viewport + 1).is_err());
            Pins::open(&image, "overlay").pin("cursor_offset", Offset(offset));
        }
    }

    #[test]
    fn overlay_rejects_a_bad_frame_without_replacing_the_previous_one() {
        let owner = "TestOverlayBounds";
        assert_eq!(update(owner, r#"[{"x":-2,"y":15,"size":32}]"#), "true");
        assert_eq!(update(owner, r#"[{"x":0,"y":0,"size":0}]"#), "false");
        assert_eq!(
            update(owner, &json!(vec![json!({"x":0,"y":0,"size":1}); 513]).to_string()),
            "false"
        );
        assert!(matches!(&FRAMES.lock().unwrap()[owner][0], Drawn::Item(item) if item.x == -2.0));
        update(owner, "[]");
    }

    #[test]
    fn overlay_snowflakes_accept_only_bundled_frames() {
        for shape in 0..3 {
            for frame in 0..12 {
                let path = format!("equicord/snowfall/{shape}-{frame}.svg");
                let item = json!({"x":0,"y":0,"size":18,"icon":path});
                assert_eq!(Item::parse(&item).unwrap().icon, Some(path.as_str()));
            }
        }
        for icon in [
            "equicord/snowfall/1-12.svg",
            "https://example.org/icon.svg",
            "../local.svg",
        ] {
            assert!(Item::parse(&json!({"x":0,"y":0,"size":18,"icon":icon})).is_none());
        }
    }

    #[test]
    fn overlay_sprites_must_fit_the_sheet() {
        let mut item = json!({"x":2,"y":3,"size":32,"sprite":{
            "url":"https://example.org/sheet.png","columns":8,"rows":4,"column":7,"row":3
        }});
        assert!(Item::parse(&item).is_some());
        item["sprite"]["row"] = json!(4);
        assert!(Item::parse(&item).is_none());
    }
}
