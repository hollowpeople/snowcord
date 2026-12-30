//! Snowcord installer: black panels, clear actions and an ice-blue mark.

use std::{f32::consts::TAU, path::PathBuf, sync::mpsc, thread, time::{Duration, Instant}};

use eframe::egui::{
    self, Align, Align2, CentralPanel, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, LayerId, Mesh, Order, Pos2, Rect, ResizeDirection, Sense, Shadow, Stroke, StrokeKind,
    TextEdit, TextureHandle, Ui, Vec2, ViewportBuilder, ViewportCommand, emath::TSTransform, pos2, vec2,
};

use crate::places::{Held, PLUGINS, Places, RUNTIME_ID};

pub const TITLE: &str = if cfg!(feature = "launcher") { "Snowcord Launcher" } else { "Snowcord Installer" };
const SUPPORT: &str = "Discord starts without the Snowcord tabs: it updated itself. Press Reinstall / Repair here.\nIt takes long to open: the first start after an update can take a while. Don't open it again meanwhile.\nIt keeps crashing: press Uninstall here. Your settings stay for when you install it again.\nSunbird is installed too: start Discord without it. Started by Sunbird, Discord has only Sunbird's plugins.\n\nEmail: snowcord.inquiry@gmail.com";
const CREDITS: &str = "Snowcord is an independent fork maintained by hollowpeople. ChatGPT and Claude assisted with development.\nBased on Legalcord Phoenix by conciers. The engine and most plugins are Equicord's and Vencord's, and others are Illegalcord's.\nLicenses and original notices are retained. Releases: github.com/hollowpeople/snowcord.";
const ACCENT: Color32 = Color32::from_rgb(0x8B, 0xCC, 0xFF);

const DARK: Color32 = Color32::BLACK;
const PANEL: Color32 = Color32::from_rgb(11, 11, 13);
const LIGHT: Color32 = Color32::from_rgb(16, 16, 19);
const RAISED: Color32 = Color32::from_rgb(23, 24, 28);
const HOVER: Color32 = Color32::from_rgb(29, 33, 40);
const LINE: Color32 = Color32::from_rgb(29, 30, 34);
const EDGE: Color32 = Color32::from_rgb(42, 46, 53);
/// Words on a light surface.
const INK: Color32 = Color32::from_rgb(10, 12, 18);
/// The light behind everything.
const GLOW: Color32 = Color32::from_rgb(58, 140, 214);
const WHITE: Color32 = Color32::from_rgb(0xF2, 0xF3, 0xF5);
const TEXT: Color32 = Color32::from_rgb(0xE5, 0xE7, 0xEB);
const SOFT: Color32 = Color32::from_rgb(0xB5, 0xBA, 0xC1);
const FAINT: Color32 = Color32::from_rgb(0x94, 0x9B, 0xA4);
const RED: Color32 = Color32::from_rgb(0xF2, 0x75, 0x7A);
const YELLOW: Color32 = Color32::from_rgb(0xE4, 0xBB, 0x73);
const GREEN: Color32 = Color32::from_rgb(0x7F, 0xD1, 0xA5);

const BAR: f32 = 36.0;
const BAR_BUTTON: f32 = 46.0;
/// All of a picture.
const WHOLE: Rect = Rect { min: Pos2::ZERO, max: pos2(1.0, 1.0) };

#[derive(Clone, Copy, PartialEq, Eq)]
enum Job {
    Install,
    Repair,
    Uninstall,
    Start,
    Launcher,
}

/// What a pop-up's button does, besides closing it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Press {
    Close,
    Go(Job),
}

