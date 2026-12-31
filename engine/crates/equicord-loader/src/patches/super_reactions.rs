use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_x86::{Code, Instruction, OpKind, Register};

use super::locate::{functions_referencing, x86_code, x86_entry};
use crate::api::{settings_model, state};
use crate::utils::hook::Hook;
use crate::utils::image::Image;

static TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static FIELDS: OnceLock<Fields> = OnceLock::new();

type Toggle = extern "C-unwind" fn(usize, usize, usize, usize) -> usize;

/// Where the emoji picker keeps what its Super Reactions button shows.
struct Fields {
    /// Zero when the picker is there to react.
    message: usize,
    /// Two until the picker first draws the button, then zero until someone presses it.
    notice: usize,
    on: usize,
}

fn field(ins: &Instruction, code: Code) -> Option<usize> {
    (ins.code() == code && ins.memory_base() != Register::RSP && ins.memory_base() != Register::RBP)
        .then(|| ins.memory_displacement64() as usize)
}

// The function that fills in the button names all three of its texts. It first leaves when the picker isn't there to
// react, then asks whether the notice is still to come (2) or was seen, and copies whether the button is on.
fn locate(image: &Image) -> Result<(usize, Fields), String> {
    let mut found = functions_referencing(image, b"SUPER_REACTION_TOGGLE_ENABLED");
    for text in [b"SUPER_REACTION_TOGGLE_DISABLED".as_slice(), b"SUPER_REACTIONS_UNLIMITED_NOTICE_TITLE"] {
        let other = functions_referencing(image, text);
        found.retain(|at| other.contains(at));
    }
    let [toggle] = found.into_iter().collect::<Vec<_>>()[..] else {
        return Err("button not unique".into());
    };
    let (start, end) = image.function_bounds(toggle).ok_or("button has no end")?;
    let code = x86_code(image, start, end);
    let compared = |ins: &Instruction, value: u8| {
        field(ins, Code::Cmp_rm8_imm8).filter(|_| ins.immediate8() == value)
    };
    let message = code
        .iter()
        .find_map(|ins| compared(ins, 0).filter(|_| ins.memory_base() == Register::RDX))
        .ok_or("no check of what the picker is for")?;
    let mut notices: Vec<usize> = code.iter().filter_map(|ins| compared(ins, 2)).collect();
    notices.retain(|at| code.iter().any(|ins| compared(ins, 0) == Some(*at)));
    let [notice] = notices[..] else {
        return Err("no notice of the button".into());
    };
    let mut on: Vec<usize> = code
        .iter()
        .filter(|ins| ins.op0_kind() == OpKind::Register)
        .filter_map(|ins| field(ins, Code::Mov_r8_rm8))
        .filter(|at| at.abs_diff(notice) < 16)
        .collect();
    on.sort_unstable();
    on.dedup();
    let [on] = on[..] else {
        return Err("no state of the button".into());
    };
    Ok((x86_entry(image, toggle, 4)?, Fields { message, notice, on }))
}

fn wanted() -> bool {
    settings_model::get_or("plugins.SuperReactionTweaks.enabled", false)
        && settings_model::get_or("plugins.SuperReactionTweaks.superReactByDefault", true)
        && state::has_nitro()
}

extern "C-unwind" fn toggle_detour(out: usize, picker: usize, a: usize, b: usize) -> usize {
    // SAFETY: set before the entry is patched.
    let original: Toggle = unsafe { std::mem::transmute(TRAMPOLINE.load(Ordering::Acquire)) };
    if let Some(fields) = FIELDS.get()
        && picker >= 0x10000
        && wanted()
    {
        // SAFETY: `picker` is the leased picker, and locate read the three bytes off this very function.
        unsafe {
            let byte = |offset: usize| (picker + offset) as *mut u8;
            if *byte(fields.message) == 0 && *byte(fields.notice) == 2 {
                *byte(fields.on) = 1;
                let result = original(out, picker, a, b);
                // Discord moves on from 2 once it lets the account use the button.
                if *byte(fields.notice) == 2 {
                    *byte(fields.on) = 0;
                }
                return result;
            }
        }
    }
    original(out, picker, a, b)
}

pub fn install(image: &Image) -> String {
    let (toggle, fields) = match locate(image) {
        Ok(found) => found,
        Err(error) => return format!("super_reactions: {error}"),
    };
    let _ = FIELDS.set(fields);
    // SAFETY: locate checked that the function takes the four arguments the detour forwards.
    match unsafe { Hook::install(toggle, toggle_detour as *const () as usize, &TRAMPOLINE) } {
        Ok(_) => format!("super_reactions: hooked at {:#x}", toggle - image.base),
        Err(error) => format!("super_reactions: hook failed: {error}"),
    }
}

#[test]
fn super_reactions_locates_the_button() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let (toggle, fields) = locate(&image).unwrap();
    use crate::utils::pins::{Offset, Pins};
    let mut pins = Pins::open(&image, "super_reactions");
    pins.address("button", toggle);
    pins.pin("message_offset", Some(Offset(fields.message)));
    pins.pin("notice_offset", Some(Offset(fields.notice)));
    pins.pin("on_offset", Some(Offset(fields.on)));
}

#[test]
fn super_reactions_start_on_only_for_a_fresh_picker_with_nitro() {
    // What Discord does with the notice when the account may use the button.
    extern "C-unwind" fn allowed(_: usize, picker: usize, _: usize, _: usize) -> usize {
        // SAFETY: the test passes `bytes` below.
        let bytes = unsafe { &mut *(picker as *mut [u8; 3]) };
        if bytes[1] == 2 {
            bytes[1] = 0;
        }
        bytes[2].into()
    }
    extern "C-unwind" fn refused(_: usize, _: usize, _: usize, _: usize) -> usize {
        0
    }
    let _lock = settings_model::tests::LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = FIELDS.set(Fields { message: 0, notice: 1, on: 2 });
    let plugin = "plugins.SuperReactionTweaks.enabled";
    settings_model::set(plugin, true);
    let me = |kind: u8| {
        state::reset();
        state::ingest("READY", &format!(r#"{{"user":{{"id":"848339671629299742","username":"a","premium_type":{kind}}}}}"#));
    };
    let draw = |bytes: &mut [u8; 3], discord: Toggle| {
        TRAMPOLINE.store(discord as *const () as usize, Ordering::Release);
        toggle_detour(0, bytes.as_mut_ptr() as usize, 0, 0)
    };
    me(2);
    let mut picker = [0, 2, 0];
    assert_eq!((draw(&mut picker, allowed), picker), (1, [0, 0, 1]));
    picker = [0, 1, 0];
    assert_eq!((draw(&mut picker, allowed), picker), (0, [0, 1, 0]));
    picker = [1, 2, 0];
    assert_eq!(draw(&mut picker, allowed), 0);
    picker = [0, 2, 0];
    draw(&mut picker, refused);
    assert_eq!(picker, [0, 2, 0]);
    me(0);
    assert_eq!(draw(&mut picker, allowed), 0);
    settings_model::remove(plugin);
    me(2);
    picker = [0, 2, 0];
    assert_eq!(draw(&mut picker, allowed), 0);
    state::reset();
}
