//! Snowcord installer: restrained charcoal panels, clear actions and a small ice-blue mark.

use std::{f32::consts::TAU, path::PathBuf, sync::mpsc, thread, time::{Duration, Instant}};

use eframe::egui::{
    self, Align2, CentralPanel, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, LayerId, Order, Rect, ResizeDirection, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, Ui, Vec2, ViewportBuilder, ViewportCommand, pos2, vec2,
};

use crate::places::{Count, PLUGINS_ID, Places, RUNTIME_ID, SUNBIRD};

pub const TITLE: &str = if cfg!(feature = "launcher") { "Snowcord Launcher" } else { "Snowcord Installer" };
const SUPPORT: &str = "Discord starts without the Snowcord tabs: start it from here, not from its own shortcut.\nIt takes long to open: the first start after an update can take two minutes. Don't open it again meanwhile.\nIt keeps crashing: after two bad starts it opens with every plugin off. Turn off the last ones you turned on.\nSomething is missing: press Reinstall / Repair, then restart Discord.\n\nEmail: snowcord.inquiry@gmail.com";
const CREDITS: &str = "Snowcord is an independent fork maintained by hollowpeople. ChatGPT and Claude assisted with development.\nBased on Legalcord Phoenix by conciers and the Sunbird, Illegalcord, Equicord and Vencord projects.\nLicenses and original notices are retained. Releases: github.com/hollowpeople/snowcord.";
const ACCENT: Color32 = Color32::from_rgb(0x8B, 0xC8, 0xFF);

const LIGHT: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x31);
const DARK: Color32 = Color32::from_rgb(0x23, 0x24, 0x28);
const FILL: Color32 = Color32::from_rgb(0x1E, 0x1F, 0x22);
const HOVER: Color32 = Color32::from_rgb(0x35, 0x37, 0x3C);
const WHITE: Color32 = Color32::from_rgb(0xF2, 0xF3, 0xF5);
const TEXT: Color32 = Color32::from_rgb(0xE5, 0xE7, 0xEB);
const SOFT: Color32 = Color32::from_rgb(0xB5, 0xBA, 0xC1);
const FAINT: Color32 = Color32::from_rgb(0x94, 0x9B, 0xA4);
const LINE: Color32 = Color32::from_rgb(0x41, 0x43, 0x4A);
const EDGE: Color32 = Color32::from_rgb(0x3A, 0x3C, 0x43);
const RED: Color32 = Color32::from_rgb(0xF2, 0x75, 0x7A);
const YELLOW: Color32 = Color32::from_rgb(0xE4, 0xBB, 0x73);
const GREEN: Color32 = Color32::from_rgb(0x7F, 0xD1, 0xA5);

/// Space left and right of everything.
const SIDE: f32 = 36.0;
const BAR: f32 = 36.0;
const BAR_BUTTON: f32 = 46.0;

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
    Start,
    Sunbird,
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

struct Window {
    preview: bool,
    logo: TextureHandle,
    /// Discord's usual folder, and the one the user gave.
    usual: Places,
    elsewhere: bool,
    /// Whether the row for another folder shows.
    offered: bool,
    typed: String,
    count: Count,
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

/// One accented primary action; secondary actions stay quiet.
fn button(ui: &Ui, rect: Rect, label: &str, main: bool, on: bool, size: f32) -> bool {
    let answer = ui.interact(rect, Id::unique(("button", label)), if on { Sense::click() } else { Sense::hover() });
    let over = on && answer.hovered();
    let (fill, ink) = match (main, over) {
        (true, false) => (ACCENT, FILL),
        (true, true) => (Color32::from_rgb(0xAB, 0xD8, 0xFF), FILL),
        (false, false) => (LIGHT, TEXT),
        (false, true) => (HOVER, TEXT),
    };
    let dim = |color: Color32| if on { color } else { color.gamma_multiply(0.4) };
    ui.painter().rect(rect, CornerRadius::same(7), dim(fill), if main { Stroke::NONE } else { Stroke::new(1.0, dim(EDGE)) }, StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, bold(size), dim(ink));
    if over {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    answer.clicked()
}

/// Words that open or do something, underlined under the pointer. Where they end, and whether they
/// were pressed.
fn link(ui: &Ui, x: f32, y: f32, words: &str) -> (f32, bool) {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), regular(14.0), ACCENT);
    let rect = Rect::from_min_size(pos2(x, y - galley.size().y / 2.0), galley.size());
    let answer = ui.interact(rect.expand2(vec2(6.0, 3.0)), Id::unique(("link", words)), Sense::click());
    ui.painter().galley(rect.min, galley, ACCENT);
    if answer.hovered() {
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, ACCENT));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (rect.right(), answer.clicked())
}

