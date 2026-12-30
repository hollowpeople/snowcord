//! Boxes a plugin lays out itself: nested, clipped, bordered, with CSS shadows, pictures, vector paths and text.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use serde_json::{Value, json};

use super::pictures::{self, Rgba, Shadow};
use crate::components::gpui::{self, Div, Gpui, SharedString};
use crate::components::plugin_modal::hex_to_hsla;

const DEEPEST: usize = 12;
/// Theme colours handed to plugins, so they can mix them the way CSS does. A name Phoenix lacks is left out.
const TOKENS: [&str; 16] = [
    "background-floating",
    "background-mod-strong",
    "background-mod-subtle",
    "background-modifier-hover",
    "background-surface-high",
    "background-surface-higher",
    "border-strong",
    "border-subtle",
    "header-primary",
    "interactive-hover",
    "interactive-normal",
    "interactive-text-default",
    "interactive-text-hover",
    "text-default",
    "text-muted",
    "text-strong",
];
static COLORS: Mutex<Vec<(&str, u32)>> = Mutex::new(Vec::new());

pub(super) struct Node {
    rect: [f32; 4],
    opacity: f32,
    background: Option<[f32; 4]>,
    radius: f32,
    border: Option<(f32, [f32; 4])>,
    clip: bool,
    paint: Paint,
    children: Vec<Node>,
    pub(super) mouse: bool,
}

enum Paint {
    None,
    Image(String),
    Shadow(String, pictures::Slices),
    /// The picture and how much larger than the box its square is.
    Tilted(String, f32),
    Vector(&'static str, [f32; 4]),
    Text {
        text: String,
        size: f32,
        weight: f32,
        color: [f32; 4],
        center: bool,
    },
}

fn number(value: &Value, min: f32, max: f32) -> Option<f32> {
    let n = value.as_f64()? as f32;
    (min..=max).contains(&n).then_some(n)
}

fn rgba(value: &Value) -> Option<Rgba> {
    let hex = value.as_str()?.strip_prefix('#')?;
    let packed = u32::from_str_radix(hex, 16).ok()?;
    let packed = match hex.len() {
        6 => packed << 8 | 0xff,
        8 => packed,
        _ => return None,
    };
    Some(packed.to_be_bytes().map(|c| f32::from(c) / 255.0))
}

fn color(value: &Value) -> Option<[f32; 4]> {
    hex_to_hsla(value.as_str()?)
}

fn https(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|url| url.starts_with("https://") && url.len() <= 2048)
}

fn stops(value: &Value) -> Option<Vec<(Rgba, f32)>> {
    let stops = value.as_array().filter(|stops| (2..=8).contains(&stops.len()))?;
    stops
        .iter()
        .map(|stop| Some((rgba(&stop[0])?, number(&stop[1], 0.0, 1.0)?)))
        .collect()
}

/// Serves an SVG file made of one plugin's own path data. GPUI keeps the asset path for good, so the text is bounded.
pub(crate) fn vector(body: &str, view_box: &str) -> Option<&'static str> {
    use std::hash::{Hash, Hasher};

    if view_box.len() > 64 || view_box.contains(['"', '<', '&']) || body.len() > 16_384 || body.contains(['<', '&']) && !body.starts_with('<') || body.contains("href") {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    body.hash(&mut hasher);
    view_box.hash(&mut hasher);
    let path = format!("equicord/overlay/vector-{:016x}.svg", hasher.finish());
    let known = crate::components::artwork::served(&path);
    let path = gpui::interned_asset(&path).ok()?;
    if !known {
        let shape = if body.starts_with('<') {
            body.to_owned()
        } else {
            format!("<path d=\"{}\"/>", body.replace('"', ""))
        };
        let file =
            format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{view_box}\" fill=\"#fff\">{shape}</svg>");
        crate::components::artwork::add(path, file.into_bytes());
    }
    Some(path)
}

