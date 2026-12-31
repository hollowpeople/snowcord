use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::locate::{functions_referencing, x86_entry};
use crate::components::gpui::{self, Gpui};
use crate::components::settings::tabs::plugins::render_extension_node;
use crate::plugin_api::extensions::{self, ExtensionEntry};
use crate::plugin_api::notifications;
use crate::utils::hook::Hook;
use crate::utils::image::{Callees, Image};

pub const SLOT: &str = "add_friend";

static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static VIEW: AtomicU64 = AtomicU64::new(0);
static DRAWN: Mutex<Option<Instant>> = Mutex::new(None);

type Render = extern "C-unwind" fn(*mut [u64; 4], usize, *mut c_void, *const *mut c_void) -> *mut [u64; 4];

// The view of the Add Friend page draws the form whose element ID is "friends-add-form" and returns it as an
// AnyElement. The same crate names the ID nowhere else.
fn locate(image: &Image) -> Result<usize, String> {
    let forms = functions_referencing(image, b"friends-add-form");
    let [form] = forms.into_iter().collect::<Vec<_>>()[..] else {
        return Err("form not unique".into());
    };
    let (start, end) = image.function_bounds(form).ok_or("form has no end")?;
    let status = functions_referencing(image, b"add-friend-status-content");
    if !image
        .branches(start, end, Callees::CALLS)
        .iter()
        .any(|(_, callee)| status.contains(callee))
    {
        return Err("form without its status line".into());
    }
    x86_entry(image, form, 4)
}

extern "C-unwind" fn render_detour(
    out: *mut [u64; 4],
    view: usize,
    window: *mut c_void,
    cx: *const *mut c_void,
) -> *mut [u64; 4] {
    // SAFETY: set before the entry is patched.
    let original: Render = unsafe { std::mem::transmute(TRAMPOLINE.load(Ordering::Acquire)) };
    let result = original(out, view, window, cx);
    if !cx.is_null() && gpui::is_ready() {
        VIEW.store(Gpui::rendered_view_id(window), Ordering::Relaxed);
        // SAFETY: `cx` is the view's context, which starts with its app, and `out` holds the form's element.
        unsafe { append(out, *cx) };
    }
    result
}

unsafe fn append(out: *mut [u64; 4], app: *mut c_void) {
    let entries = extensions::visible_by_priority(SLOT);
    if out.is_null() || entries.is_empty() {
        return;
    }
    opened();
    // SAFETY: the caller passes the initialized element, which moves into the column that replaces it.
    let form = unsafe { *out };
    let g = Gpui;
    let column = gpui::render_with_app(app, || panels(&g, form, &entries));
    g.into_any(column, out.cast());
}

fn panels(g: &Gpui, form: [u64; 4], entries: &[ExtensionEntry]) -> gpui::Div {
    let mut column = g.style(g.flex_col(g.flex(g.div())), |style| {
        style.width(1.0);
        style.flex_shrink(0.0);
    });
    column = g.push_any(column, form);
    for entry in entries {
        let node = render_extension_node(g, SLOT, &entry.owner, &entry.id, &entry.meta["node"]);
        let node = g.child(g.div(), node);
        column = g.child(
            column,
            g.style(node, |style| {
                style.width(1.0);
                for side in 0..4 {
                    style.px::<1>(style.layout.padding + side * 8, 20.0);
                }
            }),
        );
    }
    column
}

/// Tells the plugins that the page is there, but not on each of its frames.
fn opened() {
    let mut drawn = DRAWN.lock().unwrap_or_else(|err| err.into_inner());
    if drawn.replace(Instant::now()).is_none_or(|last| last.elapsed() > Duration::from_secs(1)) {
        crate::bridge::dispatch_event("equicord:add-friend-page", serde_json::json!({}));
    }
}

pub fn redraw() {
    if VIEW.load(Ordering::Relaxed) != 0 {
        let _ = notifications::on_app(|app| Gpui::notify_view(app, VIEW.load(Ordering::Relaxed)));
    }
}

pub fn install(image: &Image) -> String {
    let form = match locate(image) {
        Ok(form) => form,
        Err(error) => return format!("add_friend: {error}"),
    };
    // SAFETY: locate checked that the form takes the four arguments the detour forwards.
    if let Err(error) = unsafe { Hook::install(form, render_detour as *const () as usize, &TRAMPOLINE) } {
        return format!("add_friend: hook failed: {error}");
    }
    crate::plugins::natives::register("hasAddFriendPage", |_| Ok(true.into()));
    format!("add_friend: hooked at {:#x}", form - image.base)
}

#[test]
fn add_friend_locates_the_form() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let form = locate(&image).unwrap();
    crate::utils::pins::Pins::open(&image, "add_friend").address("form", form);
}
