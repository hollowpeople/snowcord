use std::cell::Cell;
use std::collections::BTreeSet;
use std::ffi::c_void;
use std::ops::ControlFlow;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};

use super::locate::x86_entry;
use crate::api::gateway;
use crate::components::gpui::Gpui;
use crate::plugin_api::{composer, notifications};
use crate::plugins::natives;
use crate::utils::arguments;
use crate::utils::flow::{self, Value};
use crate::utils::hook::Hook;
use crate::utils::image::Image;
use crate::utils::ops::{Op, Operand};

const FILE: &[u8] = b"chat/pane_edit.rs";

static REPLY: AtomicUsize = AtomicUsize::new(0);
static EDIT: AtomicUsize = AtomicUsize::new(0);
static END_EDIT: AtomicUsize = AtomicUsize::new(0);
static ASKED: Mutex<Option<(Ask, bool, Instant)>> = Mutex::new(None);

thread_local! {
    static OURS: Cell<bool> = const { Cell::new(false) };
}

type Reply = extern "C-unwind" fn(*mut c_void, u64, u8, u8, *mut c_void, *mut c_void);
type Edit = extern "C-unwind" fn(*mut c_void, u64, *mut c_void, *mut c_void);
type EndEdit = extern "C-unwind" fn(*mut c_void, *mut c_void);

#[derive(Clone, Copy)]
enum Ask {
    Reply(u64, Option<(u64, bool, bool)>),
    Edit(u64, Option<u64>),
}

#[derive(Debug)]
struct Found {
    reply: usize,
    edit: usize,
    end_edit: usize,
}

/// Whether what happens now was asked for by a plugin that keeps track of it by itself.
pub(super) fn ours() -> bool {
    OURS.get()
}

fn only(image: &Image, column: u32, what: &str) -> Result<usize, String> {
    let mut starts: Vec<usize> = image.functions_at_column(FILE, column).into_iter().map(|f| f.0).collect();
    starts.dedup();
    match starts[..] {
        [start] => Ok(start),
        _ => Err(format!("{what} not unique ({} matches)", starts.len())),
    }
}

// The pane's own functions behind Reply, Edit Message and Cancel. Reply takes the message and whether it pings, and
// fills in the pending reply that no_reply_mention knows.
fn locate(image: &Image) -> Result<Found, String> {
    let mut replies = Vec::new();
    for (start, end) in image.functions_in_file(FILE) {
        if arguments::forwards(image, start, 6).is_err() {
            continue;
        }
        let mut stored = BTreeSet::new();
        flow::walk::<()>(image, start, end, |insn, state| {
            if let Op::Store { mem, size, src, .. } = insn.op
                && let Value::Stack(at) = state.address(mem, 0)
            {
                let what = match (state.operand(src), src) {
                    (Value::Constant(2), _) => 0,
                    (Value::Argument(1), _) => 1,
                    (_, Operand::Reg(_)) => 2,
                    _ => return ControlFlow::Continue(()),
                };
                stored.insert((at, size, what));
            }
            ControlFlow::Continue(())
        });
        // The fields no_reply_mention reads: the message, then whether it pings and whether the box offers to.
        if stored.iter().any(|&(at, size, what)| {
            (size, what) == (8, 0)
                && [(32, 8, 1), (48, 1, 2), (49, 1, 2)]
                    .iter()
                    .all(|&(offset, size, what)| stored.contains(&(at + offset, size, what)))
        }) {
            replies.push(start);
        }
    }
    replies.dedup();
    let [reply] = replies[..] else {
        return Err(format!("reply not unique ({} matches)", replies.len()));
    };
    let edit = only(image, 75, "edit")?;
    let end_edit = only(image, 35, "end of an edit")?;
    Ok(Found {
        reply: x86_entry(image, reply, 6)?,
        edit: x86_entry(image, edit, 4)?,
        end_edit: x86_entry(image, end_edit, 2)?,
    })
}

/// # Safety
///
/// `pane` is a live ChatPaneView.
unsafe fn channel(pane: *mut c_void) -> Option<u64> {
    // SAFETY: the pane starts with its channel, an Option<u64>.
    let [tag, channel] = unsafe { pane.cast::<[u64; 2]>().read_unaligned() };
    (tag as u32 == 1).then_some(channel)
}

