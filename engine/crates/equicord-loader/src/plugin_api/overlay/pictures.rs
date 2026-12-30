//! Pictures for overlay boxes that GPUI has no element for: CSS box shadows cut out under a see-through box, a conic
//! sweep, a linear shine and tilted covers. Each is drawn once per distinct shape and served through the artwork hook.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, RgbaImage, imageops};

/// Pictures are drawn at twice the CSS size, so edges stay sharp on scaled displays.
const SCALE: f32 = 2.0;
const MOST_PICTURES: usize = 3000;

static DRAWN: Mutex<Vec<u64>> = Mutex::new(Vec::new());
static COVERS: Mutex<Option<HashMap<String, Cover>>> = Mutex::new(None);

enum Cover {
    Loading,
    Ready(Arc<RgbaImage>),
    Failed,
}

pub(crate) type Rgba = [f32; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shadow {
    pub color: Rgba,
    pub offset: [f32; 2],
    pub blur: f32,
    pub spread: f32,
    pub inset: bool,
}

/// Width between the two corner pieces of a drawn shadow, repeated over wider boxes.
pub(super) const MIDDLE: f32 = 64.0;

/// How far a set of shadows reaches past its box, and how wide its two corner pieces are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slices {
    pub reach: f32,
    pub corner: f32,
}

pub(super) fn slices(radius: f32, shadows: &[Shadow]) -> Slices {
    let far = |s: &Shadow| s.offset[0].abs().max(s.offset[1].abs()) + s.spread.abs() + s.blur * 1.5;
    let reach = shadows.iter().filter(|s| !s.inset).map(far).fold(0.0, f32::max).ceil();
    let inside = shadows.iter().map(far).fold(0.0, f32::max).ceil();
    Slices {
        reach,
        corner: reach + radius.ceil() + inside + 1.0,
    }
}

fn png(image: &RgbaImage) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Sub)
        .write_image(image, image.width(), image.height(), image::ExtendedColorType::Rgba8)
        .ok()?;
    Some(out)
}

/// The asset path of a picture, drawing it with `draw` the first time. None once too many exist or drawing failed.
fn picture(kind: &str, key: impl Hash, draw: impl FnOnce() -> Option<RgbaImage>) -> Option<String> {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (kind, key).hash(&mut hasher);
    let id = hasher.finish();
    let path = format!("equicord/overlay/{kind}-{id:016x}.png");
    let mut drawn = DRAWN.lock().unwrap_or_else(|e| e.into_inner());
    if !drawn.contains(&id) {
        if drawn.len() >= MOST_PICTURES {
            return None;
        }
        crate::components::artwork::add(path.clone(), png(&draw()?)?);
        drawn.push(id);
    }
    Some(path)
}

/// Coverage of a pixel centred at `at` by a rounded box, with a one pixel soft edge. `pixel` is its CSS size.
fn coverage(at: [f32; 2], low: [f32; 2], high: [f32; 2], radius: f32, pixel: f32) -> f32 {
    let half = [(high[0] - low[0]) / 2.0, (high[1] - low[1]) / 2.0];
    if half[0] <= 0.0 || half[1] <= 0.0 {
        return 0.0;
    }
    let radius = radius.clamp(0.0, half[0].min(half[1]));
    let q = [0, 1].map(|i| (at[i] - (low[i] + high[i]) / 2.0).abs() - half[i] + radius);
    let distance = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - radius;
    (0.5 - distance / pixel).clamp(0.0, 1.0)
}

fn gaussian(field: &mut [f32], width: usize, height: usize, sigma: f32) {
    let reach = (sigma * 3.0).ceil() as isize;
    if reach == 0 {
        return;
    }
    let mut kernel: Vec<f32> = (-reach..=reach)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let sum: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= sum);
    let mut line = vec![0.0; width.max(height)];
    for (count, length, step, stride) in [(height, width, 1, width), (width, height, width, 1)] {
        for index in 0..count {
            let start = index * stride;
            for (i, value) in line[..length].iter_mut().enumerate() {
                *value = kernel
                    .iter()
                    .enumerate()
                    .map(|(k, weight)| {
                        let from = (i as isize + k as isize - reach).clamp(0, length as isize - 1) as usize;
                        weight * field[start + from * step]
                    })
                    .sum();
            }
            for (i, value) in line[..length].iter().enumerate() {
                field[start + i * step] = *value;
            }
        }
    }
}

