//! Snowcord installer: black panels, clear actions and an ice-blue mark.

use std::{f32::consts::TAU, path::PathBuf, sync::mpsc, thread, time::{Duration, Instant}};

use eframe::egui::{
    self, Align2, CentralPanel, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, LayerId, Order, Rect, ResizeDirection, Sense, Stroke, StrokeKind, TextEdit,
    TextureHandle, Ui, Vec2, ViewportBuilder, ViewportCommand, pos2, vec2,
};

use crate::places::{Count, PLUGINS_ID, Places, RUNTIME_ID};

pub const TITLE: &str = if cfg!(feature = "launcher") { "Snowcord Launcher" } else { "Snowcord Installer" };
const SUPPORT: &str = "Discord starts without the Snowcord tabs: start it from here, not from its own shortcut.\nIt takes long to open: the first start after an update can take two minutes. Don't open it again meanwhile.\nIt keeps crashing: after two bad starts it opens with every plugin off. Turn off the last ones you turned on.\nSomething is missing: press Reinstall / Repair, then restart Discord.\n\nEmail: snowcord.inquiry@gmail.com";
const CREDITS: &str = "Snowcord is an independent fork maintained by hollowpeople. ChatGPT and Claude assisted with development.\nBased on Legalcord Phoenix by conciers and the Sunbird, Illegalcord, Equicord and Vencord projects.\nLicenses and original notices are retained. Releases: github.com/hollowpeople/snowcord.";
const ACCENT: Color32 = Color32::from_rgb(0x8B, 0xCC, 0xFF);

const LIGHT: Color32 = Color32::from_rgb(16, 16, 20);
const DARK: Color32 = Color32::BLACK;
const FILL: Color32 = Color32::from_rgb(0x0D, 0x0F, 0x1E);
const HOVER: Color32 = Color32::from_rgb(0x15, 0x2A, 0x3B);
const WHITE: Color32 = Color32::from_rgb(0xF2, 0xF3, 0xF5);
const TEXT: Color32 = Color32::from_rgb(0xE5, 0xE7, 0xEB);
const SOFT: Color32 = Color32::from_rgb(0xB5, 0xBA, 0xC1);
const FAINT: Color32 = Color32::from_rgb(0x94, 0x9B, 0xA4);
const EDGE: Color32 = Color32::from_rgb(0x29, 0x44, 0x54);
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

fn intro(elapsed:f32,motion:bool)->(f32,f32,f32) {
    if !motion {return (1.0,1.0,1.0);}
    let ease=|v:f32| {let v=v.clamp(0.0,1.0);v*v*v*(v*(v*6.0-15.0)+10.0)};
    let t=elapsed-1.0; // Hold a completely black window before the logo fades in.
    (ease(t/0.55),ease((t-0.75)/0.95),ease((t-1.7)/0.5))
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
    let interactive=on && ui.ctx().data(|d|d.get_temp::<bool>(Id::unique("intro-ready"))).unwrap_or(true);
    let answer = ui.interact(rect, Id::unique(("button", label)), if interactive { Sense::click() } else { Sense::hover() });
    let over = interactive && answer.hovered();
    let motion=ui.ctx().data(|d|d.get_temp::<bool>(Id::unique("motion"))).unwrap_or(true);
    let hover=ui.ctx().animate_bool_with_time(answer.id.with("hover"),over,if motion {0.18}else{0.0});
    let press=ui.ctx().animate_bool_with_time(answer.id.with("press"),on && answer.is_pointer_button_down_on(),if motion {0.09}else{0.0});
    let fill=if main {mix(Color32::from_rgb(222,222,228),Color32::from_rgb(207,232,250),hover)}else{mix(LIGHT,HOVER,hover)};
    let ink=if main {FILL}else{TEXT};
    let rect=rect.shrink(press*1.1).translate(vec2(0.0,if motion {-hover*0.8+press*1.3}else{0.0}));
    let dim = |color: Color32| if on { color } else { color.gamma_multiply(0.4) };
    ui.painter().rect(rect, CornerRadius::same(13), dim(fill), if main { Stroke::NONE } else { Stroke::new(1.0, dim(EDGE)) }, StrokeKind::Inside);
    if hover>0.01 { ui.painter().rect_stroke(rect,CornerRadius::same(13),Stroke::new(1.0,ACCENT.gamma_multiply(hover*0.4)),StrokeKind::Inside); }
    click_halo(ui,rect,answer.id,answer.clicked(),motion);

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
    let answer = ui.interact(rect.expand2(vec2(6.0, 3.0)), Id::unique(("link", words)), if ui.ctx().data(|d|d.get_temp::<bool>(Id::unique("intro-ready"))).unwrap_or(true) {Sense::click()}else{Sense::hover()});
    ui.painter().galley(rect.min, galley, ACCENT);
    if answer.hovered() {
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, ACCENT));
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    (rect.right(), answer.clicked())
}