struct Popup {
    title: String,
    color: Color32,
    text: String,
    buttons: Vec<(&'static str, Press)>,
}

impl Popup {
    fn new(title: &str, color: Color32, text: impl Into<String>) -> Self {
        Self { title: title.to_owned(), color, text: text.into(), buttons: vec![("Ok", Press::Close)] }
    }
}

#[derive(Clone, Copy)]
struct Appearance { snow: bool, glow: bool, motion: bool, automatic: bool }
impl Default for Appearance { fn default() -> Self { Self { snow: true, glow: true, motion: true, automatic: true } } }
impl Appearance {
    fn path() -> Option<PathBuf> { std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Legalcord/launcher-appearance.json")) }
    fn load() -> Self {
        let mut result=Self::default();
        if let Some(value)=Self::path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) {
            for (name, field) in [("snow", &mut result.snow),("glow", &mut result.glow),("motion", &mut result.motion),("automatic", &mut result.automatic)] { if let Some(value)=value.get(name).and_then(|v| v.as_bool()) { *field=value; } }
        }
        result
    }
    fn save(self) { if let Some(path)=Self::path() { if let Some(parent)=path.parent() { let _=std::fs::create_dir_all(parent); } let _=std::fs::write(path,serde_json::json!({"snow":self.snow,"glow":self.glow,"motion":self.motion,"automatic":self.automatic}).to_string()); } }
}
struct Window {
    intro_started: Option<f64>,
    preferences: bool,
    appearance: Appearance,
    manual_check: bool,
    preview: bool,
    logo: TextureHandle,
    /// Discord's usual folder, and the one the user gave.
    usual: Places,
    elsewhere: bool,
    /// Whether the row for another folder shows.
    offered: bool,
    typed: String,
    count: Held,
    /// The folder `count` is for.
    counted: Option<PathBuf>,
    /// What is being done, and where its outcome comes from.
    busy: Option<(Job, mpsc::Receiver<Result<String, String>>)>,
    popup: Option<Popup>,
    checked: Option<PathBuf>,
    last_check: Option<Instant>,
    checking: Option<mpsc::Receiver<Result<crate::updates::Available, String>>>,
    available: crate::updates::Available,
    update_status: String,
    /// When the other page was chosen, and how tall the panel is with the first one.
    page_at: f64,
    short: f32,
    /// What the pop-up shows, since when, whether it is open and how often it was.
    view: Option<View>,
    view_at: f64,
    view_open: bool,
    opened: u32,
}

fn intro(elapsed:f32,motion:bool)->(f32,f32,f32) {
    if !motion {return (1.0,1.0,1.0);}
    let ease=|v:f32| {let v=v.clamp(0.0,1.0);v*v*v*(v*(v*6.0-15.0)+10.0)};
    let t=elapsed-1.0; // Hold a completely black window before the logo fades in.
    (ease(t/0.55),ease((t-0.75)/0.95),ease((t-1.7)/0.5))
}

/// Seconds into the opening at which the page starts to come in.
const ENTRANCE: f32 = 2.7;

/// Fast at first, then slowly into place.
fn settle(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Whether the interface moves, as the preferences say.
fn moves(ui: &Ui) -> bool {
    ui.ctx().data(|data| data.get_temp::<bool>(Id::unique("motion"))).unwrap_or(true)
}

/// Whether the opening is over, so that things can be pressed.
fn sense(ui: &Ui) -> Sense {
    if ui.ctx().data(|data| data.get_temp::<bool>(Id::unique("intro-ready"))).unwrap_or(true) { Sense::click() } else { Sense::hover() }
}

/// From 0 to 1 while `on` holds and back after it, or at once when nothing moves.
fn glide(ui: &Ui, id: Id, on: bool, seconds: f32) -> f32 {
    let at = ui.ctx().animate_bool_with_time(id, on, if moves(ui) { seconds } else { 0.0 });
    at * at * (3.0 - 2.0 * at)
}

/// A page's parts come in one after the other.
#[derive(Clone, Copy)]
struct Stage {
    age: f32,
    /// The side they come from: -1 left, 1 right, 0 below.
    side: f32,
    moves: bool,
}

impl Stage {
    fn at(self, nth: usize) -> f32 {
        if self.moves { settle((self.age - nth as f32 * 0.05) / 0.45) } else { 1.0 }
    }

    /// Fades what `ui` draws next as part `nth` and says how far it still is from its place.
    fn enter(self, ui: &mut Ui, nth: usize) -> Vec2 {
        let at = self.at(nth);
        ui.set_opacity(at);
        vec2(self.side * 18.0, if self.side == 0.0 { 16.0 } else { 0.0 }) * (1.0 - at)
    }
}

fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

/// Writes `words` from `x`, centered on `y`, and gives back where they end.
fn write(ui: &Ui, x: f32, y: f32, words: &str, font: FontId, color: Color32) -> f32 {
    ui.painter().text(pos2(x, y), Align2::LEFT_CENTER, words, font, color).right()
}

/// A dark surface with a fine edge, which lights up by `lit`.
fn card(ui: &Ui, rect: Rect, radius: u8, lit: f32) {
    ui.painter().rect(rect, CornerRadius::same(radius), mix(LIGHT, HOVER, lit), Stroke::new(1.0, mix(LINE, EDGE, lit)), StrokeKind::Inside);
}

fn shadow(ui: &Ui, rect: Rect, radius: u8, down: i8, blur: u8, color: Color32) {
    ui.painter().add(Shadow { offset: [0, down], blur, spread: 0, color }.as_shape(rect, CornerRadius::same(radius)));
}

#[derive(Clone, Copy)]
enum Glyph {
    Play,
    Down,
}

/// Draws the first part of a line through `points`, `share` of its length.
fn trace(ui: &Ui, points: &[Pos2], share: f32, stroke: Stroke) {
    let length: f32 = points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let mut left = length * share.clamp(0.0, 1.0);
    let mut drawn = vec![points[0]];
    for pair in points.windows(2) {
        let part = pair[0].distance(pair[1]);
        if left <= 0.0 { break; }
        drawn.push(if left >= part { pair[1] } else { pair[0] + (pair[1] - pair[0]) * (left / part) });
        left -= part;
    }
    if drawn.len() > 1 {
        for end in [drawn[0], *drawn.last().unwrap()] { ui.painter().circle_filled(end, stroke.width / 2.0, stroke.color); }
        ui.painter().add(egui::Shape::line(drawn, stroke));
    }
}

/// Part of a circle, from the top round to the right.
fn arc(center: Pos2, radius: f32, from: f32, share: f32) -> Vec<Pos2> {
    (0..=48).map(|step| center + radius * Vec2::angled((from + share * step as f32 / 48.0 - 0.25) * TAU)).collect()
}

/// One accented primary action; secondary actions stay quiet.
fn button(ui: &Ui, rect: Rect, label: &str, main: bool, on: bool, size: f32) -> bool {
    press(ui, rect, label, None, main, on, size)
}

fn press(ui: &Ui, rect: Rect, label: &str, glyph: Option<Glyph>, main: bool, on: bool, size: f32) -> bool {
    let answer = ui.interact(rect, Id::unique(("button", ui.layer_id(), label)), if on { sense(ui) } else { Sense::hover() });
    let over = on && answer.sense.senses_click() && (answer.hovered() || answer.has_focus());
    let hover = glide(ui, answer.id.with("hover"), over, 0.2);
    let down = glide(ui, answer.id.with("press"), over && answer.is_pointer_button_down_on(), 0.09);
    let lit = glide(ui, answer.id.with("on"), on, 0.25);
    let radius = CornerRadius::same(13);
    let rect = rect.shrink(down * 1.5).translate(vec2(0.0, if moves(ui) { down - hover } else { 0.0 }));
    let dim = |color: Color32| color.gamma_multiply(0.4 + 0.6 * lit);
    if main {
        shadow(ui, rect, 13, 6, 26, ACCENT.gamma_multiply((0.07 + hover * 0.16) * lit));
        ui.painter().rect_filled(rect, radius, dim(mix(Color32::from_rgb(232, 234, 239), Color32::from_rgb(214, 236, 253), hover)));
        gleam(ui, rect, answer.id, over);
    } else {
        ui.painter().rect(rect, radius, dim(mix(RAISED, HOVER, hover)), Stroke::new(1.0, dim(mix(EDGE, ACCENT, hover * 0.35))), StrokeKind::Inside);
    }
    click_halo(ui, rect, answer.id, answer.clicked(), moves(ui));
    let ink = dim(if main { INK } else { mix(TEXT, WHITE, hover) });
    let words = ui.painter().layout_no_wrap(label.to_owned(), bold(size), ink);
    let room = if glyph.is_some() { 24.0 } else { 0.0 };
    let left = rect.center().x - (words.size().x + room) / 2.0;
    if let Some(glyph) = glyph {
        let at = pos2(left + 7.0, rect.center().y);
        match glyph {
            Glyph::Play => {
                let at = at + vec2(hover * 2.0, 0.0);
                ui.painter().add(egui::Shape::convex_polygon(vec![at + vec2(-4.0, -6.0), at + vec2(6.0, 0.0), at + vec2(-4.0, 6.0)], ink, Stroke::new(1.0, ink)));
            }
            Glyph::Down => {
                let (tip, line) = (at + vec2(0.0, 2.0 + hover * 1.5), Stroke::new(1.8, ink));
                ui.painter().line_segment([tip - vec2(0.0, 9.0), tip], line);
                ui.painter().add(egui::Shape::line(vec![tip + vec2(-4.0, -4.0), tip, tip + vec2(4.0, -4.0)], line));
                ui.painter().line_segment([at + vec2(-6.0, 7.0), at + vec2(6.0, 7.0)], line);
            }
        }
    }
    ui.painter().galley(pos2(left + room, rect.center().y - words.size().y / 2.0), words, ink);
    if over { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    answer.clicked()
}

/// Light that passes over a button once when the pointer comes to it.
fn gleam(ui: &Ui, rect: Rect, id: Id, over: bool) {
    let now = ui.input(|input| input.time);
    let was = ui.ctx().data(|data| data.get_temp::<bool>(id.with("over"))).unwrap_or(false);
    ui.ctx().data_mut(|data| {
        data.insert_temp(id.with("over"), over);
        if over && !was { data.insert_temp(id.with("over-at"), now); }
    });
    let Some(at) = ui.ctx().data(|data| data.get_temp::<f64>(id.with("over-at"))).filter(|_| moves(ui)) else { return };
    let part = ((now - at) / 0.75) as f32;
    if !(0.0..1.0).contains(&part) { return; }
    let (wide, lean) = (46.0, rect.height() * 0.45);
    let x = rect.left() - wide - lean + (rect.width() + 2.0 * (wide + lean)) * settle(part);
    let mut band = Mesh::default();
    for (nth, alpha) in [0u8, 120, 0].into_iter().enumerate() {
        let (x, color) = (x + (nth as f32 - 1.0) * wide, Color32::from_white_alpha(alpha));
        band.colored_vertex(pos2(x + lean, rect.top()), color);
        band.colored_vertex(pos2(x - lean, rect.bottom()), color);
    }
    for at in [0, 2] {
        band.add_triangle(at, at + 1, at + 2);
        band.add_triangle(at + 1, at + 2, at + 3);
    }
    // Inside the round corners.
    ui.painter().with_clip_rect(rect.shrink2(vec2(5.0, 0.0))).add(band);
    ui.ctx().request_repaint();
}

/// Words that open or do something. A line runs in under them. Where they end, and whether they were pressed.
fn link(ui: &Ui, x: f32, y: f32, words: &str) -> (f32, bool) {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), regular(13.0), Color32::PLACEHOLDER);
    let rect = Rect::from_min_size(pos2(x, y - galley.size().y / 2.0), galley.size());
    let answer = ui.interact(rect.expand2(vec2(6.0, 5.0)), Id::unique(("link", words)), sense(ui));
    let hover = glide(ui, answer.id.with("hover"), answer.hovered() || answer.has_focus(), 0.22);
    let ink = mix(SOFT, ACCENT, hover);
    ui.painter().galley(rect.min, galley, ink);
    if hover > 0.01 {
        ui.painter().hline(rect.left()..=rect.left() + rect.width() * hover, rect.bottom() + 1.0, Stroke::new(1.0, ink));
    }
    if answer.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    (rect.right(), answer.clicked())
}

/// A point of light that says how something is, with a slow pulse.
fn dot(ui: &Ui, at: Pos2, color: Color32) {
    if moves(ui) {
        let phase = (ui.input(|input| input.time) as f32 * 0.45).fract();
        ui.painter().circle_filled(at, 3.5 + settle(phase) * 6.0, color.gamma_multiply((1.0 - phase) * 0.28));
    }
    ui.painter().circle_filled(at, 3.5, color);
}

/// Soft light that fades out evenly towards its edge.
fn light(painter: &egui::Painter, center: Pos2, size: Vec2, color: Color32, strength: f32) {
    const RINGS: u32 = 14;
    const SPOKES: u32 = 56;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color.gamma_multiply(strength));
    for ring in 1..=RINGS {
        let out = ring as f32 / RINGS as f32;
        let shade = color.gamma_multiply(strength * (1.0 - out * out).powi(2));
        for spoke in 0..SPOKES {
            mesh.colored_vertex(center + size * Vec2::angled(spoke as f32 / SPOKES as f32 * TAU) * out, shade);
        }
    }
    for spoke in 0..SPOKES {
        let next = (spoke + 1) % SPOKES;
        mesh.add_triangle(0, 1 + spoke, 1 + next);
        for ring in 0..RINGS - 1 {
            let (inner, outer) = (1 + ring * SPOKES, 1 + (ring + 1) * SPOKES);
            mesh.add_triangle(inner + spoke, outer + spoke, outer + next);
            mesh.add_triangle(inner + spoke, outer + next, inner + next);
        }
    }
    painter.add(mesh);
}