fn separator(ui: &Ui, x: f32, y: f32) {
    ui.painter().vline(x, y - 9.0..=y + 9.0, Stroke::new(1.0, LINE));
}

/// Restarts Discord when it is open, so that what was just installed runs. What came of it, to go
/// after what the install said. The install itself is fine either way.
fn restart(places: &Places) -> String {
    if !places.running() {
        return ".\nIt runs the next time you start Discord from here".to_owned();
    }
    if let Some(left) = places.settling() {
        thread::sleep(left);
    }
    match places.launch() {
        Ok(_) => ".\nDiscord is restarting to apply it. That can take two minutes, so don't open it again meanwhile".to_owned(),
        Err(why) => format!(".\nDiscord couldn't be restarted: {why}. Press Restart Discord to apply it"),
    }
}

impl Window {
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
                Job::Install => places.install(false).map(|said| said + &restart(&places)),
                Job::Repair => places.install(true).map(|said| said + &restart(&places)),
                Job::Uninstall => places.uninstall(),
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
            let restart = if *job == Job::Uninstall && places.running() { "\nRestart Discord to see the change." } else { "" };
            if *job == Job::Launcher && said.is_ok() { ctx.send_viewport_cmd(ViewportCommand::Close); }
            self.popup = Some(match (job, said) {
                (_, Err(why)) => Popup::new("Something went wrong", RED, why),
                (Job::Install, Ok(said)) => Popup::new("Installed!", GREEN, format!("Snowcord was successfully installed!\n{said}.")),
                (Job::Repair, Ok(said)) => Popup::new("Repaired!", GREEN, format!("Snowcord was successfully repaired!\n{said}.")),
                (Job::Uninstall, Ok(said)) => Popup::new("Uninstalled!", GREEN, format!("{said}.{restart}")),
                (Job::Launcher, Ok(said)) => Popup::new("Launcher updated", GREEN, said),
                (Job::Start, Ok(said)) => Popup::new("Starting Discord", GREEN, format!("{said}.\nAfter an update the first start can take two minutes before a window shows. Don't open Discord again meanwhile.")),
            });
            (self.busy, self.counted) = (None, None);
            if cfg!(feature = "launcher") { self.checked = None; }
        }
        if self.busy.is_none() && self.counted.as_ref() != Some(&places.discord) {
            self.count = places.count();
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
        if self.checking.is_none() && self.busy.is_none() && (self.checked.as_ref() != Some(&places.discord)
            || self.last_check.is_some_and(|time| time.elapsed() >= Duration::from_secs(1800))) {
            let (tell, told) = mpsc::channel();
            let (folder, ctx) = (places.discord.clone(), ctx.clone());
            self.checked = Some(folder.clone());
            self.last_check = Some(Instant::now());
            self.available = crate::updates::Available::default();
            self.update_status = "Checking for stable updates...".into();
            thread::spawn(move || { let _ = tell.send(crate::updates::check(&folder)); ctx.request_repaint(); });
            self.checking = Some(told);
        }
    }

    fn update_card(&mut self, ui: &Ui, all: Rect) {
        let left = all.left() + SIDE;
        let top = all.top() + 176.0;
        let right = all.right() - SIDE;
        let card = Rect::from_min_max(pos2(left, top), pos2(right, top + 104.0));
        ui.painter().rect(card, CornerRadius::same(8), LIGHT, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        write(ui, left + 20.0, top + 22.0, "Snowcord updates", bold(15.0), TEXT);
        let status = if self.preview { "A new stable release will appear here when available." } else { &self.update_status };
        let status: String = status.chars().take(170).collect();
        let text = ui.painter().layout(status, regular(12.0), SOFT, right - left - 194.0);
        ui.painter().galley(pos2(left + 20.0, top + 40.0), text, SOFT);
        if button(ui, Rect::from_min_size(pos2(right - 150.0, top + 16.0), vec2(132.0, 32.0)), "Check updates", false, self.checking.is_none() && self.busy.is_none(), 12.0) {
            if self.preview { self.popup = Some(Popup::new("Design preview", ACCENT, "This preview does not contact GitHub or install updates.")); }
            else { self.checked = None; }
        }
        if let Some((tag, _)) = &self.available.launcher {
            write(ui, left + 20.0, top + 86.0, &format!("Launcher update available: {tag}"), regular(11.5), ACCENT);
            if button(ui, Rect::from_min_size(pos2(right - 150.0, top + 63.0), vec2(132.0, 29.0)), "Update launcher", false, self.busy.is_none(), 11.5) {
                self.start(Job::Launcher, ui.ctx());
            }
        } else {
            write(ui, left + 20.0, top + 86.0, "Client and launcher updates are offered here. Nothing installs silently.", regular(11.5), FAINT);
        }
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
        let ink = Stroke::new(1.0, TEXT);
        for (nth, name) in ["minimize", "maximize", "close"].into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(all.right() - (3 - nth) as f32 * BAR_BUTTON, all.top()), vec2(BAR_BUTTON, BAR));
            let answer = ui.interact(rect, Id::unique(name), Sense::click());
            let (paint, at) = (ui.painter(), rect.center().round());
            if answer.hovered() {
                paint.rect_filled(rect, CornerRadius::ZERO, if nth == 2 { RED } else { HOVER });
            }
            match nth {
                0 => drop(paint.hline(at.x - 5.0..=at.x + 5.0, at.y, ink)),
                1 => drop(paint.rect_stroke(Rect::from_center_size(at, Vec2::splat(11.0)), CornerRadius::ZERO, ink, StrokeKind::Middle)),
                _ => {
                    paint.line_segment([at + vec2(-5.5, -5.5), at + vec2(5.5, 5.5)], ink);
                    paint.line_segment([at + vec2(5.5, -5.5), at + vec2(-5.5, 5.5)], ink);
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

    fn header(&self, ui: &Ui, all: Rect) {
        let (left, top, right) = (all.left() + SIDE, all.top(), all.right() - SIDE);
        ui.painter().rect_filled(Rect::from_min_max(all.min, pos2(all.right(), top + BAR)), CornerRadius::ZERO, FILL);
        write(ui, all.left() + 16.0, top + BAR / 2.0, TITLE, regular(12.0), FAINT);
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let logo = Rect::from_min_size(pos2(left, top + 64.0), Vec2::splat(56.0));
        ui.painter().image(self.logo.id(), logo, whole, Color32::WHITE);
        write(ui, left + 74.0, top + 82.0, "Snowcord", bold(30.0), WHITE);
        write(ui, left + 74.0, top + 116.0, "Plugins and personalisation for Discord Phoenix.", regular(14.0), SOFT);
        let pill = Rect::from_min_size(pos2(right - 123.0, top + 66.0), vec2(123.0, 28.0));
        ui.painter().rect(pill, CornerRadius::same(6), HOVER, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        ui.painter().text(pill.center(), Align2::CENTER_CENTER, if self.preview { "DESIGN PREVIEW" } else if cfg!(feature = "launcher") { "STABLE CHANNEL" } else { "RELEASE BUILD" }, bold(10.5), ACCENT);
        let (words, color) = if cfg!(feature = "launcher") {
            if self.checking.is_some() { ("Checking updates", SOFT) }
            else if self.available.installed { ("Up to date", GREEN) }
            else if self.available.client.is_some() { ("Update available", YELLOW) }
            else { ("Stable channel", SOFT) }
        } else { match (self.count.whole(), self.count.some()) {
            (true, _) => ("Up to date", GREEN),
            (_, true) => ("Update available", YELLOW),
            _ => ("Ready to install", SOFT),
        }};
        let state = ui.painter().layout_no_wrap(words.to_owned(), regular(12.0), color);
        ui.painter().galley(pos2(right - state.size().x, top + 108.0), state, color);
        write(ui, left, top + 151.0, &format!("{} plugins included  ·  {} {}", crate::places::PLUGINS.len(), if cfg!(feature = "launcher") { "Launcher" } else { "Installer" }, env!("CARGO_PKG_VERSION")), regular(12.0), FAINT);
    }

    /// The card under the header. Where it ends.
    fn notice(&self, ui: &Ui, all: Rect) -> f32 {
        let (left, right, top) = (all.left() + SIDE, all.right() - SIDE, all.top() + 176.0);
        let about = if cfg!(feature = "launcher") { "Stable updates are downloaded only when you choose Install / Update.\nClose Discord before updating; your settings are retained.\nLauncher updates are offered here and reopen the launcher when applied." } else { "Plugins start switched off. Enable them in Discord's Snowcord settings.\nInstalling while Discord is open restarts it and ends any active call.\nClient modifications are unofficial and may put your Discord account at risk." };
        let text = ui.painter().layout(about.to_owned(), regular(14.0), SOFT, right - left - 40.0);
        let bottom = top + 44.0 + text.size().y + 18.0;
        ui.painter().rect(Rect::from_min_max(pos2(left, top), pos2(right, bottom)), CornerRadius::same(8), LIGHT, Stroke::new(1.0, EDGE), StrokeKind::Inside);
        write(ui, left + 20.0, top + 24.0, "Before you install", bold(14.0), TEXT);
        ui.painter().galley(pos2(left + 20.0, top + 44.0), text, SOFT);
        bottom
    }

    /// A round mark and its label. Where the label ends, and whether it was picked.
    fn radio(ui: &Ui, x: f32, y: f32, on: bool, label: &str) -> (f32, bool) {
        let end = write(ui, x + 28.0, y, label, bold(15.0), TEXT);
        let answer = ui.interact(Rect::from_min_max(pos2(x, y - 14.0), pos2(end, y + 14.0)), Id::unique(("radio", label)), Sense::click());
        let center = pos2(x + 9.0, y);
        ui.painter().circle_stroke(center, 9.0, Stroke::new(1.5, if on { ACCENT } else { FAINT }));
        if on { ui.painter().circle_filled(center, 4.5, ACCENT); }
        if answer.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        (end, answer.clicked())
    }

    /// The installs to choose from. Where they end.
    fn installs(&mut self, ui: &mut Ui, all: Rect, top: f32) -> f32 {
        let (left, right) = (all.left() + SIDE, all.right() - SIDE);
        write(ui, left, top + 34.0, "Installation", bold(20.0), WHITE);
        write(ui, left, top + 61.0, "Choose the Discord Phoenix installation to customise.", regular(13.0), SOFT);
        if button(ui, Rect::from_min_size(pos2(right - 90.0, top + 20.0), vec2(90.0, 32.0)), "Refresh", false, self.busy.is_none(), 13.0) {
            self.counted = None;
        }
        let mut y = top + 80.0;
        if self.preview || self.usual.found() {
            let path = self.usual.discord.display().to_string();
            let mut job = egui::text::LayoutJob::simple(path, regular(12.0), FAINT, right - left - 68.0);
            job.wrap.break_anywhere = true;
            let path = ui.fonts_mut(|fonts| fonts.layout_job(job));
            let height = 68.0 + path.size().y;
            let row = Rect::from_min_max(pos2(left, y), pos2(right, y + height));
            ui.painter().rect(row, CornerRadius::same(8), LIGHT, Stroke::new(1.0, if self.elsewhere { EDGE } else { ACCENT.gamma_multiply(0.6) }), StrokeKind::Inside);
            let (end, picked) = Self::radio(ui, left + 20.0, y + 25.0, !self.elsewhere, "Discord Phoenix");
            if picked { self.elsewhere = false; }
            if !self.elsewhere { self.badge(ui, end + 16.0, y + 25.0, &self.usual); }
            ui.painter().galley(pos2(left + 48.0, y + 48.0), path, FAINT);
            y += height + 18.0;
        } else {
            let text = ui.painter().layout("Discord Phoenix wasn't found. Choose its installation folder below.".to_owned(), regular(14.0), SOFT, right - left);
            ui.painter().galley(pos2(left, y + 8.0), text.clone(), SOFT);
            y += text.size().y + 28.0;
            (self.offered, self.elsewhere) = (true, true);
        }
        if self.offered {
            let (end, picked) = Self::radio(ui, left + 4.0, y + 12.0, self.elsewhere, "Another installation");
            self.elsewhere |= picked;
            if self.elsewhere && !self.typed.trim().is_empty() {
                let places = self.places();
                if self.preview || places.found() { self.badge(ui, end + 12.0, y + 12.0, &places); }
                else { write(ui, end + 12.0, y + 12.0, "Discord.exe wasn't found here", regular(12.0), YELLOW); }
            }
            y += 38.0;
            if self.elsewhere {
                let field = Rect::from_min_max(pos2(left, y), pos2(right - 112.0, y + 42.0));
                ui.painter().rect(field, CornerRadius::same(7), FILL, Stroke::new(1.0, EDGE), StrokeKind::Inside);
                let edit = TextEdit::singleline(&mut self.typed).hint_text("Discord Phoenix installation folder").font(regular(14.0)).text_color(TEXT).frame(Frame::NONE);
                ui.put(field.shrink2(vec2(12.0, 10.0)), edit);
                if button(ui, Rect::from_min_max(pos2(right - 100.0, y), pos2(right, y + 42.0)), "Browse", false, true, 14.0)
                    && let Some(folder) = rfd::FileDialog::new().set_title("Pick the Discord Phoenix folder").pick_folder() {
                    self.typed = folder.display().to_string();
                }
                y += 58.0;
            }
        }
        y + 8.0
    }

    /// What is in the chosen Discord. Where the words end.
    fn badge(&self, ui: &Ui, x: f32, y: f32, places: &Places) -> f32 {
        let (words, color) = if !self.preview && !places.has_sunbird() {
            ("Launcher missing", YELLOW)
        } else if cfg!(feature = "launcher") && self.count.some() {
            ("Installed", GREEN)
        } else if self.count.whole() { ("Installed", GREEN) }
        else if self.count.some() { ("Update available", YELLOW) }
        else { ("Not installed", FAINT) };
        write(ui, x, y, words, regular(12.0), color)
    }

    fn buttons(&mut self, ui: &Ui, all: Rect, top: f32, places: &Places) {
        const GAP: f32 = 10.0;
        let free = self.busy.is_none() && (self.preview || places.found());
        let running = !self.preview && places.running();
        let width = ((all.width() - 2.0 * SIDE - 3.0 * GAP) / 4.0).floor();
        let rows = [
            (Job::Install, if cfg!(feature = "launcher") { "Install / Update" } else { "Install Snowcord" }, free),
            (Job::Repair, "Repair", free),
            (Job::Start, if running { "Restart Discord" } else { "Start Discord" }, free),
            (Job::Uninstall, "Uninstall", free && self.count.some()),
        ];
        for (nth, (job, label, on)) in rows.into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(all.left() + SIDE + nth as f32 * (width + GAP), top), vec2(width, 46.0));
            if !button(ui, rect, label, nth == 0, on, 14.0) {
                continue;
            }
            if !self.preview && job != Job::Uninstall && !places.has_sunbird() {
                let mut popup = Popup::new("Sunbird is missing", YELLOW, "Sunbird's launcher is what starts Snowcord. Install it and start Discord with it once, then come back.");
                popup.buttons = vec![("Take me there!", Press::Sunbird), ("Cancel", Press::Close)];
                self.popup = Some(popup);
            } else if job == Job::Start && running {
                let mut popup = Popup::new("Restart Discord?", YELLOW, "This closes Discord and ends any call you're in.");
                popup.buttons = vec![("Restart", Press::Start), ("Cancel", Press::Close)];
                self.popup = Some(popup);
            } else {
                self.start(job, ui.ctx());
            }
        }
        let y = top + 73.0;
        let mut x = all.left() + SIDE + 6.0;
        for (nth, words) in ["Help and support", "Credits", "Choose another folder"].into_iter().enumerate() {
            if nth == 2 && self.offered {
                break;
            }
            if nth > 0 {
                separator(ui, x + 14.0, y);
                x += 29.0;
            }
            let (end, pressed) = link(ui, x, y, words);
            x = end;
            match nth {
                _ if !pressed => {}
                0 => self.popup = Some(Popup::new("Support", WHITE, SUPPORT)),
                1 => self.popup = Some(Popup::new("About Snowcord", WHITE, format!("{CREDITS}\n\nInstaller {}\nRuntime {RUNTIME_ID}\nPlugin bundle {PLUGINS_ID}", env!("CARGO_PKG_VERSION")))),
                _ => (self.offered, self.elsewhere) = (true, true),
            }
        }
    }

    /// What is going on, what came of it, or a question, over everything else.
    fn popup(&mut self, ui: &mut Ui, all: Rect) {
        let busy = self.busy.as_ref().map(|(job, _)| match job {
            Job::Install => "Installing...",
            Job::Repair => "Writing everything again...",
            Job::Uninstall => "Removing...",
            Job::Start => "Starting Discord...",
            Job::Launcher => "Updating launcher...",
        });
        let (title, color, text, buttons) = match (&self.popup, busy) {
            (_, Some(words)) => (words.to_owned(), WHITE, if cfg!(feature = "launcher") { "Downloading and verifying the stable release. This may take a few minutes. Discord will not be restarted automatically.".to_owned() } else { "This takes a few seconds, or a minute if Discord has only just started.".to_owned() }, vec![]),
            (Some(popup), _) => (popup.title.clone(), popup.color, popup.text.clone(), popup.buttons.clone()),
            _ => return,
        };
        let layer = LayerId::new(Order::Foreground, Id::unique("popup"));
        let mut pressed = None;
        ui.scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(all), |ui| {
            // Nothing under it can be pressed, but the window can still be moved and closed.
            ui.interact(Rect::from_min_max(pos2(all.left(), all.top() + BAR), all.max), Id::unique("shade"), Sense::click_and_drag());
            ui.painter().rect_filled(all, CornerRadius::ZERO, Color32::from_black_alpha(0xC0));
            let title = ui.painter().layout_no_wrap(title, bold(23.0), color);
            let text = ui.painter().layout(text, regular(16.5), TEXT, 560.0);
            let wide = |label: &str| if label.len() > 8 { 175.0 } else { 120.0 };
            let row: f32 = buttons.iter().map(|(label, _)| wide(label) + 10.0).sum();
            let width = title.size().x.max(text.size().x).max(row - 10.0).max(294.0) + 56.0;
            let height = 78.0 + text.size().y + if buttons.is_empty() { 28.0 } else { 33.0 + 40.0 + 24.0 };
            // On whole pixels, so that its edges stay sharp.
            let rect = Rect::from_min_size((all.center() - vec2(width, height) / 2.0).round(), vec2(width, height).round());
            ui.painter().rect(rect, CornerRadius::same(14), LIGHT, Stroke::new(1.5, Color32::from_rgb(0x5C, 0x5C, 0x5C)), StrokeKind::Inside);
            let left = rect.left() + 28.0;
            ui.painter().galley(pos2(left, rect.top() + 40.0 - title.size().y / 2.0), title, color);
            let under = rect.top() + 78.0 + text.size().y;
            ui.painter().galley(pos2(left, rect.top() + 78.0), text, TEXT);
            if buttons.is_empty() {
                // A dot going round.
                let turn = ui.input(|input| input.time) as f32 * TAU;
                let center = pos2(rect.right() - 38.0, rect.top() + 40.0);
                ui.painter().circle_stroke(center, 9.0, Stroke::new(2.0, HOVER));
                ui.painter().circle_filled(center + 9.0 * Vec2::angled(turn), 3.0, WHITE);
                ui.ctx().request_repaint();
            }
            let mut x = left;
            for (nth, (label, press)) in buttons.into_iter().enumerate() {
                let place = Rect::from_min_size(pos2(x, under + 33.0), vec2(wide(label), 40.0));
                if button(ui, place, label, nth == 0, true, 16.5) {
                    pressed = Some(press);
                }
                x = place.right() + 10.0;
            }
        });
        if self.busy.is_none() && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            pressed = Some(Press::Close);
        }
        match pressed {
            Some(Press::Start) => self.start(Job::Start, ui.ctx()),
            Some(Press::Sunbird) => {
                ui.ctx().open_url(egui::OpenUrl::new_tab(SUNBIRD));
                self.popup = None;
            }
            Some(Press::Close) => self.popup = None,
            None => {}
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let places = self.places();
        self.catch_up(&places, ui.ctx());
        if cfg!(feature = "launcher") { self.poll_updates(&places, ui.ctx()); }
        // Discord may open, close or update meanwhile.
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let all = ui.max_rect();
            ui.painter().rect_filled(all, CornerRadius::ZERO, DARK);
            self.header(ui, all);
            let body = Rect::from_min_max(pos2(all.left(), all.top() + 176.0), pos2(all.right(), all.bottom() - 42.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let start = ui.cursor().min.y;
                    let content = Rect::from_min_max(pos2(ui.max_rect().left(), start - 176.0), pos2(ui.max_rect().right(), all.bottom()));
                    let offset = if cfg!(feature = "launcher") { self.update_card(ui, content); 120.0 } else { 0.0 };
                    let end = self.notice(ui, content.translate(vec2(0.0, offset)));
                    let end = self.installs(ui, content, end);
                    self.buttons(ui, content, end, &places);
                    ui.allocate_space(vec2(ui.available_width(), end + 102.0 - start));
                });
            });
            write(ui, all.left() + SIDE, all.bottom() - 20.0,
                if self.preview { "Read-only design preview · No installation actions are performed." }
                else { "Snowcord · An independent Discord Phoenix client" }, regular(12.0), FAINT);
            winter(ui, all);
            if cfg!(feature = "launcher") { cursor_glow(ui, all); }
            self.popup(ui, all);
            self.frame(ui, all);
        });
    }
}

