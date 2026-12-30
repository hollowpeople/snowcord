//! Nodes that take their whole look from the plugin: flex boxes, styled text and SVG shapes, laid out like CSS.

use serde_json::Value;

use super::gpui::{Div, Gpui, SharedString, Style};
use super::plugin_modal::{hex_to_hsla, parse_color};

const TEXT: [f32; 4] = [0.0, 0.0, 0.875, 1.0];
const CODE_FONT: &str = "Consolas";

fn number(value: &Value) -> Option<f32> {
    value.as_f64().map(|n| n as f32).filter(|n| n.abs() <= 16_384.0)
}

fn color(value: &Value) -> Option<[f32; 4]> {
    hex_to_hsla(value.as_str()?)
}

/// A number is pixels, `"50%"` a share of the parent.
fn length(style: &Style, at: usize, value: &Value) {
    if let Some(px) = number(value) {
        style.px::<1>(at, px);
    } else if let Some(share) = value.as_str().and_then(|text| text.strip_suffix('%')?.parse::<f32>().ok()) {
        style.put(at, (u64::from((share.clamp(0.0, 1000.0) / 100.0).to_bits()) << 32) | 2);
    }
}

/// Top, right, bottom, left.
fn sides(style: &Style, at: usize, value: &Value) {
    for (index, side) in value.as_array().into_iter().flatten().take(4).enumerate() {
        length(style, at + index * 8, side);
    }
}

/// GPUI's `AlignItems`, which counts differently from `AlignContent` after `center`.
fn align_items(value: &Value) -> Option<u8> {
    Some(match value.as_str()? {
        "start" => 2,
        "end" => 3,
        "center" => 4,
        "baseline" => 5,
        "stretch" => 6,
        _ => return None,
    })
}

/// GPUI's `AlignContent`, for the direction the children run in.
fn justify(value: &Value) -> Option<u8> {
    Some(match value.as_str()? {
        "start" => 2,
        "end" => 3,
        "center" => 4,
        "stretch" => 5,
        "between" => 6,
        "evenly" => 7,
        "around" => 8,
        _ => return None,
    })
}

fn frame(style: &Style, node: &Value) {
    let layout = style.layout;
    length(style, layout.size, &node["width"]);
    length(style, layout.size + 8, &node["height"]);
    length(style, layout.min_size, &node["minWidth"]);
    length(style, layout.min_size + 8, &node["minHeight"]);
    length(style, layout.max_size, &node["maxWidth"]);
    length(style, layout.max_size + 8, &node["maxHeight"]);
    length(style, layout.flex_basis, &node["basis"]);
    sides(style, layout.padding, &node["padding"]);
    if let Some(margin) = layout.margin {
        sides(style, margin, &node["margin"]);
    }
    if node["absolute"].as_bool() == Some(true) {
        style.put(layout.position, 1u8);
        sides(style, layout.inset, &node["inset"]);
    }
    if let Some(grow) = number(&node["grow"]) {
        style.flex_grow(grow);
    }
    if let Some(shrink) = number(&node["shrink"]) {
        style.flex_shrink(shrink);
    }
    if let (Some(at), Some(value)) = (layout.align_self, align_items(&node["alignSelf"])) {
        style.put(at, value);
    }
    if let Some(radius) = number(&node["radius"]) {
        style.px::<4>(layout.corner_radii, radius);
    }
    if let Some(background) = color(&node["background"]) {
        style.background(background);
    }
    let blend = &node["gradient"];
    if let (Some(from), Some(to)) = (color(&blend["from"]), color(&blend["to"])) {
        let place = |name: &str, otherwise: f32| number(&blend[name]).unwrap_or(otherwise).clamp(0.0, 1.0);
        let angle = number(&blend["angle"]).unwrap_or(180.0).rem_euclid(360.0);
        style.gradient(angle, [(from, place("fromAt", 0.0)), (to, place("toAt", 1.0))]);
    }
    if let (Some(widths), Some(color)) = (node["border"].as_array(), color(&node["borderColor"])) {
        for (index, width) in widths.iter().take(4).enumerate() {
            if let Some(width) = number(width) {
                style.px::<1>(layout.border_widths + index * 8, width);
            }
        }
        style.put(layout.border_color, 1u32);
        style.put(layout.border_color + 4, color);
        if let (Some(kind), Some(true)) = (layout.border_style, node["dashed"].as_bool()) {
            style.put(kind, 1u32);
        }
    }
    if node["clip"].as_bool() == Some(true) {
        style.put(layout.overflow, [2u8; 2]);
    }
    if let Some(opacity) = number(&node["opacity"]).filter(|opacity| (0.0..1.0).contains(opacity)) {
        style.put(layout.opacity, 1u32);
        style.put(layout.opacity + 4, opacity);
    }
}