/// Restarts Discord when it is open, so that what was just installed runs. What came of it, to go
/// after what the install said. The install itself is fine either way.
fn restart(places: &Places) -> String {
    if !places.running() {
        return ".\nOpen Snowcord Launcher from the Start menu and choose Launch Snowcord".to_owned();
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
            else { self.checked = None; self.manual_check = true; }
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
            ("Setup needed", YELLOW)
        } else if cfg!(feature = "launcher") && self.count.some() {
            ("Installed", GREEN)
        } else if self.count.whole() { ("Installed", GREEN) }
        else if self.count.some() { ("Update available", YELLOW) }
        else { ("Not installed", FAINT) };
        write(ui, x, y, words, regular(12.0), color)
    }

    fn activate(&mut self,job:Job,places:&Places,ctx:&egui::Context) {
        let running=!self.preview && places.running();
        if !self.preview && matches!(job, Job::Start | Job::Install | Job::Repair) {
            if let Err(why) = places.check_conflicts() {
                self.popup = Some(Popup::new("Check this Phoenix installation", YELLOW, why));
                return;
            }
        }
        if job == Job::Start && running {
            let mut popup = Popup::new("Restart Discord?", YELLOW, "This closes Discord and ends any call you're in.");
            popup.buttons = vec![("Restart", Press::Start), ("Cancel", Press::Close)];
            self.popup = Some(popup);
        } else {
            self.start(job, ctx);
        }
    }

    fn reference_form(&mut self,ui:&Ui,body:Rect,top:f32,places:&Places) -> f32 {
        let ready=self.preview || (self.count.some() && places.has_sunbird());
        let release=self.available.client.as_ref().map(|r|r.tag.as_str()).unwrap_or("Stable channel");
        for (index,title,value) in [(0,"Snowcord",release),(1,"Discord Phoenix",if self.preview {"Ready"} else if !places.found() {"Not found"} else if !places.has_sunbird() {"Auto-setup Sunbird"} else {"Installed"})] {
            let rect=Rect::from_min_size(pos2(body.left(),top+index as f32*78.0),vec2(body.width(),64.0));
            ui.painter().rect(rect,CornerRadius::same(14),Color32::from_rgb(15,15,16),Stroke::new(1.0,Color32::from_rgb(31,31,34)),StrokeKind::Inside);
            write(ui,rect.left()+20.0,rect.center().y,title,bold(14.0),SOFT);
            ui.painter().text(pos2(rect.right()-20.0,rect.center().y),Align2::RIGHT_CENTER,value,regular(13.0),FAINT);
        }
        let job=if cfg!(feature="launcher") && ready {Job::Start}else{Job::Install};
        let label=if job==Job::Install {"Install Snowcord"} else if !self.preview && places.running() {"Restart Snowcord"} else {"Launch Snowcord"};
        if button(ui,Rect::from_min_size(pos2(body.left(),top+160.0),vec2(body.width(),58.0)),label,true,self.busy.is_none() && (self.preview || places.found()),15.0) {self.activate(job,places,ui.ctx());}
        if cfg!(feature="launcher") {
            let update=self.available.client.is_some() && !self.available.installed;
            let label=if update {"Update Snowcord"} else {"Check for updates"};
            if link(ui,body.left(),top+250.0,label).1 {
                if update {self.activate(Job::Install,places,ui.ctx());}
                else if self.preview {self.popup=Some(Popup::new("Design preview",ACCENT,"This preview does not contact GitHub."));}
                else {self.checked=None;self.manual_check=true;}
            }
            if self.checking.is_some() || (!self.update_status.is_empty() && self.available.client.is_none() && !self.preview) {
                let text=ui.painter().layout(self.update_status.chars().take(170).collect(),regular(11.0),FAINT,body.width());
                ui.painter().galley(pos2(body.left(),top+275.0),text,FAINT);
            }
        } else { write(ui,body.left(),top+250.0,"Close Discord. Setup includes Sunbird and Snowcord Launcher.",regular(11.0),FAINT); }
        top+327.0
    }

    fn buttons(&mut self, ui: &Ui, all: Rect, top: f32, places: &Places) {
        const GAP: f32 = 10.0;
        let free = self.busy.is_none() && (self.preview || places.found());
        let running = !self.preview && places.running();
        let width = ((all.width() - 2.0 * SIDE - GAP) / 2.0).floor();
        let rows = [
            (Job::Install, if cfg!(feature = "launcher") { "Install / Update" } else { "Install Snowcord" }, free),
            (Job::Repair, "Repair", free),
            (Job::Start, if running { "Restart Discord" } else { "Start Discord" }, free),
            (Job::Uninstall, "Uninstall", free && self.count.some()),
        ];
        for (nth, (job, label, on)) in rows.into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(all.left() + SIDE + (nth % 2) as f32 * (width + GAP), top + (nth / 2) as f32 * 58.0), vec2(width, 46.0));
            if !button(ui, rect, label, nth == 0, on, 14.0) {
                continue;
            }
            self.activate(job,places,ui.ctx());
        }
        let y = top + 135.0;
        for (nth, words) in ["Help and support", "Credits", "Choose another folder"].into_iter().enumerate() {
            if nth == 2 && self.offered {
                break;
            }
            let (_, pressed) = link(ui, all.left()+SIDE, y+nth as f32*27.0, words);
            match nth {
                _ if !pressed => {}
                0 => self.popup = Some(Popup::new("Support", WHITE, SUPPORT)),
                1 => self.popup = Some(Popup::new("About Snowcord", WHITE, format!("{CREDITS}\n\nInstaller {}\nRuntime {RUNTIME_ID}\nPlugin bundle {PLUGINS_ID}", env!("CARGO_PKG_VERSION")))),
                _ => { (self.offered, self.elsewhere) = (true, true); self.preferences = true; },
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
            Some(Press::Close) => self.popup = None,
            None => {}
        }
    }
}

