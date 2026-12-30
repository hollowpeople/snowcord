//! NameChanger: other names for the own user, only while Discord draws them. The account, the messages and what
//! Discord stores keep the real ones.
//!
//! The rules are Larpcord's Name Changer (GPL-3.0-or-later, Copyright (c) 2026 Larpcord contributors):
//! <https://github.com/aquaxs1/Larpcord/tree/32d99d212b20fc16d6efe28395cb58665452824f/core/src/plugins/larpName>

use std::panic::catch_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_x86::{Code, Instruction, Mnemonic, Register};

use super::locate::{functions_referencing, x86_code};
use crate::api::{SharedString, settings_model, state};
use crate::plugin_api::{extensions, message_decorations, nickname_icons};
use crate::utils::arguments::{Refusal, forwards};
use crate::utils::hook::replace_direct_call;
use crate::utils::image::{Callees, Image};

const KEY: &str = "plugins.NameChanger.";
const LONGEST: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Names {
    username: Option<String>,
    display: Option<String>,
    over_nicknames: bool,
}

impl Names {
    /// Both fields hold 32 UTF-16 units before one @ goes.
    fn new(username: &str, display: &str, over_nicknames: bool) -> Option<Self> {
        if [username, display]
            .iter()
            .any(|text| text.encode_utf16().count() > LONGEST || text.chars().any(char::is_control))
        {
            return None;
        }
        let kept = |text: &str| (!text.trim().is_empty()).then(|| text.to_owned());
        Some(Self {
            username: kept(username.strip_prefix('@').unwrap_or(username)),
            display: kept(display),
            over_nicknames,
        })
    }

    fn chosen() -> Option<Self> {
        settings_model::with_read(|values| {
            let value = |name: &str| values.get(&format!("{KEY}{name}"));
            let text = |name: &str| value(name).and_then(|text| text.as_str()).unwrap_or_default();
            let on = |name: &str| value(name).and_then(serde_json::Value::as_bool).unwrap_or(false);
            on("enabled")
                .then(|| Self::new(text("username"), text("displayName"), on("overrideNicknames")))
                .flatten()
        })
    }

    /// The one name of a message or a member. A server nickname stays unless the user wants it replaced.
    fn label(self, has_nickname: bool) -> Option<String> {
        if has_nickname && !self.over_nicknames {
            return None;
        }
        self.display.or(self.username)
    }
}

type Words = [usize; 3];

fn words(name: Option<String>) -> Option<Words> {
    let text = SharedString::try_owned(&name?)?;
    // SAFETY: a `SharedString` is three words, and Phoenix gets this one owner of it.
    Some(unsafe { std::mem::transmute::<SharedString, Words>(text) })
}

fn label_in(guild: u64, names: Names) -> Option<Words> {
    words(names.label(guild != 0 && state::has_own_nickname(guild)))
}

/// Puts the chosen name in for the member whose row is built.
///
/// # Safety
/// `name` is the `SharedString` a member row built for its name builder.
pub unsafe fn member_name(user: u64, name: *mut Words) {
    let here = 0u8;
    // The row keeps the text in its own frame, so writing there changes nothing that is stored.
    let own_frame = (name as usize).wrapping_sub(&raw const here as usize) < 0x10000;
    if !own_frame || !name.is_aligned() {
        return;
    }
    let shown = catch_unwind(|| {
        let names = Names::chosen()?;
        (state::own_id()? == user).then(|| label_in(extensions::live_context().guild_id, names))?
    });
    if let Ok(Some(shown)) = shown {
        // SAFETY: the builder has not read the text yet and owns what is there when it does.
        unsafe { SharedString::release_copy(name.replace(shown)) };
    }
}

/// Phoenix's text from a pointer and a length.
type Make = extern "C-unwind" fn(*mut Words, usize, usize) -> *mut Words;