/// Does `work` while Discord is closed, since its program can't change while it runs, and opens it again if it was
/// open. What came of that goes after what the work said.
fn closed(places: &Places, work: impl FnOnce() -> Result<String, String>) -> Result<String, String> {
    let was_open = places.quit()?;
    let said = work();
    if !was_open {
        return said.map(|said| said + ".\nYou'll see it the next time you start Discord");
    }
    let started = places.launch();
    said.map(|said| match started {
        Ok(_) => said + ".\nDiscord is starting again. That can take a while, so don't open it yourself meanwhile",
        Err(why) => format!("{said}.\nDiscord couldn't be started again: {why}"),
    })
}

impl Window {
    fn new(preview: bool, logo: TextureHandle, usual: Places, appearance: Appearance) -> Self {
        Self {
            intro_started: None, preferences: false, appearance, manual_check: false, preview, logo, usual, elsewhere: false, offered: false, typed: String::new(), count: Held::default(), counted: None, busy: None, popup: None,
            checked: None, last_check: None, checking: None, available: crate::updates::Available::default(), update_status: "Checking for stable updates...".into(),
            page_at: 0.0, short: 410.0, view: None, view_at: 0.0, view_open: false, opened: 0,
        }
    }

    fn places(&self) -> Places {
        if self.elsewhere { self.usual.with(PathBuf::from(self.typed.trim())) } else { self.usual.clone() }
    }

    fn start(&mut self, job: Job, ctx: &egui::Context) {
        if self.preview {
            self.popup = Some(Popup::new("Design preview", ACCENT, "This preview does not install, repair, remove files or start Discord."));
            return;
        }
        let (places, ctx) = (self.places(), ctx.clone());
        let (tell, told) = mpsc::channel();
        thread::spawn(move || {
            let _ = tell.send(match job {
                Job::Install if cfg!(feature = "launcher") => crate::updates::apply(&places, false),
                Job::Repair if cfg!(feature = "launcher") => crate::updates::apply(&places, true),
                Job::Install => closed(&places, || places.install(false)),
                Job::Repair => closed(&places, || places.install(true)),
                Job::Uninstall => closed(&places, || places.uninstall()),
                Job::Start => places.launch(),
                Job::Launcher => crate::updates::launcher_update(&places.discord),
            });
            ctx.request_repaint();
        });
        (self.popup, self.busy) = (None, Some((job, told)));
    }

    /// Takes in what a finished job said, and counts the plugins when something changed.
    fn catch_up(&mut self, places: &Places, ctx: &egui::Context) {
        if self.preview { return; }
        if let Some((job, told)) = &self.busy
            && let Ok(said) = told.try_recv()
        {
            if *job == Job::Launcher && said.is_ok() { ctx.send_viewport_cmd(ViewportCommand::Close); }
            self.popup = Some(match (job, said) {
                (_, Err(why)) => Popup::new("Something went wrong", RED, why),
                (Job::Install, Ok(said)) => Popup::new("Installed!", GREEN, format!("Snowcord was successfully installed!\n{said}.")),
                (Job::Repair, Ok(said)) => Popup::new("Repaired!", GREEN, format!("Snowcord was successfully repaired!\n{said}.")),
                (Job::Uninstall, Ok(said)) => Popup::new("Uninstalled!", GREEN, format!("{said}.")),
                (Job::Launcher, Ok(said)) => Popup::new("Launcher updated", GREEN, said),
                (Job::Start, Ok(said)) => Popup::new("Starting Discord", GREEN, format!("{said}.\nAfter an update the first start can take two minutes before a window shows. Don't open Discord again meanwhile.")),
            });
            (self.busy, self.counted) = (None, None);
            if cfg!(feature = "launcher") { self.checked = None; }
        }
        if self.busy.is_none() && self.counted.as_ref() != Some(&places.discord) {
            self.count = places.held();
            self.counted = Some(places.discord.clone());
        }
    }

    fn poll_updates(&mut self, places: &Places, ctx: &egui::Context) {
        if self.preview { return; }
        if let Some(told) = &self.checking {
            match told.try_recv() {
                Ok(result) => {
                    match result {
                        Ok(available) => {
                            self.update_status = match &available.client {
                                Some(release) if available.installed => format!("Up to date: {}", release.tag),
                                Some(release) => format!("Stable release available: {}", release.tag),
                                None => "No stable Snowcord release yet. Preview builds are skipped.".into(),
                            };
                            self.available = available;
                        }
                        Err(why) => self.update_status = format!("Update check failed. {why}"),
                    }
                    self.checking = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.checking = None;
                    self.update_status = "Update check stopped. Press Check updates to retry.".into();
                }
                _ => {}
            }
        }
        if (self.appearance.automatic || self.manual_check) && self.checking.is_none() && self.busy.is_none() && (self.checked.as_ref() != Some(&places.discord)
            || self.last_check.is_some_and(|time| time.elapsed() >= Duration::from_secs(1800))) {
            let (tell, told) = mpsc::channel();
            let (folder, ctx) = (places.discord.clone(), ctx.clone());
            self.manual_check = false;
            self.checked = Some(folder.clone());
            self.last_check = Some(Instant::now());
            self.available = crate::updates::Available::default();
            self.update_status = "Checking for stable updates...".into();
            thread::spawn(move || { let _ = tell.send(crate::updates::check(&folder)); ctx.request_repaint(); });
            self.checking = Some(told);
        }
    }

    /// What is in the chosen Discord, and its color.
    fn state(&self) -> (&'static str, Color32) {
        if self.count == Held::Foreign {
            ("Another mod is installed", YELLOW)
        } else if self.count.whole() || cfg!(feature = "launcher") && self.count.some() {
            ("Installed", GREEN)
        } else if self.count.some() {
            ("Update available", YELLOW)
        } else {
            ("Not installed", FAINT)
        }
    }

    fn badge(&self, ui: &Ui, x: f32, y: f32) {
        let (words, color) = self.state();
        dot(ui, pos2(x + 4.0, y), color);
        write(ui, x + 14.0, y, words, regular(12.0), color);
    }

    fn activate(&mut self,job:Job,places:&Places,ctx:&egui::Context) {
        let running=!self.preview && places.running();
        if job == Job::Uninstall && running {
            let mut popup = Popup::new("Restart Discord?", YELLOW, "Uninstalling closes Discord, which ends any call you're in, and opens it again without Snowcord.");
            popup.buttons = vec![("Uninstall", Press::Go(job)), ("Cancel", Press::Close)];
            self.popup = Some(popup);
        } else if job == Job::Start && running {
            let mut popup = Popup::new("Restart Discord?", YELLOW, "This closes Discord and ends any call you're in.");
            popup.buttons = vec![("Restart", Press::Go(job)), ("Cancel", Press::Close)];
            self.popup = Some(popup);
        } else {
            self.start(job, ctx);
        }
    }