impl eframe::App for Window {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        ui.ctx().data_mut(|d|d.insert_temp(Id::unique("motion"),self.appearance.motion));
        let now=ui.input(|i|i.time);
        let started=*self.intro_started.get_or_insert(now);
        let (logo_alpha,travel,reveal)=intro((now-started) as f32,self.appearance.motion);
        ui.ctx().data_mut(|d|d.insert_temp(Id::unique("intro-ready"),reveal>=1.0));
        let places = self.places();
        self.catch_up(&places, ui.ctx());
        if cfg!(feature = "launcher") { self.poll_updates(&places, ui.ctx()); }
        // Discord may open, close or update meanwhile.
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            let all = ui.max_rect();
            ui.painter().rect_filled(all, CornerRadius::ZERO, DARK);
            if logo_alpha == 0.0 { return; }
            ui.set_opacity(reveal);
            let t=if self.appearance.motion { ui.input(|i|i.time) as f32 } else { 0.0 };
            if self.appearance.glow {
                for ring in (1..=48).rev() {
                    let radius=ring as f32*4.2;
                    let at=pos2(all.left()+all.width()*0.13+(t*0.13).sin()*12.0,all.top()+all.height()*0.34);
                    ui.painter().circle_filled(at,radius,Color32::from_rgba_unmultiplied(55,153,222,2));
                    ui.painter().add(egui::Shape::ellipse_filled(pos2(all.center().x+(t*0.1).cos()*35.0,all.bottom()+130.0),vec2(radius*3.1,radius*1.6),Color32::from_rgba_unmultiplied(52,130,202,2)));
                }
            }
            if self.appearance.snow && self.appearance.motion { winter(ui,all); }
            let left=all.left()+all.width()*0.09;
            let logo_top=all.top()+all.height()*0.29;
            ui.set_opacity(logo_alpha);
            let origin=all.center()-Vec2::splat(40.0);
            let destination=pos2(left,logo_top);
            let logo_at=origin+(destination-origin)*travel;
            ui.painter().image(self.logo.id(),Rect::from_min_size(logo_at,Vec2::splat(80.0)),Rect::from_min_max(pos2(0.0,0.0),pos2(1.0,1.0)),Color32::WHITE);
            ui.set_opacity(reveal);
            let title_top=logo_top+125.0;
            for (index,line) in ["Your client,","your way."].into_iter().enumerate() {
                ui.painter().text(pos2(left,title_top+index as f32*60.0),Align2::LEFT_TOP,line,bold(54.0),WHITE);
            }
            write(ui,left,title_top+146.0,if cfg!(feature="launcher") {"Launch and pick up right where you left off."} else {"Make yourself at home."},bold(15.0),FAINT);
            let right=Rect::from_min_max(pos2(all.left()+all.width()*0.53,logo_top-35.0),pos2(all.right()-all.width()*0.09,all.bottom()-45.0));
            let half=right.width()/2.0;
            let track=Rect::from_min_size(right.min,vec2(right.width(),52.0));
            ui.painter().rect(track,CornerRadius::same(14),Color32::from_rgb(11,11,12),Stroke::new(1.0,Color32::from_rgb(31,31,34)),StrokeKind::Inside);
            for (index,label) in [if cfg!(feature="launcher") {"Launch"} else {"Install"},"Preferences"].into_iter().enumerate() {
                let rect=Rect::from_min_size(pos2(right.left()+4.0+index as f32*(half-2.0),right.top()+4.0),vec2(half-4.0,44.0));
                let response=ui.interact(rect,Id::unique(("reference-tab",index)),if reveal>=1.0 {Sense::click()}else{Sense::hover()});
                let selected=self.preferences==(index==1);
                let active=ui.ctx().animate_bool_with_time(response.id.with("selected"),selected,if self.appearance.motion{0.18}else{0.0});
                let hover=ui.ctx().animate_bool_with_time(response.id.with("hover"),response.hovered(),if self.appearance.motion{0.16}else{0.0});
                ui.painter().rect_filled(rect,CornerRadius::same(11),mix(Color32::from_rgb(11,11,12),Color32::WHITE,active));
                if hover>0.01 {ui.painter().rect_stroke(rect,CornerRadius::same(11),Stroke::new(1.0,ACCENT.gamma_multiply(hover*0.25)),StrokeKind::Inside);}
                ui.painter().text(rect.center(),Align2::CENTER_CENTER,label,bold(14.0),mix(FAINT,Color32::BLACK,active));
                click_halo(ui,rect,response.id,response.clicked(),self.appearance.motion);
                if response.clicked(){self.preferences=index==1;}
            }
            let body=Rect::from_min_max(pos2(right.left(),right.top()+70.0),right.max);
            ui.scope_builder(egui::UiBuilder::new().max_rect(body),|ui| {
                egui::ScrollArea::vertical().id_salt(("main-panel",self.preferences)).auto_shrink([false,false]).show(ui,|ui| {
                    let start=ui.cursor().min.y;
                    let content=Rect::from_min_max(pos2(body.left()-SIDE,start-176.0),pos2(body.right()+SIDE,all.bottom()));
                    if self.preferences {
                        let mut y=start;
                        let mut changed=false;
                        for (label,value) in [("Check for updates on launch",&mut self.appearance.automatic),("Falling stars & snowflakes",&mut self.appearance.snow),("Soft ambient glow",&mut self.appearance.glow),("Interface animations",&mut self.appearance.motion)] {
                            changed |= toggle(ui,Rect::from_min_size(pos2(body.left(),y),vec2(body.width(),54.0)),label,value);
                            y+=64.0;
                        }
                        if changed && !self.preview { self.appearance.save(); }
                        let end=self.installs(ui,content,y+5.0);
                        if cfg!(feature="launcher") { self.update_card(ui,content.translate(vec2(0.0,end-start+18.0))); }
                        self.buttons(ui,content,end+if cfg!(feature="launcher"){140.0}else{18.0},&places);
                        ui.allocate_space(vec2(body.width(),end-start+390.0));
                    } else {
                        let end=self.reference_form(ui,body,start,&places);
                        ui.allocate_space(vec2(body.width(),end-start));
                    }
                });
            });
            write(ui,all.left()+28.0,all.bottom()-22.0,&format!("Snowcord {}",env!("CARGO_PKG_VERSION")),regular(11.0),FAINT);
            if self.appearance.glow && self.appearance.motion { cursor_glow(ui,all); }
            if reveal == 0.0 { return; }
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
    let response=ui.interact(rect,Id::unique(("preference",label)),Sense::click());
    if response.clicked() { *value=!*value; }
    let motion=ui.ctx().data(|d|d.get_temp::<bool>(Id::unique("motion"))).unwrap_or(true);
    let position=ui.ctx().animate_bool_with_time(response.id.with("switch"),*value,if motion {0.28}else{0.0});
    let hover=ui.ctx().animate_bool_with_time(response.id.with("hover"),response.hovered(),if motion {0.18}else{0.0});
    let press=ui.ctx().animate_bool_with_time(response.id.with("press"),response.is_pointer_button_down_on(),if motion {0.08}else{0.0});
    let p=position-1.0;
    let spring=if motion {(1.0+2.70158*p*p*p+1.70158*p*p).clamp(-0.06,1.06)}else{position};
    ui.painter().rect_filled(rect.shrink(press*0.4),CornerRadius::same(9),mix(LIGHT,HOVER,hover*0.65));
    write(ui,rect.left()+20.0+if motion{hover*1.5}else{0.0},rect.center().y,label,regular(14.0),TEXT);
    let track=Rect::from_center_size(pos2(rect.right()-39.0,rect.center().y),vec2(38.0,22.0));
    if hover>0.01 { ui.painter().rect_stroke(track.expand(3.0),CornerRadius::same(14),Stroke::new(1.0,ACCENT.gamma_multiply(hover*0.25)),StrokeKind::Outside); }
    ui.painter().rect_filled(track,CornerRadius::same(11),mix(EDGE,ACCENT,position));
    ui.painter().circle_filled(pos2(track.left()+11.0+spring*16.0,track.center().y),7.0-press*0.5,WHITE);
    click_halo(ui,rect,response.id,response.clicked(),motion);
    response.clicked()
}