/// edit_attachments calls this too, as it already stands at the start of an edit.
pub(super) fn edits(pane: *mut c_void, message: Option<u64>) {
    if ours() || pane.is_null() {
        return;
    }
    // SAFETY: both callers pass the pane Phoenix called them with.
    let Some(channel) = (unsafe { channel(pane) }) else { return };
    let data = json!({"channelId": channel.to_string(), "messageId": message.map(|id| id.to_string())});
    gateway::emit("equicord:edit-target", &data.to_string());
}

extern "C-unwind" fn end_edit_detour(pane: *mut c_void, cx: *mut c_void) {
    // SAFETY: set before the entry is patched.
    let original: EndEdit = unsafe { std::mem::transmute(END_EDIT.load(Ordering::Acquire)) };
    original(pane, cx);
    edits(pane, None);
}

fn ask(ask: Ask, quiet: bool) -> Result<Json, String> {
    *ASKED.lock().unwrap_or_else(|err| err.into_inner()) = Some((ask, quiet, Instant::now()));
    notifications::nudge();
    Ok(true.into())
}

fn id(value: &Json) -> Option<u64> {
    value.as_str()?.parse().ok().filter(|id| *id != 0)
}

pub fn install(image: &Image) -> String {
    let found = match locate(image) {
        Ok(found) => found,
        Err(error) => return format!("quick_reply: {error}"),
    };
    // SAFETY: locate checked that the function takes the two arguments the detour forwards.
    if let Err(error) = unsafe { Hook::install(found.end_edit, end_edit_detour as *const () as usize, &END_EDIT) } {
        return format!("quick_reply: hook failed: {error}");
    }
    EDIT.store(found.edit, Ordering::Release);
    REPLY.store(found.reply, Ordering::Release);
    natives::register("replyToMessage", |args| {
        let channel = id(&args[0]).ok_or("replyToMessage expects a channel")?;
        let flag = |at: usize| args[at].as_bool().unwrap_or(false);
        ask(Ask::Reply(channel, id(&args[1]).map(|message| (message, flag(2), flag(3)))), flag(4))
    });
    natives::register("editMessage", |args| {
        let channel = id(&args[0]).ok_or("editMessage expects a channel")?;
        ask(Ask::Edit(channel, id(&args[1])), args[2].as_bool().unwrap_or(false))
    });
    format!("quick_reply: hooked at {:#x}", found.reply - image.base)
}

pub(super) unsafe fn dispatch(window: *mut c_void, app: *mut c_void) {
    if window.is_null() || app.is_null() || window as usize != Gpui::main_window() {
        return;
    }
    let Some((asked, quiet, at)) = ASKED.try_lock().ok().and_then(|mut asked| asked.take()) else {
        return;
    };
    let reply = REPLY.load(Ordering::Acquire);
    if reply == 0 || at.elapsed() > Duration::from_secs(5) {
        return;
    }
    let (Ask::Reply(open, _) | Ask::Edit(open, _)) = asked;
    composer::update_pane(app, open, |pane, cx| {
        // SAFETY: the pane is leased to this closure, and cx and the window are live for the whole event.
        unsafe {
            if channel(pane) != Some(open) {
                return;
            }
            let previous = OURS.replace(quiet);
            match asked {
                Ask::Reply(_, Some((message, mention, toggle))) => {
                    let reply: Reply = std::mem::transmute(reply);
                    reply(pane, message, mention.into(), toggle.into(), window, cx);
                }
                Ask::Reply(_, None) => super::no_reply_mention::clear(pane, cx),
                Ask::Edit(_, Some(message)) => {
                    let edit: Edit = std::mem::transmute(EDIT.load(Ordering::Acquire));
                    edit(pane, message, window, cx);
                }
                Ask::Edit(_, None) => {
                    end_edit_detour(pane, cx);
                }
            }
            OURS.set(previous);
        }
    });
}

#[test]
fn quick_reply_locates_the_pane_functions() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let found = locate(&image).unwrap();
    let mut pins = crate::utils::pins::Pins::open(&image, "quick_reply");
    pins.address("reply", found.reply);
    pins.address("edit", found.edit);
    pins.address("end_edit", found.end_edit);
}