    /// The first page: what is there, and the one thing to press. Where it ends.
    fn reference_form(&mut self, ui: &mut Ui, body: Rect, top: f32, places: &Places, stage: Stage) -> f32 {
        let ready = self.preview || self.count.some();
        let found = self.preview || places.found();
        let release = self.available.client.as_ref().map_or("Stable channel", |release| release.tag.as_str()).to_owned();
        let (state, color) = if self.preview { ("Ready", GREEN) } else if found { ("Installed", GREEN) } else { ("Not found", YELLOW) };
        for (nth, title, under, value) in [(0, "Snowcord", "Plugins, themes and tools", release.as_str()), (1, "Discord Phoenix", "The app Snowcord goes into", state)] {
            let shift = stage.enter(ui, nth + 1);
            let rect = Rect::from_min_size(pos2(body.left(), top + nth as f32 * 78.0) + shift, vec2(body.width(), 68.0));
            let answer = ui.interact(rect, Id::unique(("row", nth)), Sense::hover());
            card(ui, rect, 16, glide(ui, answer.id, answer.hovered(), 0.22) * 0.6);
            let tile = Rect::from_center_size(pos2(rect.left() + 34.0, rect.center().y), Vec2::splat(40.0));
            ui.painter().rect_filled(tile, CornerRadius::same(12), RAISED);
            if nth == 0 {
                ui.painter().image(self.logo.id(), tile.shrink(7.0), WHOLE, Color32::WHITE);
            } else {
                // A window with its bar.
                let window = Rect::from_center_size(tile.center(), vec2(18.0, 14.0));
                ui.painter().rect_stroke(window, CornerRadius::same(3), Stroke::new(1.5, ACCENT), StrokeKind::Middle);
                ui.painter().hline(window.x_range(), window.top() + 4.5, Stroke::new(1.5, ACCENT));
            }
            write(ui, rect.left() + 66.0, rect.center().y - 9.0, title, bold(14.0), WHITE);
            write(ui, rect.left() + 66.0, rect.center().y + 10.0, under, regular(12.0), FAINT);
            let ink = if nth == 1 { color } else { SOFT };
            let words = ui.painter().text(pos2(rect.right() - 20.0, rect.center().y), Align2::RIGHT_CENTER, value, regular(12.5), ink);
            if nth == 1 { dot(ui, pos2(words.left() - 11.0, rect.center().y), color); }
        }
        let job = if cfg!(feature = "launcher") && ready { Job::Start } else { Job::Install };
        let label = if job == Job::Install { "Install Snowcord" } else if !self.preview && places.running() { "Restart Snowcord" } else { "Launch Snowcord" };
        let shift = stage.enter(ui, 3);
        let place = Rect::from_min_size(pos2(body.left(), top + 170.0) + shift, vec2(body.width(), 58.0));
        if press(ui, place, label, Some(if job == Job::Install { Glyph::Down } else { Glyph::Play }), true, self.busy.is_none() && found, 15.5) { self.activate(job, places, ui.ctx()); }
        let shift = stage.enter(ui, 4);
        let y = top + 256.0 + shift.y;
        if !cfg!(feature = "launcher") {
            let words = ui.painter().layout("Includes Snowcord Launcher. Closes Discord while it works.".to_owned(), regular(12.0), FAINT, body.width());
            ui.painter().galley(pos2(body.left() + 2.0 + shift.x, y - 8.0), words, FAINT);
            return top + 278.0;
        }
        let update = self.available.client.is_some() && !self.available.installed;
        if link(ui, body.left() + 2.0 + shift.x, y, if update { "Update Snowcord" } else { "Check for updates" }).1 {
            if update { self.activate(Job::Install, places, ui.ctx()); }
            else if self.preview { self.popup = Some(Popup::new("Design preview", ACCENT, "This preview does not contact GitHub.")); }
            else { self.checked = None; self.manual_check = true; }
        }
        let told = self.checking.is_some() || (!self.update_status.is_empty() && self.available.client.is_none() && !self.preview);
        let shown = glide(ui, Id::unique("update-status"), told, 0.25);
        if shown > 0.01 {
            let color = FAINT.gamma_multiply(shown);
            let text = ui.painter().layout(self.update_status.chars().take(170).collect(), regular(11.5), color, body.width() - 4.0);
            ui.painter().galley(pos2(body.left() + 2.0 + shift.x, y + 18.0), text, color);
        }
        top + 274.0 + 32.0 * shown
    }

    /// The second page: how it looks, where it installs, updates and everything else. Where it ends.
    fn settings(&mut self, ui: &mut Ui, body: Rect, top: f32, places: &Places, stage: Stage) -> f32 {
        let mut y = top;
        let mut changed = false;
        let shift = stage.enter(ui, 1);
        let sheet = Rect::from_min_size(pos2(body.left(), y) + shift, vec2(body.width(), 4.0 * 52.0 + 8.0));
        card(ui, sheet, 16, 0.0);
        for (nth, (label, value)) in [("Check for updates on launch", &mut self.appearance.automatic), ("Falling stars & snowflakes", &mut self.appearance.snow), ("Soft ambient glow", &mut self.appearance.glow), ("Interface animations", &mut self.appearance.motion)].into_iter().enumerate() {
            let row = Rect::from_min_size(sheet.min + vec2(4.0, 4.0 + nth as f32 * 52.0), vec2(sheet.width() - 8.0, 52.0));
            if nth > 0 { ui.painter().hline(row.left() + 16.0..=row.right() - 16.0, row.top(), Stroke::new(1.0, LINE)); }
            changed |= toggle(ui, row, label, value);
        }
        if changed && !self.preview { self.appearance.save(); }
        y += sheet.height() + 28.0;
        let shift = stage.enter(ui, 2);
        y = self.installs(ui, body.translate(shift), y + shift.y) - shift.y;
        if cfg!(feature = "launcher") {
            let shift = stage.enter(ui, 3);
            y = self.update_card(ui, body.translate(shift), y + shift.y) - shift.y;
        }
        let shift = stage.enter(ui, 4);
        self.buttons(ui, body.translate(shift), y + shift.y, places) - shift.y
    }

    fn update_card(&mut self, ui: &Ui, body: Rect, top: f32) -> f32 {
        let sheet = Rect::from_min_size(pos2(body.left(), top), vec2(body.width(), 118.0));
        card(ui, sheet, 16, 0.0);
        write(ui, sheet.left() + 20.0, top + 27.0, "Updates", bold(14.0), WHITE);
        let status = if self.preview { "A new stable release will appear here when available." } else { &self.update_status };
        let text = ui.painter().layout(status.chars().take(170).collect(), regular(12.0), SOFT, sheet.width() - 40.0);
        ui.painter().galley(pos2(sheet.left() + 20.0, top + 48.0), text, SOFT);
        if button(ui, Rect::from_min_size(pos2(sheet.right() - 142.0, top + 11.0), vec2(130.0, 32.0)), "Check updates", false, self.checking.is_none() && self.busy.is_none(), 12.0) {
            if self.preview { self.popup = Some(Popup::new("Design preview", ACCENT, "This preview does not contact GitHub or install updates.")); }
            else { self.checked = None; self.manual_check = true; }
        }
        if let Some((tag, _)) = &self.available.launcher {
            write(ui, sheet.left() + 20.0, top + 95.0, &format!("Launcher update: {tag}"), regular(11.5), ACCENT);
            if button(ui, Rect::from_min_size(pos2(sheet.right() - 142.0, top + 79.0), vec2(130.0, 29.0)), "Update launcher", false, self.busy.is_none(), 11.5) {
                self.start(Job::Launcher, ui.ctx());
            }
        } else {
            write(ui, sheet.left() + 20.0, top + 95.0, "Nothing installs without you pressing it.", regular(11.5), FAINT);
        }
        top + 118.0 + 20.0
    }