fn cursor_glow(ui: &Ui, all: Rect) {
    let content = Rect::from_min_max(pos2(all.left(), all.top() + BAR), all.max);
    if let Some(at) = ui.ctx().pointer_hover_pos().filter(|at| content.contains(*at)) {
        let painter = ui.painter().with_clip_rect(content);
        for ring in (1..=24).rev() {
            painter.circle_filled(at, ring as f32 * 1.65, Color32::from_rgba_unmultiplied(139, 204, 255, 3));
        }
    }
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
            Ok(Box::new(Window { intro_started: None, preferences: false, appearance: if preview {Appearance::default()} else {Appearance::load()}, manual_check: false, preview, logo, usual, elsewhere: false, offered: false, typed: String::new(), count: Count::default(), counted: None, busy: None, popup: None, checked: None, last_check: None, checking: None, available: crate::updates::Available::default(), update_status: "Checking for stable updates...".into() }))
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
    fn preview_actions_never_start_workers() {
        let ctx = egui::Context::default();
        let logo = ctx.load_texture("preview-test", egui::ColorImage::from_rgba_unmultiplied([1, 1], &[255; 4]), egui::TextureOptions::LINEAR);
        let mut window = Window { intro_started: None, preferences: false, appearance: Appearance::default(), manual_check: false, preview: true, logo, usual: Places::preview(), elsewhere: false,
            offered: false, typed: String::new(), count: Count::default(), counted: None, busy: None, popup: None, checked: None, last_check: None, checking: None, available: crate::updates::Available::default(), update_status: "Checking for stable updates...".into() };
        for job in [Job::Install, Job::Repair, Job::Uninstall, Job::Start, Job::Launcher] {
            window.start(job, &ctx);
            assert!(window.busy.is_none());
            assert_eq!(window.popup.as_ref().map(|popup| popup.title.as_str()), Some("Design preview"));
        }
    }
}