static AUTHOR: AtomicUsize = AtomicUsize::new(0);
static DISPLAY: AtomicUsize = AtomicUsize::new(0);
static USERNAME: AtomicUsize = AtomicUsize::new(0);

fn make(
    original: &AtomicUsize,
    out: *mut Words,
    text: usize,
    len: usize,
    shown: impl FnOnce() -> Option<Words> + std::panic::UnwindSafe,
) -> *mut Words {
    if let Ok(Some(shown)) = catch_unwind(shown)
        && !out.is_null()
    {
        // SAFETY: the caller gives room for the text and takes any kind of it.
        unsafe { out.write(shown) };
        return out;
    }
    // SAFETY: stored before the call was redirected.
    let original: Make = unsafe { std::mem::transmute(original.load(Ordering::Acquire)) };
    original(out, text, len)
}

extern "C-unwind" fn author(out: *mut Words, text: usize, len: usize) -> *mut Words {
    make(&AUTHOR, out, text, len, || {
        let names = Names::chosen()?;
        let (channel, message) = message_decorations::rendering_row();
        let author = state::message_author(&channel.to_string(), &message.to_string())?;
        (state::own_id()? == author.parse::<u64>().ok()?)
            .then(|| label_in(state::channel_guild_id(channel).unwrap_or(0), names))?
    })
}

fn own_profile() -> Option<Names> {
    let names = Names::chosen()?;
    (state::own_id()? == nickname_icons::drawn_profile()).then_some(names)
}

extern "C-unwind" fn display(out: *mut Words, text: usize, len: usize) -> *mut Words {
    make(&DISPLAY, out, text, len, || {
        label_in(extensions::live_context().guild_id, own_profile()?)
    })
}

extern "C-unwind" fn username(out: *mut Words, text: usize, len: usize) -> *mut Words {
    make(&USERNAME, out, text, len, || words(own_profile()?.username))
}

/// A call and what it calls.
type Site = (usize, usize);

fn call(ins: &Instruction) -> Option<Site> {
    (ins.code() == Code::Call_rel32_64).then(|| (ins.ip() as usize, ins.near_branch_target() as usize))
}

/// The displacement of `[rbp + n]` that `ins` loads or takes the address of into `to`.
fn frame(ins: &Instruction, mnemonic: Mnemonic, to: Register) -> Option<i64> {
    (ins.mnemonic() == mnemonic && ins.op0_register() == to && ins.memory_base() == Register::RBP)
        .then(|| ins.memory_displacement64() as i64)
}

/// Both message layouts have one function build the author's name. It first tries to keep the name inline, and only
/// makes a counted text (tag 25) when that answers 0xff.
fn locate_author(image: &Image) -> Result<Site, String> {
    let layouts: Vec<usize> = functions_referencing(image, b"message-time-text")
        .intersection(&functions_referencing(image, b"\x0fheader-app-tag-"))
        .copied()
        .collect();
    let mut shared = image.callees(*layouts.first().ok_or("no message layouts")?, Callees::CALLS);
    for &layout in &layouts[1..] {
        let callees = image.callees(layout, Callees::CALLS);
        shared.retain(|callee| callees.contains(callee));
    }
    shared.sort_unstable();
    shared.dedup();
    let mut sites = Vec::new();
    for producer in shared {
        let Some((from, to)) = image.function_bounds(producer).filter(|&(from, _)| from == producer) else {
            continue;
        };
        let code = x86_code(image, from, to.min(from + 0x100));
        sites.extend(code.windows(9).filter_map(|ins| {
            let text = ins[0].mnemonic() == Mnemonic::Add
                && ins[0].op0_register() == Register::RDX
                && ins[0].op1_kind() != iced_x86::OpKind::Register
                && ins[0].immediate(1) == 16;
            let out = frame(&ins[2], Mnemonic::Lea, Register::RCX)?;
            let counted = ins[7].code() == Code::Mov_rm8_imm8 && ins[7].immediate8() == 25;
            let refused = ins[8].code() == Code::Cmp_rm8_imm8
                && ins[8].immediate8() == 0xff
                && ins[8].memory_base() == Register::RBP
                && ins[8].memory_displacement64() as i64 == out;
            (text && counted && refused).then(|| call(&ins[3]))?
        }));
    }
    match sites[..] {
        [site] => Ok(site),
        _ => Err(format!("author text not unique ({} matches)", sites.len())),
    }
}