    /// Dragging the bar moves the window, the edges size it, and three buttons do the rest.
    fn frame(&self, ui: &Ui, all: Rect) {
        let ctx = ui.ctx();
        let send = |command| ctx.send_viewport_cmd(command);
        let full = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
        let bar = Rect::from_min_max(all.min, pos2(all.right() - 3.0 * BAR_BUTTON, all.top() + BAR));
        let held = ui.interact(bar, Id::unique("bar"), Sense::click_and_drag());
        if held.double_clicked() {
            send(ViewportCommand::Maximized(!full));
        } else if held.drag_started() {
            send(ViewportCommand::StartDrag);
        }
        for (nth, name) in ["minimize", "maximize", "close"].into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(all.right() - (3 - nth) as f32 * BAR_BUTTON, all.top()), vec2(BAR_BUTTON, BAR));
            let answer = ui.interact(rect, Id::unique(name), Sense::click());
            let hover = glide(ui, answer.id.with("hover"), answer.hovered(), 0.16);
            let (paint, at) = (ui.painter(), rect.center().round());
            paint.rect_filled(rect, CornerRadius::ZERO, (if nth == 2 { RED } else { HOVER }).gamma_multiply(hover));
            let ink = Stroke::new(1.0, mix(FAINT, if nth == 2 { INK } else { WHITE }, hover));
            match nth {
                0 => drop(paint.hline(at.x - 5.0..=at.x + 5.0, at.y, ink)),
                1 => drop(paint.rect_stroke(Rect::from_center_size(at, Vec2::splat(10.0)), CornerRadius::same(2), ink, StrokeKind::Middle)),
                _ => {
                    paint.line_segment([at + vec2(-5.0, -5.0), at + vec2(5.0, 5.0)], ink);
                    paint.line_segment([at + vec2(5.0, -5.0), at + vec2(-5.0, 5.0)], ink);
                }
            }
            if answer.clicked() {
                send(match nth {
                    0 => ViewportCommand::Minimized(true),
                    1 => ViewportCommand::Maximized(!full),
                    _ => ViewportCommand::Close,
                });
            }
        }
        if full {
            return;
        }
        ui.painter().rect_stroke(all, CornerRadius::ZERO, Stroke::new(1.0, LINE), StrokeKind::Inside);
        let Some(at) = ctx.input(|input| input.pointer.hover_pos()) else { return };
        let near = |edge: f32, at: f32| (edge - at).abs() < 5.0;
        let edge = match (near(all.left(), at.x), near(all.right(), at.x), near(all.top(), at.y), near(all.bottom(), at.y)) {
            (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
            (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
            (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
            (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
            (true, ..) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
            (_, true, ..) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
            (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
            (.., true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
            _ => return,
        };
        ctx.set_cursor_icon(edge.1);
        if ctx.input(|input| input.pointer.primary_pressed()) {
            send(ViewportCommand::BeginResize(edge.0));
        }
    }

    /// A round mark and its label. Where the label ends, and whether it was picked.
    fn radio(ui: &Ui, x: f32, y: f32, on: bool, label: &str) -> (f32, bool) {
        let end = write(ui, x + 28.0, y, label, bold(14.0), WHITE);
        let answer = ui.interact(Rect::from_min_max(pos2(x, y - 14.0), pos2(end, y + 14.0)), Id::unique(("radio", label)), sense(ui));
        let center = pos2(x + 9.0, y);
        let picked = glide(ui, answer.id.with("on"), on, 0.2);
        let hover = glide(ui, answer.id.with("hover"), answer.hovered(), 0.18);
        ui.painter().circle_stroke(center, 8.5, Stroke::new(1.5, mix(FAINT, ACCENT, picked.max(hover * 0.6))));
        if picked > 0.01 { ui.painter().circle_filled(center, 4.5 * picked, ACCENT); }
        if answer.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        (end, answer.clicked())
    }

    /// The installs to choose from. Where they end.
    fn installs(&mut self, ui: &mut Ui, body: Rect, top: f32) -> f32 {
        let (left, right) = (body.left(), body.right());
        write(ui, left + 2.0, top + 9.0, "Installation", bold(17.0), WHITE);
        write(ui, left + 2.0, top + 31.0, "The Discord Phoenix to customise", regular(12.5), FAINT);
        if button(ui, Rect::from_min_size(pos2(right - 84.0, top + 4.0), vec2(84.0, 32.0)), "Refresh", false, self.busy.is_none(), 12.0) {
            self.counted = None;
        }
        let mut y = top + 52.0;
        if self.preview || self.usual.found() {
            let path = self.usual.discord.display().to_string();
            let mut job = egui::text::LayoutJob::simple(path, regular(12.0), FAINT, right - left - 68.0);
            job.wrap.break_anywhere = true;
            let path = ui.fonts_mut(|fonts| fonts.layout_job(job));
            let height = 62.0 + path.size().y;
            card(ui, Rect::from_min_max(pos2(left, y), pos2(right, y + height)), 16, glide(ui, Id::unique("usual"), !self.elsewhere, 0.25) * 0.55);
            let (end, picked) = Self::radio(ui, left + 18.0, y + 25.0, !self.elsewhere, "Discord Phoenix");
            if picked { self.elsewhere = false; }
            if !self.elsewhere { self.badge(ui, end + 14.0, y + 25.0); }
            ui.painter().galley(pos2(left + 46.0, y + 44.0), path, FAINT);
            y += height + 14.0;
        } else {
            let text = ui.painter().layout("Discord Phoenix wasn't found. Choose its installation folder below.".to_owned(), regular(13.0), SOFT, right - left);
            ui.painter().galley(pos2(left + 2.0, y + 4.0), text.clone(), SOFT);
            y += text.size().y + 20.0;
            (self.offered, self.elsewhere) = (true, true);
        }
        if self.offered {
            let (end, picked) = Self::radio(ui, left + 18.0, y + 12.0, self.elsewhere, "Another installation");
            self.elsewhere |= picked;
            if self.elsewhere && !self.typed.trim().is_empty() {
                let places = self.places();
                if self.preview || places.found() { self.badge(ui, end + 14.0, y + 12.0); }
                else { write(ui, end + 14.0, y + 12.0, "No Discord.exe here", regular(12.0), YELLOW); }
            }
            y += 36.0;
            if self.elsewhere {
                let field = Rect::from_min_max(pos2(left, y), pos2(right - 100.0, y + 42.0));
                let id = Id::unique("folder");
                let focus = glide(ui, id.with("focus"), ui.memory(|memory| memory.has_focus(id)), 0.2);
                ui.painter().rect(field, CornerRadius::same(12), LIGHT, Stroke::new(1.0, mix(EDGE, ACCENT, focus)), StrokeKind::Inside);
                let edit = TextEdit::singleline(&mut self.typed).id(id).hint_text("Discord Phoenix folder").font(regular(13.5)).text_color(TEXT).frame(Frame::NONE);
                ui.put(field.shrink2(vec2(14.0, 11.0)), edit);
                if button(ui, Rect::from_min_max(pos2(right - 90.0, y), pos2(right, y + 42.0)), "Browse", false, true, 13.0)
                    && let Some(folder) = rfd::FileDialog::new().set_title("Pick the Discord Phoenix folder").pick_folder() {
                    self.typed = folder.display().to_string();
                }
                y += 56.0;
            }
        }
        y + 8.0
    }

    fn buttons(&mut self, ui: &Ui, body: Rect, top: f32, places: &Places) -> f32 {
        const GAP: f32 = 10.0;
        let free = self.busy.is_none() && (self.preview || places.found());
        let running = !self.preview && places.running();
        let width = ((body.width() - GAP) / 2.0).floor();
        let rows = [
            (Job::Install, if cfg!(feature = "launcher") { "Install / Update" } else { "Install" }, free),
            (Job::Repair, "Repair", free),
            (Job::Start, if running { "Restart Discord" } else { "Start Discord" }, free),
            (Job::Uninstall, "Uninstall", free && (self.preview || self.count.some())),
        ];
        for (nth, (job, label, on)) in rows.into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(body.left() + (nth % 2) as f32 * (width + GAP), top + (nth / 2) as f32 * 56.0), vec2(width, 46.0));
            if button(ui, rect, label, nth == 0, on, 13.5) { self.activate(job, places, ui.ctx()); }
        }
        let (mut x, mut y) = (body.left() + 2.0, top + 134.0);
        for (nth, words) in ["Help and support", "Credits", "Choose another folder"].into_iter().enumerate() {
            if nth == 2 && self.offered { break; }
            if nth == 2 && body.width() < 400.0 { (x, y) = (body.left() + 2.0, y + 28.0); }
            let (end, pressed) = link(ui, x, y, words);
            x = end + 24.0;
            match nth {
                _ if !pressed => {}
                0 => self.popup = Some(Popup::new("Support", WHITE, SUPPORT)),
                1 => self.popup = Some(Popup::new("About Snowcord", WHITE, format!("{CREDITS}\n\nInstaller {}\nEngine {RUNTIME_ID}, with {PLUGINS} plugins", env!("CARGO_PKG_VERSION")))),
                _ => (self.offered, self.elsewhere) = (true, true),
            }
        }
        y + 28.0
    }

    /// What the pop-up says now: what is going on, what came of it, or a question.
    fn current(&self) -> Option<View> {
        if let Some((job, _)) = &self.busy {
            let title = match job {
                Job::Install => "Installing",
                Job::Repair => "Repairing",
                Job::Uninstall => "Removing",
                Job::Start => "Starting Discord",
                Job::Launcher => "Updating launcher",
            };
            let text = if cfg!(feature = "launcher") { "Downloading and verifying the stable release. This may take a few minutes. Discord will not be restarted automatically." } else { "This takes a few seconds, or a minute if Discord has only just started." };
            return Some(View { title: title.to_owned(), color: ACCENT, text: text.to_owned(), buttons: vec![], busy: true });
        }
        let popup = self.popup.as_ref()?;
        Some(View { title: popup.title.clone(), color: popup.color, text: popup.text.clone(), buttons: popup.buttons.clone(), busy: false })
    }

    /// The pop-up over everything else. It eases in, takes the size of what it says next, and eases out.
    fn popup(&mut self, ui: &mut Ui, all: Rect) {
        let now = ui.input(|input| input.time);
        let current = self.current();
        let open = current.is_some();
        let shown = glide(ui, Id::unique("popup-shown"), open, if open { 0.28 } else { 0.18 });
        if let Some(view) = current {
            if self.view.as_ref() != Some(&view) || !self.view_open {
                self.view_at = now;
                if !self.view_open { self.opened += 1; }
            }
            self.view = Some(view);
        } else if shown <= 0.0 {
            self.view = None;
        }
        self.view_open = open;
        let Some(view) = self.view.clone() else { return };
        let moving = moves(ui);
        let age = if moving { (now - self.view_at) as f32 } else { 9.0 };
        let said = settle(age / 0.35);

        // Longer texts read better from the left, in a wider pop-up.
        let long = view.text.len() > 260;
        let wide = if long { 600.0 } else { 420.0 };
        let mut job = egui::text::LayoutJob::simple(view.text.clone(), regular(14.5), SOFT, wide - 64.0);
        job.halign = if long { Align::LEFT } else { Align::Center };
        job.sections.iter_mut().for_each(|section| section.format.line_height = Some(21.0));
        let text = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let title = ui.painter().layout_no_wrap(view.title.clone(), bold(21.0), WHITE);
        let target = vec2(wide, 132.0 + title.size().y + text.size().y + if view.buttons.is_empty() { 32.0 } else { 28.0 + 46.0 + 28.0 }).round();
        let id = Id::unique(("popup-size", self.opened));
        let seconds = if moving { 0.22 } else { 0.0 };
        let size = vec2(ui.ctx().animate_value_with_time(id.with("x"), target.x, seconds), ui.ctx().animate_value_with_time(id.with("y"), target.y, seconds));

        let layer = LayerId::new(Order::Foreground, Id::unique("popup"));
        let scale = 0.95 + 0.05 * shown;
        let center = all.center().round();
        ui.ctx().set_transform_layer(layer, TSTransform::new(center.to_vec2() * (1.0 - scale) + vec2(0.0, (1.0 - shown) * 12.0), scale));
        let mut pressed = None;
        ui.scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(all), |ui| {
            // Nothing under it can be pressed, but the window can still be moved and closed.
            let shade = ui.interact(Rect::from_min_max(pos2(all.left(), all.top() + BAR), all.max), Id::unique("shade"), Sense::click_and_drag());
            ui.set_opacity(shown);
            ui.painter().rect_filled(all.expand(80.0), CornerRadius::ZERO, Color32::from_black_alpha(0xB4));
            // On whole pixels, so that its edges stay sharp.
            let rect = Rect::from_min_size((center - size / 2.0).round(), size.round());
            let body = ui.interact(rect, Id::unique("popup-body"), Sense::click_and_drag());
            shadow(ui, rect, 24, 18, 60, Color32::from_black_alpha(0xE0));
            shadow(ui, rect, 24, 0, 46, view.color.gamma_multiply(0.07));
            ui.painter().rect(rect, CornerRadius::same(24), PANEL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
            light(&ui.painter().with_clip_rect(rect.shrink(1.0)), pos2(rect.center().x, rect.top() + 58.0), vec2(150.0, 90.0), view.color, 0.10);
            ui.set_clip_rect(rect);
            ui.set_opacity(shown * said);
            mark(ui, pos2(rect.center().x, rect.top() + 62.0), &view, age);
            let lift = (1.0 - said) * 8.0;
            let mut y = rect.top() + 112.0 + lift;
            ui.painter().galley(pos2(rect.center().x - title.size().x / 2.0, y), title.clone(), WHITE);
            y += title.size().y + 12.0;
            ui.painter().galley(pos2(if long { rect.left() + 32.0 } else { rect.center().x }, y), text.clone(), SOFT);
            y += text.size().y + 28.0;
            let count = view.buttons.len().max(1) as f32;
            let across = if long { 200.0 } else { (rect.width() - 56.0 - (count - 1.0) * 10.0) / count };
            let left = rect.center().x - (across * count + (count - 1.0) * 10.0) / 2.0;
            ui.set_clip_rect(all);
            for (nth, (label, press)) in view.buttons.iter().enumerate() {
                let place = Rect::from_min_size(pos2(left + nth as f32 * (across + 10.0), y), vec2(across, 46.0));
                if button(ui, place, label, nth == 0, true, 14.5) { pressed = Some(*press); }
            }
            if shade.clicked() && !body.hovered() { pressed = pressed.or(Some(Press::Close)); }
        });
        if ui.input(|input| input.key_pressed(egui::Key::Escape)) { pressed = Some(Press::Close); }
        if !open || self.busy.is_some() { return; }
        match pressed {
            Some(Press::Go(job)) => self.start(job, ui.ctx()),
            Some(Press::Close) => self.popup = None,
            None => {}
        }
    }
}

/// What a pop-up shows. It outlives the pop-up, for the time that one takes to fade.
#[derive(Clone, PartialEq)]
struct View {
    title: String,
    color: Color32,
    text: String,
    buttons: Vec<(&'static str, Press)>,
    busy: bool,
}

/// The round sign of a pop-up, which draws itself: work going on, done, failed, a question or a note.
fn mark(ui: &Ui, center: Pos2, view: &View, age: f32) {
    let (color, line) = (view.color, Stroke::new(2.6, view.color));
    ui.painter().circle_filled(center, 27.0 * (0.8 + 0.2 * settle(age / 0.4)), color.gamma_multiply(0.10));
    if view.busy {
        ui.painter().circle_stroke(center, 26.0, Stroke::new(2.4, color.gamma_multiply(0.16)));
        if moves(ui) {
            let time = ui.input(|input| input.time) as f32;
            let share = 0.32 + 0.16 * (time * 2.1).sin();
            trace(ui, &arc(center, 26.0, (time * 0.75).fract(), share), 1.0, Stroke::new(2.6, color));
            ui.ctx().request_repaint();
        }
        for nth in 0..3 {
            let beat = if moves(ui) { ((ui.input(|input| input.time) as f32 * 1.1 - nth as f32 * 0.16).fract() * TAU).sin().max(0.0) } else { 0.5 };
            ui.painter().circle_filled(center + vec2((nth as f32 - 1.0) * 9.0, -beat * 2.5), 2.3, color.gamma_multiply(0.45 + 0.55 * beat));
        }
        return;
    }
    trace(ui, &arc(center, 26.0, 0.0, 1.0), settle(age / 0.55), Stroke::new(1.8, color.gamma_multiply(0.75)));
    let part = settle((age - 0.18) / 0.4);
    if part <= 0.0 { return; }
    let at = |x: f32, y: f32| center + vec2(x, y);
    match color {
        GREEN => trace(ui, &[at(-10.0, 1.0), at(-3.0, 8.0), at(11.0, -7.0)], part, line),
        RED => {
            trace(ui, &[at(-8.0, -8.0), at(8.0, 8.0)], part * 2.0, line);
            if part > 0.5 { trace(ui, &[at(8.0, -8.0), at(-8.0, 8.0)], part * 2.0 - 1.0, line); }
        }
        YELLOW => {
            trace(ui, &[at(0.0, -11.0), at(0.0, 3.0)], part, line);
            ui.painter().circle_filled(at(0.0, 10.0), 2.0 * part, color);
        }
        _ => {
            ui.painter().circle_filled(at(0.0, -9.0), 2.0 * part, color);
            trace(ui, &[at(0.0, -2.0), at(0.0, 11.0)], part, line);
        }
    }
}

impl eframe::App for Window {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let motion = self.appearance.motion;
        ui.ctx().data_mut(|d|d.insert_temp(Id::unique("motion"),motion));
        let now=ui.input(|i|i.time);
        let started=*self.intro_started.get_or_insert(now);
        let elapsed=(now-started) as f32;
        let (logo_alpha,travel,reveal)=intro(elapsed,motion);
        ui.ctx().data_mut(|d|d.insert_temp(Id::unique("intro-ready"),reveal>=1.0));
        let places = self.places();
        self.catch_up(&places, ui.ctx());
        if cfg!(feature = "launcher") { self.poll_updates(&places, ui.ctx()); }
        // Discord may open, close or update meanwhile. Behind other windows it draws less often.
        let focused = ui.input(|input| input.viewport().focused.unwrap_or(true));
        ui.ctx().request_repaint_after(Duration::from_millis(if !motion { 200 } else if focused { 16 } else { 60 }));
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let all = ui.max_rect();
            ui.painter().rect_filled(all, CornerRadius::ZERO, DARK);
            if logo_alpha == 0.0 { return; }
            ui.set_opacity(reveal);
            let time=if motion { now as f32 } else { 0.0 };
            let left=all.left()+all.width()*0.085;
            let logo_top=all.top()+all.height()*0.29;
            if self.appearance.glow {
                light(ui.painter(),pos2(left+90.0+(time*0.13).sin()*24.0,logo_top+60.0+(time*0.17).cos()*16.0),Vec2::splat(all.height()*0.55),GLOW,0.20);
                light(ui.painter(),pos2(all.right()-all.width()*0.18+(time*0.1).cos()*40.0,all.bottom()+60.0),vec2(all.width()*0.55,all.height()*0.5),GLOW,0.16);
            }
            if self.appearance.snow && motion { winter(ui,all); }
            if self.appearance.glow && motion { cursor_glow(ui,all); }
            ui.set_opacity(logo_alpha);
            let origin=all.center()-Vec2::splat(40.0);
            let destination=pos2(left,logo_top);
            let logo_at=origin+(destination-origin)*travel;
            ui.painter().image(self.logo.id(),Rect::from_min_size(logo_at,Vec2::splat(80.0)),WHOLE,Color32::WHITE);

            let entrance=Stage {age:elapsed-ENTRANCE,side:0.0,moves:motion};
            let title_top=logo_top+122.0;
            for (index,line) in ["Your client,","your way."].into_iter().enumerate() {
                let shift=entrance.enter(ui,index);
                ui.painter().text(pos2(left,title_top+index as f32*60.0)+shift,Align2::LEFT_TOP,line,bold(54.0),WHITE);
            }
            let shift=entrance.enter(ui,2);
            write(ui,left+2.0,title_top+146.0+shift.y,if cfg!(feature="launcher") {"Launch and pick up right where you left off."} else {"Make yourself at home."},regular(15.5),SOFT);
            let shift=entrance.enter(ui,3);
            let (words,color)=if self.preview {("Preview",ACCENT)} else if !places.found() {("Discord Phoenix not found",YELLOW)} else {self.state()};
            let words=ui.painter().layout_no_wrap(if words=="Installed" {"Snowcord is installed"} else if words=="Not installed" {"Ready to install"} else {words}.to_owned(),regular(12.5),SOFT);
            let pill=Rect::from_min_size(pos2(left,title_top+176.0)+shift,vec2(words.size().x+42.0,32.0));
            ui.painter().rect(pill,CornerRadius::same(16),PANEL,Stroke::new(1.0,LINE),StrokeKind::Inside);
            dot(ui,pos2(pill.left()+17.0,pill.center().y),color);
            ui.painter().galley(pos2(pill.left()+28.0,pill.center().y-words.size().y/2.0),words,SOFT);
            write(ui,all.left()+28.0,all.bottom()-24.0,&format!("Snowcord {}",env!("CARGO_PKG_VERSION")),regular(11.5),FAINT);

            // The panel, as tall as its page.
            let shift=entrance.enter(ui,2);
            let panel_alpha=entrance.at(2);
            let turned=glide(ui,Id::unique("page"),self.preferences,0.34);
            let top=logo_top-48.0;
            let short=self.short.min(all.bottom()-40.0-top);
            let height=short+(all.bottom()-40.0-top-short)*turned;
            let panel=Rect::from_min_size(pos2(all.left()+all.width()*0.52,top)+shift,vec2(all.width()*0.40,height));
            shadow(ui,panel,26,20,70,Color32::from_black_alpha(0xC0));
            ui.painter().rect(panel,CornerRadius::same(26),PANEL,Stroke::new(1.0,LINE),StrokeKind::Inside);

            let track=Rect::from_min_size(panel.min+vec2(18.0,18.0),vec2(panel.width()-36.0,48.0));
            ui.painter().rect_filled(track,CornerRadius::same(15),RAISED);
            let half=(track.width()-8.0)/2.0;
            let pill=Rect::from_min_size(track.min+vec2(4.0+turned*half,4.0),vec2(half,40.0));
            shadow(ui,pill,12,3,14,Color32::from_black_alpha(0x90));
            ui.painter().rect_filled(pill,CornerRadius::same(12),Color32::from_rgb(232,234,239));
            for (index,label) in [if cfg!(feature="launcher") {"Launch"} else {"Install"},"Preferences"].into_iter().enumerate() {
                let rect=Rect::from_min_size(track.min+vec2(4.0+index as f32*half,4.0),vec2(half,40.0));
                let response=ui.interact(rect,Id::unique(("reference-tab",index)),sense(ui));
                let under=if index==1 {turned} else {1.0-turned};
                let hover=glide(ui,response.id.with("hover"),response.hovered() || response.has_focus(),0.18);
                ui.painter().text(rect.center(),Align2::CENTER_CENTER,label,bold(14.0),mix(mix(FAINT,WHITE,hover),INK,under));
                if response.hovered() {ui.ctx().set_cursor_icon(CursorIcon::PointingHand);}
                if response.clicked() && self.preferences!=(index==1) {(self.preferences,self.page_at)=(index==1,now);}
            }
            let body=Rect::from_min_max(pos2(track.left(),track.bottom()+16.0),pos2(track.right(),panel.bottom()-12.0));
            // The page just chosen comes from the side of its tab.
            let stage=if self.page_at>0.0 {Stage {age:(now-self.page_at) as f32,side:if self.preferences {1.0} else {-1.0},moves:motion}} else {Stage {age:entrance.age-0.1,..entrance}};
            ui.set_opacity(panel_alpha);
            // The bar for scrolling stands beside the page.
            ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_max(body.min,pos2(panel.right()-5.0,body.bottom()))),|ui| {
                ui.style_mut().spacing.scroll=egui::style::ScrollStyle::floating();
                egui::ScrollArea::vertical().id_salt(("main-panel",self.preferences)).auto_shrink([false,false]).show(ui,|ui| {
                    let start=ui.cursor().min.y;
                    let end=if self.preferences {self.settings(ui,body,start,&places,stage)} else {self.reference_form(ui,body,start,&places,stage)};
                    if !self.preferences {self.short=end-start+94.0;}
                    ui.allocate_space(vec2(body.width(),end-start));
                });
            });
            if reveal == 0.0 { return; }
            ui.set_opacity(reveal);
            self.popup(ui, all);
            self.frame(ui, all);
        });
    }
}