impl Node {
    pub(super) fn parse(value: &Value, depth: usize, count: &mut usize) -> Option<Self> {
        *count += 1;
        if depth > DEEPEST || *count > 512 {
            return None;
        }
        let near = |key: &str| number(&value[key], -100_000.0, 100_000.0);
        let side = |key: &str| number(&value[key], 0.0, 16_384.0);
        let rect = [near("x")?, near("y")?, side("width")?, side("height")?];
        let radius = number(&value["radius"], 0.0, 1000.0).unwrap_or(0.0);
        let size = [rect[2], rect[3]];
        let paint = if let Some(url) = value.get("image") {
            Paint::Image(https(url)?.to_owned())
        } else if let Some(shadows) = value.get("shadow") {
            let shadows = shadows.as_array().filter(|list| list.len() <= 8)?;
            let shadows = shadows
                .iter()
                .map(|s| {
                    Some(Shadow {
                        color: rgba(&s["color"])?,
                        offset: [
                            number(&s["x"], -64.0, 64.0).unwrap_or(0.0),
                            number(&s["y"], -64.0, 64.0).unwrap_or(0.0),
                        ],
                        blur: number(&s["blur"], 0.0, 64.0).unwrap_or(0.0),
                        spread: number(&s["spread"], -16.0, 16.0).unwrap_or(0.0),
                        inset: s["inset"].as_bool().unwrap_or(false),
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            // A moving box names the nearest height it wants drawn, and the picture stretches to the rest.
            let drawn = number(&value["drawnHeight"], 1.0, 600.0).unwrap_or(size[1].min(600.0));
            pictures::shadow_picture(drawn, radius, &shadows)
                .map_or(Paint::None, |path| Paint::Shadow(path, pictures::slices(radius, &shadows)))
        } else if let Some(conic) = value.get("conic") {
            let degrees = number(&conic["degrees"], -3600.0, 3600.0)?;
            pictures::conic_picture(size, degrees, &stops(&conic["stops"])?).map_or(Paint::None, Paint::Image)
        } else if let Some(linear) = value.get("linear") {
            let degrees = number(&linear["degrees"], -3600.0, 3600.0)?;
            pictures::linear_picture(size, degrees, &stops(&linear["stops"])?).map_or(Paint::None, Paint::Image)
        } else if let Some(cover) = value.get("cover") {
            let url = https(&cover["url"])?;
            let degrees = number(&cover["degrees"], -360.0, 360.0)?;
            let drawn = number(&cover["size"], 1.0, 512.0)?;
            // The upright download shows until the turned copy is drawn.
            pictures::cover_picture(url, drawn, degrees, radius).map_or_else(
                || Paint::Image(url.to_owned()),
                |path| Paint::Tilted(path, pictures::tilted_side(drawn) / drawn),
            )
        } else if let Some(body) = value["path"].as_str() {
            Paint::Vector(vector(body, "0 0 24 24")?, color(&value["color"])?)
        } else if let Some(text) = value["text"].as_str() {
            Paint::Text {
                text: text.chars().take(512).map(|c| if c.is_control() { ' ' } else { c }).collect(),
                size: number(&value["fontSize"], 1.0, 128.0)?,
                weight: number(&value["fontWeight"], 100.0, 900.0).unwrap_or(400.0),
                color: color(&value["color"])?,
                center: value["center"].as_bool().unwrap_or(false),
            }
        } else {
            Paint::None
        };
        let children = match value["children"].as_array() {
            Some(children) => children
                .iter()
                .map(|child| Self::parse(child, depth + 1, count))
                .collect::<Option<_>>()?,
            None => Vec::new(),
        };
        Some(Self {
            rect,
            opacity: number(&value["opacity"], 0.0, 1.0).unwrap_or(1.0),
            background: color(&value["background"]),
            radius,
            border: number(&value["borderWidth"], 0.1, 64.0).zip(color(&value["borderColor"])),
            clip: value["clip"].as_bool().unwrap_or(false),
            paint,
            children,
            mouse: value["mouse"].as_bool().unwrap_or(false),
        })
    }

    pub(super) fn contains(&self, [x, y]: [f32; 2]) -> bool {
        let [left, top, width, height] = self.rect;
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }

    pub(super) fn build(&self, g: &Gpui) -> Div {
        let [_, _, width, height] = self.rect;
        let place = |style: &gpui::locate::Style, [x, y, w, h]: [f32; 4]| {
            style.put(style.layout.position, 1u8);
            style.px::<1>(style.layout.inset, y);
            style.px::<1>(style.layout.inset + 24, x);
            style.px::<1>(style.layout.size, w);
            style.px::<1>(style.layout.size + 8, h);
        };
        let mut node = match &self.paint {
            Paint::Text { text, size, weight, color, center } => {
                let line = g.style(g.text(text, *size, *weight, *color), |style| {
                    style.px::<1>(style.layout.line_height, if *center { size * 1.25 } else { height });
                    style.put(style.layout.white_space, 1u8);
                    if !*center {
                        style.put(style.layout.overflow, [2u8; 2]);
                        style.put(style.layout.text_overflow, 0u64);
                        style.put(style.layout.text_overflow + 8, SharedString::new("\u{2026}"));
                    }
                });
                if *center { g.center(line) } else { line }
            }
            _ => g.div(),
        };
        node = g.style(node, |style| {
            place(&style, self.rect);
            if let Some(color) = self.background {
                style.background(color);
            }
            if self.radius > 0.0 {
                style.px::<4>(style.layout.corner_radii, self.radius);
            }
            if let Some((width, color)) = self.border {
                style.px::<4>(style.layout.border_widths, width);
                style.put(style.layout.border_color, 1u32);
                style.put(style.layout.border_color + 4, color);
            }
            if self.clip {
                style.put(style.layout.overflow, [2u8; 2]);
            }
            if self.opacity < 1.0 {
                style.put(style.layout.opacity, 1u32);
                style.put(style.layout.opacity + 4, self.opacity);
            }
        });
        match &self.paint {
            Paint::None | Paint::Text { .. } => {}
            Paint::Image(asset) => {
                let picture = g.style(g.filled_image(asset, [width, height], self.radius), |style| {
                    place(&style, [0.0, 0.0, width, height]);
                });
                node = g.child(node, picture);
            }
            Paint::Tilted(asset, larger) => {
                let side = width * larger;
                let out = (width - side) / 2.0;
                let picture = g.style(g.filled_image(asset, [side; 2], 0.0), |style| {
                    place(&style, [out, out, side, side]);
                });
                node = g.child(node, picture);
            }
            Paint::Vector(asset, color) => node = g.vector(node, asset, [width, height], *color),
            Paint::Shadow(asset, slices) => {
                // Left and right pieces keep their size and the plain middle repeats between them.
                let full = 2.0 * slices.corner + pictures::MIDDLE;
                let tall = height + 2.0 * slices.reach;
                let outer = width + 2.0 * slices.reach;
                let corner = slices.corner.min(outer / 2.0);
                let mut piece = |left: f32, wide: f32, offset: f32| {
                    if wide <= 0.0 {
                        return;
                    }
                    let picture = g.style(g.filled_image(asset, [full, tall], 0.0), |style| {
                        place(&style, [offset, 0.0, full, tall]);
                    });
                    let window = g.style(g.child(g.div(), picture), |style| {
                        place(&style, [left - slices.reach, -slices.reach, wide, tall]);
                        style.put(style.layout.overflow, [2u8; 2]);
                    });
                    let whole = std::mem::replace(&mut node, g.div());
                    node = g.child(whole, window);
                };
                piece(0.0, corner, 0.0);
                for (left, wide) in tiles(corner, outer - corner) {
                    piece(left, wide, -slices.corner);
                }
                piece(outer - corner, corner, corner - full);
            }
        }
        for child in &self.children {
            node = g.child(node, child.build(g));
        }
        if self.mouse { g.block_mouse(node) } else { node }
    }
}

/// The pieces that cover `from..to`, none wider than the plain middle of a shadow picture.
fn tiles(from: f32, to: f32) -> impl Iterator<Item = (f32, f32)> {
    let count = ((to - from) / pictures::MIDDLE).ceil().max(0.0) as usize;
    (0..count).map(move |i| {
        let left = from + i as f32 * pictures::MIDDLE;
        (left, (to - left).min(pictures::MIDDLE))
    })
}

#[cfg(test)]
#[test]
fn shadow_tiles_leave_no_gap() {
    for to in [100.0, 164.0, 293.5, 700.0] {
        let mut at = 100.0;
        for (left, wide) in tiles(100.0, to) {
            assert_eq!(left, at);
            assert!(wide > 0.0 && wide <= pictures::MIDDLE);
            at += wide;
        }
        assert_eq!(at, to);
    }
}

pub(super) fn note_colors(app: usize) {
    let colors = TOKENS
        .iter()
        .filter_map(|&token| {
            // SAFETY: the overlay is built inside a native render that borrows this app.
            let [h, s, l, a] = unsafe { crate::components::theme_engine::active_token(app as *const _, token) }?;
            Some((token, hsla_to_rgba(h, s, l, a)))
        })
        .collect();
    *COLORS.lock().unwrap_or_else(|e| e.into_inner()) = colors;
}

fn hsla_to_rgba(h: f32, s: f32, l: f32, a: f32) -> u32 {
    let spread = s * l.min(1.0 - l);
    let channel = |n: f32| {
        let k = (n + h * 12.0) % 12.0;
        l - spread * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    u32::from_be_bytes([channel(0.0), channel(8.0), channel(4.0), a].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
}

pub(super) fn colors() -> Value {
    let colors = COLORS.lock().unwrap_or_else(|e| e.into_inner());
    colors
        .iter()
        .map(|(name, color)| ((*name).to_owned(), json!(format!("#{color:08x}"))))
        .collect::<serde_json::Map<_, _>>()
        .into()
}

static HOVERED: AtomicBool = AtomicBool::new(false);
static CAPTURED: AtomicBool = AtomicBool::new(false);
static LAST_MOVE: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Pointer {
    Down,
    Up,
    Move,
}

/// Which pointer event plugins get for a mouse input at a point that is or isn't over a `mouse` box.
pub(super) fn pointer_event(kind: Pointer, over: bool, now: u32) -> Option<&'static str> {
    let was_over = HOVERED.load(Ordering::Relaxed);
    let captured = CAPTURED.load(Ordering::Relaxed);
    match kind {
        Pointer::Down if over => {
            CAPTURED.store(true, Ordering::Relaxed);
            HOVERED.store(true, Ordering::Relaxed);
            Some("down")
        }
        Pointer::Up if captured => {
            CAPTURED.store(false, Ordering::Relaxed);
            HOVERED.store(over, Ordering::Relaxed);
            Some("up")
        }
        Pointer::Move if over || captured || was_over => {
            HOVERED.store(over, Ordering::Relaxed);
            if !over && !captured {
                return Some("leave");
            }
            // A 1000 Hz mouse would flood the plugin thread.
            if was_over && now.wrapping_sub(LAST_MOVE.load(Ordering::Relaxed)) < 7 {
                return None;
            }
            LAST_MOVE.store(now, Ordering::Relaxed);
            Some("move")
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_on_a_box_is_followed_until_it_ends_outside() {
        assert_eq!(pointer_event(Pointer::Move, false, 0), None);
        assert_eq!(pointer_event(Pointer::Up, true, 0), None);
        assert_eq!(pointer_event(Pointer::Move, true, 10), Some("move"));
        assert_eq!(pointer_event(Pointer::Move, true, 12), None);
        assert_eq!(pointer_event(Pointer::Down, true, 13), Some("down"));
        assert_eq!(pointer_event(Pointer::Move, false, 40), Some("move"));
        assert_eq!(pointer_event(Pointer::Up, false, 50), Some("up"));
        assert_eq!(pointer_event(Pointer::Move, false, 60), None);
        assert_eq!(pointer_event(Pointer::Down, false, 70), None);
    }

    #[test]
    fn nodes_are_checked_whole_and_colours_survive_the_round_trip() {
        let parse = |value: Value| Node::parse(&value, 0, &mut 0);
        let good = json!({"x":1,"y":2,"width":30,"height":10,"children":[{"x":0,"y":0,"width":3,"height":3,"path":"M0 0h4z","color":"#ffffff"}]});
        let node = parse(good.clone()).unwrap();
        assert!(node.contains([1.0, 2.0]) && !node.contains([31.0, 2.0]));
        assert_eq!(node.children.len(), 1);
        for bad in [
            json!({"image":"http://example.org/a.png"}),
            json!({"path":"<image href=\"https://example.org\"/>","color":"#ffffff"}),
            json!({"children":[{"x":0}]}),
        ] {
            let mut value = good.clone();
            value.as_object_mut().unwrap().extend(bad.as_object().unwrap().clone());
            assert!(parse(value).is_none());
        }
        for hex in ["#5865f2ff", "#23a55a80", "#ffffff0d", "#2b2b2bff"] {
            let [h, s, l, a] = hex_to_hsla(hex).unwrap();
            assert_eq!(format!("#{:08x}", hsla_to_rgba(h, s, l, a)), hex);
        }
    }
}