fn cursor_glow(ui: &Ui, all: Rect) {
    let content = Rect::from_min_max(pos2(all.left(), all.top() + BAR), all.max);
    if let Some(at) = ui.ctx().pointer_hover_pos().filter(|at| content.contains(*at)) {
        let painter = ui.painter().with_clip_rect(content);
        for ring in (1..=24).rev() {
            painter.circle_filled(at, ring as f32 * 1.65, Color32::from_rgba_unmultiplied(90, 185, 255, 3));
        }
    }
}

fn winter(ui: &Ui, all: Rect) {
    let paint = ui.painter().with_clip_rect(all.shrink2(vec2(8.0, BAR)));
    let time = ui.input(|input| input.time) as f32;
    for i in 0..28 {
        let seed = i as f32;
        let y = (seed * 83.7 + time * (12.0 + seed % 9.0)).rem_euclid(all.height());
        let x = (seed * 137.3 + (time * 0.45 + seed).sin() * 12.0).rem_euclid(all.width());
        let at = all.min + vec2(x, y);
        let radius = 1.3 + seed % 3.0 * 0.45;
        let ink = Color32::from_rgba_unmultiplied(210, 233, 255, 65);
        paint.circle_filled(at, radius, ink);
        if i % 4 == 0 {
            for angle in [0.0, TAU / 3.0, TAU * 2.0 / 3.0] {
                let arm = vec2(angle.cos(), angle.sin()) * (radius + 2.0);
                paint.line_segment([at - arm, at + arm], Stroke::new(0.7, ink));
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

pub fn open() -> Result<(), String> {
    let preview = cfg!(feature = "installer-preview");
    let usual = if preview { Places::preview() } else { Places::new(None)? };
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/snowcord-mark.png")).map_err(|why| format!("Could not load the Snowcord mark: {why}"))?;
    let picture = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let viewport = ViewportBuilder::default().with_inner_size([940.0, if cfg!(feature = "launcher") { 800.0 } else { 680.0 }]).with_min_inner_size([840.0, 640.0]).with_decorations(false).with_icon(icon);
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
            Ok(Box::new(Window { preview, logo, usual, elsewhere: false, offered: false, typed: String::new(), count: Count::default(), counted: None, busy: None, popup: None, checked: None, last_check: None, checking: None, available: crate::updates::Available::default(), update_status: "Checking for stable updates...".into() }))
        }),
    )
    .map_err(|why| why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_actions_never_start_workers() {
        let ctx = egui::Context::default();
        let logo = ctx.load_texture("preview-test", egui::ColorImage::from_rgba_unmultiplied([1, 1], &[255; 4]), egui::TextureOptions::LINEAR);
        let mut window = Window { preview: true, logo, usual: Places::preview(), elsewhere: false,
            offered: false, typed: String::new(), count: Count::default(), counted: None, busy: None, popup: None, checked: None, last_check: None, checking: None, available: crate::updates::Available::default(), update_status: "Checking for stable updates...".into() };
        for job in [Job::Install, Job::Repair, Job::Uninstall, Job::Start, Job::Launcher] {
            window.start(job, &ctx);
            assert!(window.busy.is_none());
            assert_eq!(window.popup.as_ref().map(|popup| popup.title.as_str()), Some("Design preview"));
        }
    }
}
