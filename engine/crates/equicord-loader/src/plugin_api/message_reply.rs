//! What plugins add to the line above a reply, after the name of who is replied to.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use super::request_redraw;
use crate::api::{SharedString, settings_model};
use crate::components::gpui::Gpui;
use crate::patches::better_activities::{self, Child};
use crate::patches::locate::functions_referencing;
use crate::plugin_api::extensions::ExtensionEntry;
use crate::plugin_api::member_list_decorators::rows::with_tooltip;
use crate::utils::{arguments, hook};
use crate::utils::image::{Callees, Image};
use crate::utils::ops::{self, Op, Operand};

const MOST_TIMES: usize = 1000;

static APPEND: OnceLock<usize> = OnceLock::new();
static TIMES: Mutex<BTreeMap<u64, (String, String)>> = Mutex::new(BTreeMap::new());

thread_local! {
    /// The message of the row that is drawn.
    pub(super) static ROW: Cell<u64> = const { Cell::new(0) };
}

/// Where the reply line takes the name. That is the last place before the server tag where the next part is checked for right behind the call.
fn locate(image: &Image) -> Result<(usize, usize), String> {
    let parts: [&[u8]; 3] = [b"reply-trailing", b"reply-styled-name", b"reply-avatar-box"];
    let [first, second, third] = parts.map(|part| functions_referencing(image, part));
    let [line] = (&(&first & &second) & &third).into_iter().collect::<Vec<_>>()[..] else {
        return Err("reply line not unique".into());
    };
    let (start, end) = image.function_bounds(line).ok_or("reply line bounds missing")?;
    let tag = image
        .find(b"\x0freply-tag-item-")
        .into_iter()
        .flat_map(|at| image.lea_refs(at))
        .filter(|at| (start..end).contains(at))
        .min()
        .ok_or("reply tag missing")?;
    let native = better_activities::locate(image)?;
    let native = native.first().ok_or("element builder missing")?;
    // The compiler made several copies of the function that puts an element into another. All end in the same call.
    let last = |function: usize| image.callees(function, Callees::CALLS).last().copied();
    let push = last(native.push_element).ok_or("element push has no callees")?;
    let site = image
        .branches(start, tag, Callees::CALLS)
        .into_iter()
        .filter(|&(site, target)| {
            last(target) == Some(push)
                && ops::code(image, site, site + 40)
                    .into_iter()
                    .skip(1)
                    .take_while(|ins| !matches!(ins.op, Op::Call(_) | Op::Jump(_) | Op::Branch(_)))
                    .any(|ins| matches!(ins.op, Op::Compare { lhs: Operand::Mem(_), rhs: Operand::Imm(-1) }))
        })
        .max()
        .ok_or("reply name not found")?;
    let (_, append) = site;
    arguments::forwards(image, append, 2).map_err(|refusal| refusal.describe("reply name"))?;
    Ok(site)
}

/// Keeps the time a reply's header was given for the line above it, which may have been drawn before.
pub(super) fn remember(message: u64, entries: Option<&mut Vec<ExtensionEntry>>) {
    let entry = entries.and_then(|entries| {
        let at = entries.iter().position(|entry| entry.owner == "ReplyTimestamp")?;
        Some(entries.remove(at))
    });
    let time = entry.and_then(|entry| {
        let node = &entry.meta["node"];
        Some((node["text"].as_str()?.to_owned(), node["tooltip"].as_str().unwrap_or_default().to_owned()))
    });
    let mut times = TIMES.lock().unwrap_or_else(|e| e.into_inner());
    if times.get(&message) == time.as_ref() {
        return;
    }
    if times.len() >= MOST_TIMES {
        times.clear();
    }
    match time {
        Some(time) => times.insert(message, time),
        None => times.remove(&message),
    };
    drop(times);
    request_redraw();
}

fn time(message: u64) -> Option<(String, String)> {
    if !settings_model::get_or("plugins.ReplyTimestamp.enabled", false) {
        return None;
    }
    TIMES.lock().unwrap_or_else(|e| e.into_inner()).get(&message).cloned()
}

extern "C-unwind" fn append_name(line: usize, name: usize) -> usize {
    // SAFETY: the line takes the name, as at the call this stands in for.
    let line = unsafe { std::mem::transmute::<usize, extern "C-unwind" fn(usize, usize) -> usize>(*APPEND.get().unwrap())(line, name) };
    let Some(native) = better_activities::native() else { return line };
    let Some((text, tooltip)) = time(ROW.get()) else { return line };
    // SAFETY: each step takes the element before it, and the line takes the last one.
    unsafe {
        let label = native.styled(native.line(0.0), |style| {
            style.flex_shrink(0.0);
            style.px::<1>(style.layout.font_size, 12.0);
            style.put(style.layout.text_color, 1u32);
            style.put(style.layout.text_color + 4, Gpui.theme_color("text-muted").unwrap_or([0.0, 0.0, 0.6, 1.0]));
        });
        let label = native.push(label, &Child::text(SharedString::owned(&text)));
        native.push_element(line, with_tooltip(label, &tooltip))
    }
}

pub(super) fn installed() -> bool {
    APPEND.get().is_some()
}

pub(super) fn install(image: &Image) -> Result<(), String> {
    let (site, append) = locate(image)?;
    hook::replace_direct_call(image, site, append, append_name as *const () as usize, || {
        APPEND.set(append).map_err(|_| "reply line already hooked")
    })
}

#[test]
fn locates_the_name_in_the_reply_line() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let (site, append) = locate(&image).unwrap();
    let mut pins = crate::utils::pins::Pins::open(&image, "message_reply");
    pins.address("site", site);
    pins.address("append", append);
}