fn mix(a:Color32,b:Color32,t:f32)->Color32 {
    let channel=|a:u8,b:u8| (a as f32+(b as f32-a as f32)*t.clamp(0.0,1.0)).round() as u8;
    Color32::from_rgb(channel(a.r(),b.r()),channel(a.g(),b.g()),channel(a.b(),b.b()))
}

fn click_halo(ui:&Ui,rect:Rect,id:Id,clicked:bool,motion:bool) {
    if !motion {return;}
    let now=ui.input(|i|i.time);
    if clicked {ui.ctx().data_mut(|d|d.insert_temp(id.with("clicked-at"),now));}
    if let Some(at)=ui.ctx().data(|d|d.get_temp::<f64>(id.with("clicked-at"))) {
        let progress=((now-at)/0.42) as f32;
        if (0.0..1.0).contains(&progress) {
            ui.painter().rect_stroke(rect.expand(progress*5.0),CornerRadius::same(13),Stroke::new(1.0,ACCENT.gamma_multiply((1.0-progress)*0.3)),StrokeKind::Outside);
            ui.ctx().request_repaint();
        }
    }
}

fn toggle(ui:&Ui,rect:Rect,label:&str,value:&mut bool)->bool {
    let response=ui.interact(rect,Id::unique(("preference",label)),sense(ui));
    if response.clicked() { *value=!*value; }
    let position=ui.ctx().animate_bool_with_time(response.id.with("switch"),*value,if moves(ui) {0.3}else{0.0});
    let hover=glide(ui,response.id.with("hover"),response.hovered() || response.has_focus(),0.18);
    let press=glide(ui,response.id.with("press"),response.is_pointer_button_down_on(),0.08);
    // A little past its place and back.
    let p=position-1.0;
    let spring=if moves(ui) {(1.0+2.70158*p*p*p+1.70158*p*p).clamp(-0.06,1.06)}else{position};
    ui.painter().rect_filled(rect.shrink2(vec2(2.0,3.0)),CornerRadius::same(12),HOVER.gamma_multiply(hover*0.7));
    write(ui,rect.left()+16.0+if moves(ui){hover*2.0}else{0.0},rect.center().y,label,regular(13.5),mix(TEXT,WHITE,hover));
    let track=Rect::from_center_size(pos2(rect.right()-36.0,rect.center().y),vec2(40.0,22.0));
    ui.painter().rect_filled(track,CornerRadius::same(11),mix(EDGE,ACCENT,position));
    let knob=vec2(15.0+press*3.0,15.0);
    let x=track.left()+11.0+spring*18.0+press*if *value {-1.5}else{1.5};
    ui.painter().rect_filled(Rect::from_center_size(pos2(x,track.center().y),knob),CornerRadius::same(8),mix(SOFT,Color32::WHITE,position));
    if response.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
    response.clicked()
}

