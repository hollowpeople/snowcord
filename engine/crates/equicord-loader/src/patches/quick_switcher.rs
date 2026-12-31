use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use iced_x86::{OpKind, Register};
use serde_json::json;

use super::locate::{functions_referencing, x86_code, x86_entry};
use super::open_channel;
use crate::api::{gateway, settings_model};
use crate::components::gpui::Gpui;
use crate::plugin_api::notifications;
use crate::plugins::natives;
use crate::utils::hook::Hook;
use crate::utils::image::{Callees, Image};

const EVENT: &str = "equicord:quick-switcher";
const TITLE_BAR: u8 = 4;

static OPEN: AtomicUsize = AtomicUsize::new(0);
static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static ASKED: Mutex<Option<Instant>> = Mutex::new(None);

type Open = extern "C-unwind" fn(*mut c_void, u8, bool, *mut c_void, *mut c_void);

// The key, the title bar and the menus all end in one function. It asks whether the layer named "quick-switcher" is
// open and closes it then, and otherwise builds the panel titled "Quick Switcher".
fn locate(image: &Image) -> Result<usize, String> {
    const LAYER: &[u8] = b"quick-switcher";
    let panels = functions_referencing(image, b"Quick SwitcherQUICK_SWITCHER");
    let layers = functions_referencing(image, b"leyline::top_layer::TopLayer");
    let mut found: Vec<usize> = Vec::new();
    for site in image.find(LAYER).into_iter().flat_map(|name| image.lea_refs(name)) {
        let Some((start, end)) = image.function_bounds(site) else {
            continue;
        };
        let asks = x86_code(image, site, end.min(site + 0x20)).iter().any(|ins| {
            ins.op0_kind() == OpKind::Register
                && ins.op0_register() == Register::R8D
                && ins.op1_kind() == OpKind::Immediate32
                && ins.immediate32() as usize == LAYER.len()
        }) && image
            .branches(site, end.min(site + 0x20), Callees::CALLS)
            .iter()
            .any(|(_, callee)| layers.contains(callee));
        if asks
            && image
                .callees(start, Callees::CALLS)
                .iter()
                .any(|callee| panels.contains(callee))
        {
            found.push(start);
        }
    }
    found.sort_unstable();
    found.dedup();
    let [open] = found[..] else {
        return Err(format!("opener not unique ({} matches)", found.len()));
    };
    x86_entry(image, open, 5)
}

extern "C-unwind" fn open_detour(workspace: *mut c_void, source: u8, keep: bool, window: *mut c_void, cx: *mut c_void) {
    if settings_model::get_or("plugins.FrequentQuickSwitcher.enabled", false) && gateway::has_after(EVENT) {
        return crate::bridge::dispatch_event(EVENT, json!({}));
    }
    // SAFETY: set before the entry is patched.
    let original: Open = unsafe { std::mem::transmute(TRAMPOLINE.load(Ordering::Acquire)) };
    original(workspace, source, keep, window, cx);
}

pub fn install(image: &Image) -> String {
    let open = match locate(image) {
        Ok(open) => open,
        Err(error) => return format!("quick_switcher: {error}"),
    };
    // SAFETY: locate checked that the opener takes the five arguments the detour forwards.
    if let Err(error) = unsafe { Hook::install(open, open_detour as *const () as usize, &TRAMPOLINE) } {
        return format!("quick_switcher: hook failed: {error}");
    }
    OPEN.store(open, Ordering::Release);
    natives::register("openQuickSwitcher", |_| {
        *ASKED.lock().unwrap_or_else(|err| err.into_inner()) = Some(Instant::now());
        notifications::nudge();
        Ok(true.into())
    });
    format!("quick_switcher: hooked at {:#x}", open - image.base)
}

pub(super) unsafe fn dispatch(window: *mut c_void, app: *mut c_void) {
    if window.is_null() || app.is_null() || window as usize != Gpui::main_window() {
        return;
    }
    let Some(asked) = ASKED.try_lock().ok().and_then(|mut asked| asked.take()) else {
        return;
    };
    let open = OPEN.load(Ordering::Acquire);
    if open == 0 || asked.elapsed() > Duration::from_secs(5) {
        return;
    }
    open_channel::update_workspace(app, |workspace, cx| {
        // SAFETY: the workspace is leased to this closure, and cx and the window are live for the whole event.
        let open: Open = unsafe { std::mem::transmute(open) };
        open(workspace, TITLE_BAR, false, window, cx);
    });
}

#[test]
fn quick_switcher_locates_the_opener() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let open = locate(&image).unwrap();
    crate::utils::pins::Pins::open(&image, "quick_switcher").address("open", open);
}