/// The profile clones its user's display name and username, which lie next to each other, and makes a text of each
/// clone.
fn locate_profile(image: &Image) -> Result<[Site; 2], String> {
    let headers: Vec<usize> = functions_referencing(image, b"profile-user-info")
        .intersection(&functions_referencing(image, b"profile-name-trailing"))
        .copied()
        .collect();
    let [header] = headers[..] else {
        return Err(format!("profile header not unique ({} matches)", headers.len()));
    };
    let (from, to) = image.function_bounds(header).ok_or("profile header has no bounds")?;
    let code = x86_code(image, from, to);
    let mut made = Vec::new();
    for at in 24..code.len() {
        let ins = &code[at - 24..=at];
        let (Some(site), Some((_, clone))) = (call(&ins[24]), call(&ins[19])) else {
            continue;
        };
        let Some(copy) = frame(&ins[18], Mnemonic::Lea, Register::RCX) else {
            continue;
        };
        if frame(&ins[21], Mnemonic::Mov, Register::RDX) != Some(copy + 8)
            || frame(&ins[22], Mnemonic::Mov, Register::R8) != Some(copy + 16)
            || frame(&ins[23], Mnemonic::Lea, Register::RCX).is_none()
        {
            continue;
        }
        let field = ins[..18].windows(2).rev().find_map(|pair| {
            let user = frame(&pair[0], Mnemonic::Mov, pair[0].op0_register())?;
            (pair[1].mnemonic() == Mnemonic::Lea
                && pair[1].op0_register() == Register::RDX
                && pair[1].memory_base() == pair[0].op0_register())
            .then(|| (user, pair[1].memory_displacement64() as i64))
        });
        if let Some((user, field)) = field {
            made.push((user, field, clone, site));
        }
    }
    let pairs: Vec<[Site; 2]> = made
        .iter()
        .flat_map(|name| made.iter().map(move |handle| (name, handle)))
        .filter(|(name, handle)| {
            (name.0, name.1 + 48, name.2, name.3.1) == (handle.0, handle.1, handle.2, handle.3.1)
        })
        .map(|(name, handle)| [name.3, handle.3])
        .collect();
    match pairs[..] {
        [pair] => Ok(pair),
        _ => Err(format!(
            "profile names not unique ({} matches, {} texts)",
            pairs.len(),
            made.len()
        )),
    }
}

fn redirect(image: &Image, (site, target): Site, detour: usize, original: &AtomicUsize) -> Result<(), String> {
    match forwards(image, target, 3) {
        Ok(()) | Err(Refusal::Fewer { .. }) => {}
        Err(refusal) => return Err(refusal.describe("text constructor")),
    }
    replace_direct_call(image, site, target, detour, || {
        original.store(target, Ordering::Release);
        Ok(())
    })
}