/// Faint light that follows the pointer a little behind it.
fn cursor_glow(ui: &Ui, all: Rect) {
    let id = Id::unique("cursor-glow");
    let content = Rect::from_min_max(pos2(all.left(), all.top() + BAR), all.max);
    let over = ui.ctx().pointer_hover_pos().filter(|at| content.contains(*at));
    let shown = glide(ui, id, over.is_some(), 0.4);
    let before = ui.ctx().data(|data| data.get_temp::<Pos2>(id));
    let Some(to) = over.or(before) else { return };
    let from = before.filter(|_| shown > 0.0).unwrap_or(to);
    let at = from + (to - from) * (1.0 - (-ui.input(|input| input.stable_dt).min(0.1) * 9.0).exp());
    ui.ctx().data_mut(|data| data.insert_temp(id, at));
    light(&ui.painter().with_clip_rect(content), at, Vec2::splat(170.0), GLOW, 0.13 * shown);
}

fn winter(ui: &Ui, all: Rect) {
    let paint = ui.painter().with_clip_rect(all.shrink2(vec2(8.0, BAR)));
    let time = ui.input(|input| input.time) as f32;
    let ink = Color32::from_rgba_unmultiplied(205, 235, 255, 102);
    for i in 0..28 {
        let seed = i as f32;
        let y=(seed*83.7+time*(13.0+seed%9.0)).rem_euclid(all.height()+20.0)-10.0;
        let x=(seed*137.3+(time*0.35+seed).sin()*16.0).rem_euclid(all.width());
        let at=all.min+vec2(x,y);
        let radius=if i%2==0 {3.0+seed%3.0*0.45}else{3.4+seed%3.0*0.45};
        if i%2==0 {
            // Five-point stars, triangulated around their center without overlapping fills.
            let points:Vec<_>=(0..10).map(|p| {
                let angle=-TAU/4.0+p as f32*TAU/10.0+time*0.07;
                at+Vec2::angled(angle)*radius*if p%2==0 {1.0}else{0.44}
            }).collect();
            for p in 0..10 {paint.add(egui::Shape::convex_polygon(vec![at,points[p],points[(p+1)%10]],ink,Stroke::NONE));}
        } else {
            // Six arms with small branches keep even the mini flakes recognizable.
            for arm in 0..6 {
                let direction=Vec2::angled(arm as f32*TAU/6.0+time*0.04);
                paint.line_segment([at,at+direction*radius],Stroke::new(0.65,ink));
                let branch=at+direction*radius*0.62;
                for side in [-1.0,1.0] {
                    let angle=arm as f32*TAU/6.0+time*0.04+side*TAU/7.0;
                    paint.line_segment([branch,branch-Vec2::angled(angle)*radius*0.3],Stroke::new(0.6,ink));
                }
            }
        }
    }
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let spare = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, bytes, family) in [
        ("inter", include_bytes!("../assets/Inter-Regular.ttf").as_slice(), FontFamily::Proportional),
        ("inter bold", include_bytes!("../assets/Inter-SemiBold.ttf").as_slice(), FontFamily::Name("bold".into())),
    ] {
        fonts.font_data.insert(name.to_owned(), FontData::from_static(bytes).into());
        // Letters it lacks, as in a folder's name, come from the fonts that ship with the window.
        fonts.families.insert(family, [name.to_owned()].into_iter().chain(spare.iter().cloned()).collect());
    }
    fonts
}