fn over(below: Rgba, color: Rgba, alpha: f32) -> Rgba {
    let a = color[3] * alpha;
    let out = a + below[3] * (1.0 - a);
    if out <= 0.0 {
        return [0.0; 4];
    }
    let mix = |i: usize| (color[i] * a + below[i] * below[3] * (1.0 - a)) / out;
    [mix(0), mix(1), mix(2), out]
}

fn bytes(color: Rgba) -> image::Rgba<u8> {
    image::Rgba(color.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
}

fn draw_shadows(height: f32, radius: f32, shadows: &[Shadow]) -> RgbaImage {
    let Slices { reach, corner } = slices(radius, shadows);
    // The box only needs its two corner pieces and a middle that looks the same all along.
    let (width, tall) = (2.0 * corner + MIDDLE, height + 2.0 * reach);
    let (low, high) = ([reach, reach], [width - reach, reach + height]);
    let (w, h) = ((width * SCALE) as usize, (tall * SCALE).ceil() as usize);
    let mut out = vec![[0.0; 4]; w * h];
    // CSS paints the first shadow on top.
    for shadow in shadows.iter().rev() {
        let grow = if shadow.inset { -shadow.spread } else { shadow.spread };
        let edge = |corner: [f32; 2], sign: f32| [0, 1].map(|i| corner[i] + shadow.offset[i] + sign * grow);
        let (from, to) = (edge(low, -1.0), edge(high, 1.0));
        let round = if radius > 0.0 { (radius + grow).max(0.0) } else { 0.0 };
        let scale = if shadow.blur >= 8.0 { 1.0 } else { SCALE };
        let (fw, fh) = ((width * scale).ceil() as usize, (tall * scale).ceil() as usize);
        let mut field: Vec<f32> = (0..fw * fh)
            .map(|i| {
                let at = [(i % fw) as f32 + 0.5, (i / fw) as f32 + 0.5].map(|v| v / scale);
                coverage(at, from, to, round, 1.0 / scale)
            })
            .collect();
        // A CSS blur radius is twice the standard deviation.
        gaussian(&mut field, fw, fh, shadow.blur / 2.0 * scale);
        let sample = |at: [f32; 2]| {
            let [x, y] = at.map(|v| (v * scale - 0.5).max(0.0));
            let (x0, y0) = ((x as usize).min(fw - 1), (y as usize).min(fh - 1));
            let (x1, y1) = ((x0 + 1).min(fw - 1), (y0 + 1).min(fh - 1));
            let (tx, ty) = (x - x0 as f32, y - y0 as f32);
            let row = |y: usize| field[y * fw + x0] * (1.0 - tx) + field[y * fw + x1] * tx;
            row(y0) * (1.0 - ty) + row(y1) * ty
        };
        for (i, pixel) in out.iter_mut().enumerate() {
            let at = [(i % w) as f32 + 0.5, (i / w) as f32 + 0.5].map(|v| v / SCALE);
            let inside = coverage(at, low, high, radius, 1.0 / SCALE);
            let alpha = if shadow.inset {
                (1.0 - sample(at)) * inside
            } else {
                sample(at) * (1.0 - inside)
            };
            *pixel = over(*pixel, shadow.color, alpha);
        }
    }
    RgbaImage::from_fn(w as u32, h as u32, |x, y| bytes(out[y as usize * w + x as usize]))
}

fn quantized(value: f32) -> i32 {
    (value * 2.0).round() as i32
}

pub(super) fn shadow_picture(height: f32, radius: f32, shadows: &[Shadow]) -> Option<String> {
    let key: Vec<i32> = shadows
        .iter()
        .flat_map(|s| {
            s.color
                .map(|c| (c * 255.0).round() as i32)
                .into_iter()
                .chain([s.offset[0], s.offset[1], s.blur, s.spread].map(quantized))
                .chain([i32::from(s.inset)])
        })
        .collect();
    picture("shadow", (quantized(height), quantized(radius), key), || {
        Some(draw_shadows(height, radius, shadows))
    })
}

/// `conic-gradient(from <degrees>, <stops>)` over a box. Stops hold a premultiplied-interpolated colour and a turn.
pub(super) fn conic_picture(size: [f32; 2], degrees: f32, stops: &[(Rgba, f32)]) -> Option<String> {
    const COARSE: f32 = 1.0 / 3.0;
    let [w, h] = size.map(|side| (side * COARSE).round().max(1.0) as u32);
    let key: Vec<i32> = stops
        .iter()
        .flat_map(|(color, at)| color.map(|c| (c * 255.0) as i32).into_iter().chain([(at * 1000.0) as i32]))
        .collect();
    picture("conic", (w, h, degrees.round() as i32, key), || {
        Some(RgbaImage::from_fn(w, h, |x, y| {
            let dx = (x as f32 + 0.5) / w as f32 * size[0] - size[0] / 2.0;
            let dy = (y as f32 + 0.5) / h as f32 * size[1] - size[1] / 2.0;
            let turn = (dx.atan2(-dy).to_degrees() - degrees).rem_euclid(360.0) / 360.0;
            bytes(gradient_at(stops, turn))
        }))
    })
}

fn gradient_at(stops: &[(Rgba, f32)], at: f32) -> Rgba {
    let Some(next) = stops.iter().position(|&(_, stop)| stop >= at) else {
        return stops.last().map_or([0.0; 4], |&(color, _)| color);
    };
    if next == 0 {
        return stops[0].0;
    }
    let ((a, from), (b, to)) = (stops[next - 1], stops[next]);
    let t = if to > from { (at - from) / (to - from) } else { 1.0 };
    let alpha = a[3] * (1.0 - t) + b[3] * t;
    if alpha <= 0.0 {
        return [0.0; 4];
    }
    let mix = |i: usize| (a[i] * a[3] * (1.0 - t) + b[i] * b[3] * t) / alpha;
    [mix(0), mix(1), mix(2), alpha]
}

/// `linear-gradient(<degrees>, <stops>)` over a box.
pub(super) fn linear_picture(size: [f32; 2], degrees: f32, stops: &[(Rgba, f32)]) -> Option<String> {
    let [w, h] = size.map(|side| side.round().clamp(1.0, 1024.0) as u32);
    let key: Vec<i32> = stops
        .iter()
        .flat_map(|(color, at)| color.map(|c| (c * 255.0) as i32).into_iter().chain([(at * 1000.0) as i32]))
        .collect();
    picture("linear", (w, h, degrees.round() as i32, key), || {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let length = (size[0] * sin).abs() + (size[1] * cos).abs();
        Some(RgbaImage::from_fn(w, h, |x, y| {
            let dx = x as f32 + 0.5 - size[0] / 2.0;
            let dy = y as f32 + 0.5 - size[1] / 2.0;
            bytes(gradient_at(stops, (dx * sin - dy * cos) / length + 0.5))
        }))
    })
}

fn tilt(source: &RgbaImage, size: f32, degrees: f32, radius: f32) -> RgbaImage {
    // Room for the corners of a tilted square.
    let side = tilted_side(size);
    let pixels = (side * SCALE).ceil() as u32;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let scale = source.width() as f32 / size;
    RgbaImage::from_fn(pixels, pixels, |x, y| {
        let [dx, dy] = [x, y].map(|v| (v as f32 + 0.5) / SCALE - side / 2.0);
        let at = [dx * cos + dy * sin + size / 2.0, dy * cos - dx * sin + size / 2.0];
        let alpha = coverage(at, [0.0; 2], [size; 2], radius, 1.0 / SCALE);
        if alpha <= 0.0 {
            return image::Rgba([0; 4]);
        }
        let [sx, sy] = at.map(|v| (v * scale - 0.5).clamp(0.0, source.width() as f32 - 1.0));
        let mut pixel = imageops::interpolate_bilinear(source, sx, sy).unwrap_or(image::Rgba([0; 4]));
        pixel.0[3] = (f32::from(pixel.0[3]) * alpha).round() as u8;
        pixel
    })
}

pub(super) fn tilted_side(size: f32) -> f32 {
    (size * std::f32::consts::SQRT_2).ceil()
}

/// A cover turned by whole degrees and clipped to `radius`, or None until it is downloaded.
pub(super) fn cover_picture(url: &str, size: f32, degrees: f32, radius: f32) -> Option<String> {
    let mut guard = COVERS.lock().unwrap_or_else(|e| e.into_inner());
    let covers = guard.get_or_insert_with(HashMap::new);
    let source = match covers.get(url) {
        Some(Cover::Ready(image)) => image.clone(),
        Some(_) => return None,
        None => {
            // Old covers only cost their pixels again when they come back.
            if covers.len() >= 16 {
                covers.retain(|_, cover| matches!(cover, Cover::Loading));
            }
            covers.insert(url.to_owned(), Cover::Loading);
            drop(guard);
            let url = url.to_owned();
            _ = std::thread::Builder::new().name("equicord-overlay-cover".into()).spawn(move || {
                let cover = load_cover(&url).map_or(Cover::Failed, |image| Cover::Ready(Arc::new(image)));
                let mut guard = COVERS.lock().unwrap_or_else(|e| e.into_inner());
                guard.get_or_insert_with(HashMap::new).insert(url, cover);
            });
            return None;
        }
    };
    drop(guard);
    let key = (url, quantized(size), degrees.round() as i32, quantized(radius));
    picture("cover", key, || Some(tilt(&source, size, degrees.round(), radius)))
}

fn load_cover(url: &str) -> Option<RgbaImage> {
    let data = crate::api::rest::download_https(url)?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    Some(image.resize_to_fill(128, 128, imageops::FilterType::Triangle).to_rgba8())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Rgba = [0.0, 0.0, 0.0, 1.0];

    fn alpha(image: &RgbaImage, x: f32, y: f32) -> u8 {
        image.get_pixel((x * SCALE) as u32, (y * SCALE) as u32).0[3]
    }

    #[test]
    fn an_outer_shadow_leaves_the_box_empty_and_an_inner_one_stays_inside() {
        let mut shadow = Shadow { color: BLACK, offset: [0.0, 12.0], blur: 24.0, spread: 0.0, inset: false };
        let image = draw_shadows(40.0, 20.0, &[shadow]);
        let Slices { reach, corner } = slices(20.0, &[shadow]);
        assert_eq!(alpha(&image, corner, reach + 20.0), 0);
        assert!(alpha(&image, corner, reach + 42.0) > alpha(&image, corner, reach + 60.0));
        assert!(alpha(&image, corner, reach + 42.0) > alpha(&image, corner, reach - 2.0));
        shadow = Shadow { offset: [0.0, 1.0], blur: 0.0, inset: true, ..shadow };
        let image = draw_shadows(56.0, 14.0, &[shadow]);
        let Slices { reach, corner } = slices(14.0, &[shadow]);
        assert_eq!(reach, 0.0);
        assert_eq!([0.25, 0.75, 1.25, 55.5].map(|y| alpha(&image, corner, y)), [255, 255, 0, 0]);
    }

    #[test]
    fn a_ring_is_as_wide_as_its_spread() {
        let ring = Shadow { color: BLACK, offset: [0.0; 2], blur: 0.0, spread: 1.0, inset: false };
        let image = draw_shadows(40.0, 0.0, &[ring]);
        assert_eq!([0.25, 0.75, 1.25].map(|y| alpha(&image, 2.0, y)), [255, 255, 0]);
    }

    #[test]
    fn gradients_follow_their_stops_and_a_tilted_cover_keeps_its_middle() {
        let red = [1.0, 0.0, 0.0, 1.0];
        let stops = [([0.0; 4], 0.0), (red, 0.5), ([0.0; 4], 1.0)];
        assert_eq!(gradient_at(&stops, 0.25), [1.0, 0.0, 0.0, 0.5]);
        assert_eq!(gradient_at(&stops, 2.0), [0.0; 4]);
        let cover = tilt(&RgbaImage::from_pixel(128, 128, image::Rgba([9, 8, 7, 255])), 32.0, -18.0, 16.0);
        let middle = cover.width() / 2;
        assert_eq!(cover.get_pixel(middle, middle).0, [9, 8, 7, 255]);
        assert_eq!(cover.get_pixel(0, 0).0[3], 0);
    }
}