pub fn install(image: &Image) -> String {
    settings_model::on_change(|key| {
        if key.starts_with(KEY) {
            message_decorations::request_redraw();
        }
    });
    let messages = locate_author(image)
        .and_then(|site| redirect(image, site, author as *const () as usize, &AUTHOR))
        .map_or_else(|error| format!("off ({error})"), |()| "on".to_owned());
    let profiles = locate_profile(image)
        .and_then(|[name, handle]| {
            redirect(image, name, display as *const () as usize, &DISPLAY)?;
            redirect(image, handle, username as *const () as usize, &USERNAME)
        })
        .map_or_else(|error| format!("off ({error})"), |()| "on".to_owned());
    format!("NameChanger: messages {messages}, profiles {profiles}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(words: &Words) -> String {
        // SAFETY: the tests only pass live texts.
        let bytes = unsafe { SharedString::bytes_at(words.as_ptr().cast(), 256) }.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn a_nickname_stays_unless_it_is_replaced() {
        let label = |username, display, over, nickname| Names::new(username, display, over).unwrap().label(nickname);
        assert_eq!(label("@winter", "", false, false).as_deref(), Some("winter"));
        assert_eq!(label("@winter", "", false, true), None);
        assert_eq!(label("@winter", "", true, true).as_deref(), Some("winter"));
        assert_eq!(label("@winter", "Winter", true, true).as_deref(), Some("Winter"));
        assert_eq!(label("@winter", "  ", false, false).as_deref(), Some("winter"));
        assert_eq!(label("@", "", true, true), None);
        assert_eq!(Names::new("@@alias", "", false).unwrap().username.as_deref(), Some("@alias"));
    }

    #[test]
    fn the_fields_keep_discords_length() {
        assert!(Names::new(&"a".repeat(32), &"😀".repeat(16), false).is_some());
        assert!(Names::new(&"a".repeat(33), "", false).is_none());
        assert!(Names::new("", &"😀".repeat(17), false).is_none());
        assert!(Names::new("fake\nname", "", true).is_none());
    }

    #[test]
    fn a_text_is_made_once_and_only_when_no_name_is_chosen() {
        extern "C-unwind" fn native(out: *mut Words, _: usize, len: usize) -> *mut Words {
            // SAFETY: the test gives room for the answer.
            unsafe { out.write([0, 0, len]) };
            out
        }
        let original = AtomicUsize::new(native as *const () as usize);
        let mut out = [0; 3];
        let at = &raw mut out;
        assert_eq!(make(&original, at, 0, 7, || None), at);
        assert_eq!(out, [0, 0, 7]);
        assert_eq!(make(&original, at, 0, 7, || words(Some("Winter".to_owned()))), at);
        assert_eq!(text(&out), "Winter");
        make(&original, at, 0, 9, || panic!("a plugin error"));
        assert_eq!(out, [0, 0, 9]);
    }

    #[test]
    fn only_the_own_member_gets_the_name() {
        use crate::api::settings_model::tests::LOCK;
        let _lock = LOCK.lock().unwrap_or_else(|err| err.into_inner());
        state::reset();
        let (me, other) = (100_000_000_000_000_001u64, 100_000_000_000_000_002u64);
        state::ingest(
            "READY",
            &serde_json::json!({ "user": { "id": me.to_string(), "username": "real" }, "guilds": [] }).to_string(),
        );
        let shown = |user: u64| {
            let mut name = words(Some("Real".to_owned())).unwrap();
            // SAFETY: the text lies in this frame.
            unsafe { member_name(user, &raw mut name) };
            text(&name)
        };
        settings_model::write_quiet(&format!("{KEY}displayName"), Some("Winter".into()));
        assert_eq!(shown(me), "Real");
        settings_model::write_quiet(&format!("{KEY}enabled"), Some(true.into()));
        assert_eq!(shown(me), "Winter");
        assert_eq!(shown(other), "Real");
        for name in ["enabled", "displayName"] {
            settings_model::write_quiet(&format!("{KEY}{name}"), None);
        }
        state::reset();
    }

    #[test]
    fn locates_the_names() {
        let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
            return;
        };
        let author = locate_author(&image).unwrap();
        let [name, handle] = locate_profile(&image).unwrap();
        for (site, target) in [author, name, handle] {
            assert!(matches!(forwards(&image, target, 3), Ok(()) | Err(Refusal::Fewer { .. })));
            println!("{:#x} calls {:#x}", site - image.base, target - image.base);
        }
    }
}