pub fn open(folder: Option<PathBuf>) -> Result<(), String> {
    let preview = cfg!(feature = "installer-preview");
    let usual = if preview { Places::preview() } else { Places::new(folder)? };
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/snowcord-mark.png")).map_err(|why| format!("Could not load the Snowcord mark: {why}"))?;
    let picture = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let viewport = ViewportBuilder::default().with_inner_size([1120.0, 780.0]).with_min_inner_size([1000.0, 720.0]).with_decorations(false).with_icon(icon);
    let options = eframe::NativeOptions { viewport, centered: true, persist_window: false, ..Default::default() };
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(fonts());
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            let mut visuals = egui::Visuals::dark();
            visuals.selection.bg_fill = ACCENT.gamma_multiply(0.35);
            visuals.selection.stroke = Stroke::new(1.0, TEXT);
            visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
            cc.egui_ctx.set_visuals(visuals);
            let logo = cc.egui_ctx.load_texture("logo", picture, egui::TextureOptions::LINEAR);
            Ok(Box::new(Window::new(preview, logo, usual, if preview { Appearance::default() } else { Appearance::load() })))
        }),
    )
    .map_err(|why| why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_reveals_controls_only_after_logo_arrives() {
        assert_eq!(intro(0.0,true),(0.0,0.0,0.0));
        assert_eq!(intro(0.999,true),(0.0,0.0,0.0));
        assert_eq!(intro(1.0,true),(0.0,0.0,0.0));
        assert!(intro(1.05,true).0>0.0);
        let (alpha,travel,reveal)=intro(1.275,true);
        assert!(alpha>0.0 && alpha<1.0 && travel==0.0 && reveal==0.0);
        assert_eq!(intro(1.65,true),(1.0,0.0,0.0));
        let (alpha,travel,reveal)=intro(2.2,true);
        assert_eq!(alpha,1.0);
        assert!(travel>0.0 && travel<1.0 && reveal==0.0);
        let (alpha,travel,reveal)=intro(2.95,true);
        assert_eq!((alpha,travel),(1.0,1.0));
        assert!(reveal>0.0 && reveal<1.0);
        assert_eq!(intro(3.25,true),(1.0,1.0,1.0));
        assert_eq!(intro(0.0,false),(1.0,1.0,1.0));
    }

    #[test]
    fn preference_switch_responds_to_click() {
        let ctx=egui::Context::default();
        let mut value=false;
        let at=pos2(60.0,24.0);
        let _=ctx.run_ui(egui::RawInput::default(),|ui| { toggle(ui,Rect::from_min_size(pos2(0.0,0.0),vec2(300.0,48.0)),"Snow",&mut value); });
        for pressed in [true,false] {
            let mut input=egui::RawInput::default();
            input.events.push(egui::Event::PointerMoved(at));
            input.events.push(egui::Event::PointerButton {pos:at,button:egui::PointerButton::Primary,pressed,modifiers:egui::Modifiers::NONE});
            let _=ctx.run_ui(input,|ui| { toggle(ui,Rect::from_min_size(pos2(0.0,0.0),vec2(300.0,48.0)),"Snow",&mut value); });
        }
        assert!(value);
    }

    #[test]
    fn a_page_comes_in_part_by_part_and_stays() {
        let stage = Stage { age: 0.1, side: 1.0, moves: true };
        assert!(stage.at(0) > stage.at(1) && stage.at(9) == 0.0);
        assert_eq!(Stage { age: 5.0, ..stage }.at(9), 1.0);
        assert_eq!(Stage { age: 0.0, moves: false, ..stage }.at(9), 1.0);
        assert_eq!((settle(0.0), settle(1.0), settle(7.0)), (0.0, 1.0, 1.0));
    }

    #[test]
    fn a_click_opens_the_pop_up_and_another_closes_it() {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts());
        let logo = ctx.load_texture("click-test", egui::ColorImage::from_rgba_unmultiplied([1, 1], &[255; 4]), egui::TextureOptions::LINEAR);
        let mut window = Window::new(true, logo, Places::preview(), Appearance::default());
        let mut time = 0.0;
        let mut draw = |window: &mut Window, seconds: f64, events: Vec<egui::Event>| {
            time += seconds;
            let input = egui::RawInput { time: Some(time), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1120.0, 780.0))), events, ..Default::default() };
            let _ = ctx.run_ui(input, |ui| eframe::App::ui(window, ui, &mut eframe::Frame::_new_kittest()));
        };
        let click = |at: Pos2, pressed| vec![egui::Event::PointerMoved(at), egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }];
        let launch = pos2(800.0, 468.0);
        draw(&mut window, 0.0, vec![]);
        // Not while the opening plays.
        for pressed in [true, false] { draw(&mut window, 0.5, click(launch, pressed)); }
        assert!(window.popup.is_none());
        for _ in 0..12 { draw(&mut window, 0.5, vec![]); }
        for pressed in [true, false] { draw(&mut window, 0.05, click(launch, pressed)); }
        assert!(window.popup.is_some());
        for _ in 0..8 { draw(&mut window, 0.1, vec![]); }
        // Beside it.
        for pressed in [true, false] { draw(&mut window, 0.05, click(pos2(40.0, 700.0), pressed)); }
        assert!(window.popup.is_none() && window.view.is_some());
        for _ in 0..8 { draw(&mut window, 0.1, vec![]); }
        assert!(window.view.is_none());
    }

    #[test]
    fn preview_actions_never_start_workers() {
        let ctx = egui::Context::default();
        let logo = ctx.load_texture("preview-test", egui::ColorImage::from_rgba_unmultiplied([1, 1], &[255; 4]), egui::TextureOptions::LINEAR);
        let mut window = Window::new(true, logo, Places::preview(), Appearance::default());
        for job in [Job::Install, Job::Repair, Job::Uninstall, Job::Start, Job::Launcher] {
            window.start(job, &ctx);
            assert!(window.busy.is_none());
            assert_eq!(window.popup.as_ref().map(|popup| popup.title.as_str()), Some("Design preview"));
        }
    }
}