/// `None` for any other kind of node. `child` draws a nested node and `click` attaches the box's action.
pub(crate) fn draw(
    g: &Gpui,
    node: &Value,
    mut child: impl FnMut(&Value) -> Div,
    click: impl FnOnce(Div, &str) -> Div,
) -> Option<Div> {
    let mut div = match node["type"].as_str()? {
        "box" => {
            let mut div = g.flex(g.div());
            if node["column"].as_bool() == Some(true) {
                div = g.flex_col(div);
            }
            div = g.style(div, |style| {
                let layout = style.layout;
                if let Some(value) = align_items(&node["align"]) {
                    style.put(layout.align_items, value);
                }
                if let Some(value) = justify(&node["justify"]) {
                    style.put(layout.justify_content, value);
                }
                if node["wrap"].as_bool() == Some(true) {
                    style.put(layout.flex_wrap, 1u8);
                }
                for (index, gap) in ["columnGap", "rowGap"].into_iter().enumerate() {
                    if let Some(gap) = number(&node[gap]) {
                        style.px::<1>(layout.gap + index * 8, gap);
                    }
                }
                frame(&style, node);
            });
            for node in node["children"].as_array().into_iter().flatten() {
                div = g.child(div, child(node));
            }
            div
        }
        "label" => {
            let size = number(&node["size"]).unwrap_or(14.0).clamp(1.0, 128.0);
            let text = node["text"].as_str().unwrap_or_default();
            let look = parse_color(node["color"].as_str(), TEXT);
            let line = g.text(text, size, number(&node["weight"]).unwrap_or(400.0), look);
            g.style(line, |style| {
                let layout = style.layout;
                if let Some(height) = number(&node["lineHeight"]) {
                    style.px::<1>(layout.line_height, height);
                }
                if node["nowrap"].as_bool() == Some(true) {
                    style.put(layout.white_space, 1u8);
                }
                if node["ellipsis"].as_bool() == Some(true) {
                    style.put(layout.overflow, [2u8; 2]);
                    style.px::<1>(layout.min_size, 0.0);
                    style.put(layout.text_overflow, 0u64);
                    style.put(layout.text_overflow + 8, SharedString::new("\u{2026}"));
                }
                if let (true, Some(family)) = (node["mono"].as_bool() == Some(true), layout.font_family) {
                    style.put(family, SharedString::new(CODE_FONT));
                }
                frame(&style, node);
            })
        }
        "vector" => {
            let size = [number(&node["width"])?, number(&node["height"])?];
            let shape = crate::plugin_api::overlay::vector(
                node["body"].as_str()?,
                node["viewBox"].as_str().unwrap_or("0 0 24 24"),
            );
            let holder = g.style(g.div(), |style| {
                style.flex_shrink(0.0);
                frame(&style, node);
            });
            match shape {
                Some(asset) => g.vector(holder, asset, size, parse_color(node["color"].as_str(), TEXT)),
                None => holder,
            }
        }
        "picture" => {
            // A share of the box around it is set by its frame below.
            let side = |name: &str| number(&node[name]).or(node[name].is_string().then_some(64.0));
            let size = [side("width")?, side("height")?];
            let radius = number(&node["radius"]).unwrap_or(0.0);
            let source = node["src"].as_str().filter(|src| (src.starts_with("https://") || src.starts_with("equicord/drawn/")) && src.len() <= 2048);
            let image = match source {
                Some(src) => g.filled_image(src, size, radius),
                None => g.div(),
            };
            g.style(image, |style| {
                style.flex_shrink(0.0);
                frame(&style, node);
            })
        }
        _ => return None,
    };
    let shadows: Vec<_> = (node["shadow"].as_array().into_iter().flatten().take(8))
        .filter_map(|shadow| {
            let side = |name: &str| number(&shadow[name]).unwrap_or(0.0);
            let lengths = [side("x"), side("y"), side("blur").max(0.0), side("spread")];
            Some((lengths, color(&shadow["color"])?, shadow["inset"].as_bool() == Some(true)))
        })
        .collect();
    div = g.shadows(div, &shadows);
    if let Some(hover) = color(&node["hoverBackground"]) {
        div = g.hover_background(div, hover);
    }
    if let Some(action) = node["action"].as_str().filter(|action| !action.is_empty()) {
        div = click(div, action);
    }
    Some(div)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::gpui::surface_style::enum_values;

    #[test]
    fn alignment_is_what_gpui_calls_it() {
        let named = |property: &str, value: u8| {
            enum_values(property).iter().find(|(number, _)| *number == value).map(|(_, name)| *name)
        };
        for (word, items, content) in [
            ("start", "flex-start", "flex-start"),
            ("end", "flex-end", "flex-end"),
            ("center", "center", "center"),
            ("stretch", "stretch", "stretch"),
        ] {
            assert_eq!(align_items(&word.into()).and_then(|value| named("align-items", value)), Some(items));
            assert_eq!(justify(&word.into()).and_then(|value| named("justify-content", value)), Some(content));
        }
        for (word, content) in [("between", "space-between"), ("evenly", "space-evenly"), ("around", "space-around")] {
            assert_eq!(justify(&word.into()).and_then(|value| named("justify-content", value)), Some(content));
        }
    }
}
