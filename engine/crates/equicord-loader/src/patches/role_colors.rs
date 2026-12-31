use std::cell::Cell;
use std::collections::BTreeSet;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_x86::{Code, Instruction, Register};

use super::{better_activities, custom_user_colors};
use super::locate::{functions_referencing, x86_code, x86_entry};
use crate::api::styles::rgb_to_hsla;
use crate::api::{settings_model, state};
use crate::plugin_api::{extensions, message_decorations::RENDERING_ROW};
use crate::plugins::natives;
use crate::utils::hook::{Hook, replace_direct_call};
use crate::utils::image::{Callees, Image};

const USER: u64 = 6;
const PLAIN_MENTION: u32 = 2;
const COLORED_MENTION: u32 = 0;

static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// The ID of the member list group whose header is being built, as the string the builder was given.
    pub(super) static HEADER: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Style {
    _text: [u64; 5],
    mention: u32,
    gradient: [u32; 4],
    rgb: u32,
    _flags: [u64; 4],
}

const _: () = assert!(std::mem::offset_of!(Style, mention) == 0x28 && std::mem::offset_of!(Style, rgb) == 0x3c && size_of::<Style>() == 0x60);

type Push = extern "C-unwind" fn(*mut c_void, *const u8, usize, *const Style, *const [u64; 2]);

fn is_style_store(ins: &Instruction, offset: u64) -> bool {
    ins.memory_base() == Register::R9 && ins.memory_index() == Register::None && ins.memory_displacement64() == offset
}

// The builder of a message's text adds each piece with one function, together with its style and what it leads to.
// Role mentions have their color in the style, and other mentions say that they have none.
fn locate(image: &Image) -> Result<usize, String> {
    let builders: Vec<usize> = functions_referencing(image, b"UNKNOWN_GAME_PLACEHOLDER")
        .intersection(&functions_referencing(image, b"CHANNEL_BROWSER_TITLE"))
        .copied()
        .collect();
    let mut found = BTreeSet::new();
    for start in builders {
        let Some((start, end)) = image.function_bounds(start) else {
            continue;
        };
        let code = x86_code(image, start, end);
        let stores = |offset, wanted: fn(&Instruction) -> bool| code.iter().any(|ins| is_style_store(ins, offset) && wanted(ins));
        let plain = |ins: &Instruction| ins.code() == Code::Mov_rm32_imm32 && ins.immediate32() == PLAIN_MENTION;
        let register = |ins: &Instruction| ins.code() == Code::Mov_rm32_r32;
        if !stores(0x28, plain) || !stores(0x28, register) || !stores(0x3c, register) {
            continue;
        }
        // Discord's own mention of a user: the target's kind goes on the stack, and the next call adds the text.
        for (i, _) in code.iter().enumerate().filter(|(_, ins)| ins.code() == Code::Mov_rm64_imm32 && ins.immediate32to64() as u64 == USER && ins.memory_base() == Register::RBP) {
            if let Some(call) = code[i..].iter().take(8).find(|ins| ins.is_call_near()) {
                found.insert(call.near_branch_target() as usize);
            }
        }
    }
    let found: Vec<usize> = found.into_iter().collect();
    let [push] = found[..] else {
        return Err(format!("text builder not unique ({} matches)", found.len()));
    };
    x86_entry(image, push, 5)
}

pub(super) fn shows(setting: &str) -> bool {
    settings_model::get_or("plugins.RoleColorEverywhere.enabled", false) && settings_model::get_or(&format!("plugins.RoleColorEverywhere.{setting}"), true)
}

pub(super) fn name_color(guild: u64, user: u64) -> Option<u32> {
    let role = (guild != 0).then(|| state::member_role_color(guild, user)).flatten();
    custom_user_colors::name_color(&user.to_string(), guild != 0, role)
}

pub(crate) fn voice(user: u64) -> Option<u32> {
    (user != 0 && shows("voiceUsers")).then(|| name_color(state::voice_guild(user)?, user)).flatten()
}

fn mention_color(user: u64) -> Option<u32> {
    let guild = match RENDERING_ROW.get() {
        (0, _) => extensions::active_guild(),
        (channel, _) => state::channel_guild_id(channel).unwrap_or(0),
    };
    name_color(guild, user)
}

extern "C-unwind" fn push_detour(builder: *mut c_void, text: *const u8, len: usize, style: *const Style, target: *const [u64; 2]) {
    // SAFETY: set before the entry is patched.
    let original: Push = unsafe { std::mem::transmute(TRAMPOLINE.load(Ordering::Acquire)) };
    // SAFETY: the builder passes its own style and target, which live for the call.
    if let (Some(style), Some(&[USER, user])) = unsafe { (style.as_ref(), target.as_ref()) }
        && style.mention == PLAIN_MENTION
        && shows("chatMentions")
        && let Some(rgb) = mention_color(user)
    {
        let colored = Style { mention: COLORED_MENTION, rgb, ..*style };
        return original(builder, text, len, &colored, target);
    }
    original(builder, text, len, style, target);
}

// The builder of a role's header in the member list gives the line its color, and adds it to the row last.
pub(super) fn install_headers(image: &Image, builder: usize, push_element: usize) -> String {
    let site = image.function_bounds(builder).and_then(|(start, end)| {
        let calls = image.branches(start, end, Callees::DIRECT_AND_SLOT_CALLS);
        calls.into_iter().filter(|&(_, callee)| callee == push_element).max()
    });
    let Some((site, _)) = site else {
        return "role headers not found".into();
    };
    match replace_direct_call(image, site, push_element, header_push as *const () as usize, || Ok(())) {
        Ok(()) => format!("role headers colored at {:#x}", site - image.base),
        Err(error) => format!("role headers not colored: {error}"),
    }
}

extern "C-unwind" fn header_push(row: usize, line: usize) -> usize {
    let native = better_activities::native().expect("installed with the element functions");
    let (id, len) = HEADER.get();
    let role = (id != 0 && (17..=20).contains(&len) && shows("memberList"))
        // SAFETY: the header's builder borrows its group's ID, a string, for the call.
        .then(|| std::str::from_utf8(unsafe { std::slice::from_raw_parts(id as *const u8, len) }).ok()?.parse().ok())
        .flatten();
    let color = role.and_then(|role| state::role_color(extensions::active_guild(), role));
    // SAFETY: both elements are owned by this call, as they are by the one it stands in for.
    unsafe {
        let line = match color {
            Some(color) => native.styled(line, |style| {
                style.put(style.layout.text_color, 1u32);
                style.put(style.layout.text_color + 4, hsla(color));
            }),
            None => line,
        };
        native.push_element(row, line)
    }
}

pub(super) fn hsla(rgb: u32) -> [f32; 4] {
    let [r, g, b] = [16, 8, 0].map(|shift| (rgb >> shift & 0xff) as f32 / 255.0);
    rgb_to_hsla(r, g, b, 1.0)
}

pub fn install(image: &Image) -> String {
    let push = match locate(image) {
        Ok(push) => push,
        Err(error) => return format!("role_colors: {error}"),
    };
    // SAFETY: locate checked that the function takes the five arguments the detour forwards.
    if let Err(error) = unsafe { Hook::install(push, push_detour as *const () as usize, &TRAMPOLINE) } {
        return format!("role_colors: hook failed: {error}");
    }
    natives::register("roleColorMentions", |_| Ok(true.into()));
    format!("role_colors: hooked at {:#x}", push - image.base)
}

#[test]
fn role_colors_locates_the_text_builder() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let push = locate(&image).unwrap();
    crate::utils::pins::Pins::open(&image, "role_colors").address("push", push);
}
