use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use iced_x86::{Code, Instruction, Register};

use super::better_activities::{self, Child};
use super::locate::{functions_referencing, x86_code, x86_entry};
use super::role_colors;
use crate::api::settings_model;
use crate::components::gpui::SharedString;
use crate::plugins::natives;
use crate::utils::hook::{Hook, replace_direct_call};
use crate::utils::image::Image;

const REACTORS: usize = 0;
const VOTERS: usize = 1;

static REACTOR: AtomicUsize = AtomicUsize::new(0);
static VOTER: AtomicUsize = AtomicUsize::new(0);
static REACTIONS: AtomicUsize = AtomicUsize::new(0);
static USERNAME: AtomicUsize = AtomicUsize::new(0);
static PUSH: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static VIEW: OnceLock<View> = OnceLock::new();
static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);
static TIMES: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);

thread_local! {
    /// The person whose row is being built: their server or zero, their ID, and the channel of the reaction.
    static ROW: Cell<(u64, u64, u64)> = const { Cell::new((0, 0, 0)) };
}

/// Where the window that lists who reacted keeps what it shows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct View {
    /// The channel, with the message right after it.
    channel: usize,
    /// The chosen reaction's emoji, whose first word is two until someone chooses one.
    emoji: usize,
    burst: usize,
}

/// The reaction that the open window lists.
struct Shown {
    channel: u64,
    message: u64,
    emoji: String,
    burst: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Emoji {
    kind: u32,
    id: u64,
    _between: [u64; 5],
    name: usize,
    len: usize,
}

#[repr(C)]
struct Reaction {
    emoji: Emoji,
    _count: [u32; 9],
    burst: u8,
}

const _: () = assert!(
    std::mem::offset_of!(Emoji, name) == 0x38 && std::mem::offset_of!(Reaction, burst) == 0x6c && size_of::<Reaction>() == 0x70
);

impl Emoji {
    /// What the gateway tells one emoji from another by.
    unsafe fn key(&self) -> String {
        if self.kind == 1 {
            return self.id.to_string();
        }
        if self.name < 0x10000 || self.len > 64 {
            return String::new();
        }
        // SAFETY: a standard emoji is an `Arc<str>`, whose text comes after its two counters.
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts((self.name + 16) as *const u8, self.len) }).into_owned()
    }
}

struct Sites {
    /// The row of someone who reacted, and the call that adds their name to it.
    reactor: usize,
    reactor_name: (usize, usize),
    /// The call that adds their username next.
    username: (usize, usize),
    /// The same for someone who voted in a poll.
    voter: usize,
    voter_name: (usize, usize),
    /// Reads the reactions of the message that the window is about.
    reactions: usize,
    view: View,
}

fn only(image: &Image, text: &[u8]) -> Result<usize, String> {
    let name = String::from_utf8_lossy(text).into_owned();
    match functions_referencing(image, text).into_iter().collect::<Vec<_>>()[..] {
        [found] => Ok(found),
        _ => Err(format!("{name} not unique")),
    }
}

fn body(image: &Image, func: usize) -> Result<Vec<Instruction>, String> {
    let (start, end) = image.function_bounds(func).ok_or("function has no end")?;
    Ok(x86_code(image, start, end))
}

fn calls(code: &[Instruction]) -> Vec<(usize, usize)> {
    let direct = code.iter().filter(|ins| ins.code() == Code::Call_rel32_64);
    direct.map(|ins| (ins.ip() as usize, ins.near_branch_target() as usize)).collect()
}

/// Where a call ends up when the function it names starts with a jump.
fn landing(image: &Image, func: usize) -> usize {
    match x86_code(image, func, func + 5).first() {
        Some(ins) if ins.code() == Code::Jmp_rel32_64 => ins.near_branch_target() as usize,
        _ => func,
    }
}

/// A function that only wraps an element, which is zero and then the element, and hands it to its parent.
fn is_push(image: &Image, func: usize) -> bool {
    body(image, func).is_ok_and(|code| {
        code.len() < 16
            && code.iter().any(|ins| ins.code() == Code::Mov_rm32_imm32 && ins.memory_displacement64() == 0 && ins.immediate32() == 0)
            && code.iter().any(|ins| ins.code() == Code::Mov_rm64_r64 && ins.memory_displacement64() == 8 && ins.op1_register() == Register::RDX)
    })
}

/// Rows copy the person's name into a text and add it, after a style or two.
fn name_push(image: &Image, code: &[Instruction], text: usize) -> Result<(usize, usize), String> {
    let calls = calls(code);
    let mut at = calls.iter().enumerate().filter(|(_, (_, callee))| landing(image, *callee) == text);
    let (Some((at, _)), None) = (at.next(), at.next()) else {
        return Err("name not unique".into());
    };
    let after = calls[at + 1..].iter().take(4);
    after.copied().find(|&(_, callee)| is_push(image, callee)).ok_or_else(|| "name is not added".into())
}

/// Both kinds of row find their person in a list of 40 bytes each, with the ID after the name.
fn reads_people(code: &[Instruction]) -> bool {
    code.iter().any(|ins| ins.code() == Code::Lea_r64_m && ins.memory_base() == ins.memory_index() && ins.memory_index_scale() == 4)
        && code.iter().any(|ins| ins.is_shift_by(3))
}

trait Shift {
    fn is_shift_by(&self, by: u8) -> bool;
}

impl Shift for Instruction {
    fn is_shift_by(&self, by: u8) -> bool {
        self.code() == Code::Shl_rm64_imm8 && self.immediate8() == by
    }
}

fn locate(image: &Image) -> Result<Sites, String> {
    let reactor = only(image, b"reactor-name")?;
    let username = only(image, b"reactor-username")?;
    let code = body(image, reactor)?;
    if !reads_people(&code[..code.len().min(32)]) {
        return Err("no list of people".into());
    }
    let direct = calls(&code);
    let mut usernames = direct.iter().copied().filter(|&(_, callee)| callee == username);
    let (Some(username), None) = (usernames.next(), usernames.next()) else {
        return Err("username not unique".into());
    };
    // The name's text is the last thing made before its ID is set, and the username follows it.
    let named = direct.iter().rposition(|&(site, callee)| site < username.0 && is_push(image, callee)).ok_or("name is not added")?;
    let text = named.checked_sub(3).map(|at| landing(image, direct[at].1)).ok_or("no text of the name")?;
    let reactor_name = name_push(image, &code, text)?;

    // Only the row of a voter adds a name, and the list it comes from picks that person.
    let voters: Vec<_> = image
        .functions_in_file(b"poll_voters.rs")
        .into_iter()
        .filter(|&(start, _)| image.callers(start).iter().any(|&at| body(image, at).is_ok_and(|code| reads_people(&code))))
        .filter_map(|(start, _)| Some((start, name_push(image, &body(image, start).ok()?, text).ok()?)))
        .collect();
    let [(voter, voter_name)] = voters[..] else {
        return Err("voter not unique".into());
    };

    let (reactions, view) = locate_view(image)?;
    Ok(Sites {
        reactor: x86_entry(image, reactor, 4)?,
        reactor_name,
        username,
        voter: x86_entry(image, voter, 5)?,
        voter_name,
        reactions: x86_entry(image, reactions, 3)?,
        view,
    })
}

// The window reads the reactions, then looks for the chosen one among them if there is one.
fn locate_view(image: &Image) -> Result<(usize, View), String> {
    let renders = functions_referencing(image, b"reactors");
    let field = |ins: &Instruction, code: Code| {
        let based = !matches!(ins.memory_base(), Register::RBP | Register::RSP | Register::RIP | Register::None);
        (ins.code() == code && based).then(|| ins.memory_displacement64() as usize)
    };
    for render in renders {
        let code = body(image, render)?;
        for (at, ins) in code.iter().enumerate().filter(|(_, ins)| ins.code() == Code::Call_rel32_64) {
            let after = &code[at + 1..code.len().min(at + 12)];
            let chosen = after.iter().find(|ins| ins.code() == Code::Cmp_rm32_imm8 && ins.immediate8to32() == 2);
            let Some(emoji) = chosen.and_then(|ins| field(ins, Code::Cmp_rm32_imm8)) else {
                continue;
            };
            let Some(burst) = after.iter().find_map(|ins| field(ins, Code::Mov_r8_rm8)) else {
                continue;
            };
            let reactions = ins.near_branch_target() as usize;
            let reads: Vec<usize> = body(image, reactions)?.iter().filter_map(|ins| field(ins, Code::Mov_r64_rm64)).collect();
            let pair = reads.windows(2).find(|pair| pair[0] > 0x100 && pair[1] == pair[0] + 8);
            let Some(&[channel, _]) = pair else {
                continue;
            };
            if code.iter().any(|ins| field(ins, Code::Mov_r64_rm64) == Some(channel)) && burst == emoji + 0x50 {
                return Ok((reactions, View { channel, emoji, burst }));
            }
        }
    }
    Err("reactions not found".into())
}

extern "C-unwind" fn reactor_detour(out: usize, list: *const u64, index: usize, window: usize) -> usize {
    // SAFETY: set before the entry is patched.
    let original: extern "C-unwind" fn(usize, *const u64, usize, usize) -> usize =
        unsafe { std::mem::transmute(REACTOR.load(Ordering::Acquire)) };
    // SAFETY: the row starts with these reads: its server, the list of people, and the channel.
    let row = unsafe {
        let people = *list.add(2) as *const u64;
        (index < *people.add(4) as usize).then(|| {
            let person = (*people.add(3) as *const u64).add(index * 5);
            (server(*list, *list.add(1)), *person.add(2), *list.add(4))
        })
    };
    ROW.set(row.unwrap_or_default());
    let result = original(out, list, index, window);
    ROW.set((0, 0, 0));
    result
}

extern "C-unwind" fn voter_detour(person: *const u64, tag: u64, guild: u64, window: usize, cx: usize) -> usize {
    // SAFETY: set before the entry is patched.
    let original: extern "C-unwind" fn(*const u64, u64, u64, usize, usize) -> usize =
        unsafe { std::mem::transmute(VOTER.load(Ordering::Acquire)) };
    // SAFETY: the row takes the person's name and then their ID.
    ROW.set((server(tag, guild), unsafe { *person.add(2) }, 0));
    let result = original(person, tag, guild, window, cx);
    ROW.set((0, 0, 0));
    result
}

fn server(tag: u64, guild: u64) -> u64 {
    if tag == 1 { guild } else { 0 }
}

extern "C-unwind" fn name_detour<const KIND: usize>(line: usize, mut name: usize) -> usize {
    // SAFETY: set before the call is replaced.
    let original: extern "C-unwind" fn(usize, usize) -> usize = unsafe { std::mem::transmute(PUSH[KIND].load(Ordering::Acquire)) };
    let (guild, user, _) = ROW.get();
    let wanted = role_colors::shows(if KIND == REACTORS { "reactorsList" } else { "pollResults" });
    if user != 0
        && wanted
        && let Some(native) = better_activities::native()
        && let Some(color) = role_colors::name_color(guild, user)
    {
        // SAFETY: this call owns the name, as the one it stands in for does.
        name = unsafe {
            native.styled(name, |style| {
                style.put(style.layout.text_color, 1u32);
                style.put(style.layout.text_color + 4, role_colors::hsla(color));
            })
        };
    }
    original(line, name)
}

extern "C-unwind" fn username_detour(line: usize, username: usize) -> usize {
    // SAFETY: set before the call is replaced.
    let original: extern "C-unwind" fn(usize, usize) -> usize = unsafe { std::mem::transmute(USERNAME.load(Ordering::Acquire)) };
    let line = original(line, username);
    let (_, user, channel) = ROW.get();
    let (Some(time), Some(native)) = (reacted_at(channel, user), better_activities::native()) else {
        return line;
    };
    // SAFETY: the line is ours again once the username is on it.
    unsafe {
        let label = native.styled(native.line(0.0), |style| {
            style.px::<1>(style.layout.font_size, 12.0);
            style.put(style.layout.opacity, 1u32);
            style.put(style.layout.opacity + 4, 0.7f32);
        });
        native.push_element(line, native.push(label, &Child::text(SharedString::owned(&time))))
    }
}

fn reacted_at(channel: u64, user: u64) -> Option<String> {
    if user == 0 || !settings_model::get_or("plugins.ReactionTimestamps.enabled", false) {
        return None;
    }
    let shown = SHOWN.lock().unwrap_or_else(|err| err.into_inner());
    let Shown { message, emoji, burst, .. } = shown.as_ref().filter(|shown| shown.channel == channel)?;
    let key = format!("{channel}:{message}:{emoji}:{}:{user}", u8::from(*burst));
    TIMES.lock().unwrap_or_else(|err| err.into_inner()).get(&key).cloned()
}

extern "C-unwind" fn reactions_detour(out: *mut [usize; 3], window: usize, cx: usize) -> *mut [usize; 3] {
    // SAFETY: set before the entry is patched.
    let original: extern "C-unwind" fn(*mut [usize; 3], usize, usize) -> *mut [usize; 3] =
        unsafe { std::mem::transmute(REACTIONS.load(Ordering::Acquire)) };
    let result = original(out, window, cx);
    if let Some(view) = VIEW.get().filter(|_| settings_model::get_or("plugins.ReactionTimestamps.enabled", false)) {
        // SAFETY: Discord read the same fields of the window, and `out` is now the list of the message's reactions.
        let shown = unsafe { shown(window, view, *out) };
        *SHOWN.lock().unwrap_or_else(|err| err.into_inner()) = shown;
    }
    result
}

unsafe fn shown(window: usize, view: &View, [_, first, len]: [usize; 3]) -> Option<Shown> {
    // SAFETY: the caller passes a live window and the list that Discord made of its message's reactions.
    unsafe {
        let [channel, message] = *((window + view.channel) as *const [u64; 2]);
        let chosen = &*((window + view.emoji) as *const Emoji);
        let reactions = if len == 0 { &[] } else { std::slice::from_raw_parts(first as *const Reaction, len) };
        let key = |reaction: &Reaction| (reaction.emoji.key(), reaction.burst != 0);
        let chosen = (chosen.kind != 2).then(|| (chosen.key(), *((window + view.burst) as *const u8) != 0));
        // Discord lists the first reaction when the chosen one is gone.
        let chosen = chosen.filter(|chosen| reactions.iter().any(|reaction| key(reaction) == *chosen));
        let (emoji, burst) = chosen.or_else(|| reactions.first().map(key))?;
        Some(Shown { channel, message, emoji, burst })
    }
}

/// Takes what changed: a text for a reaction that was seen, null for one that is gone, and everything goes without it.
fn set_times(args: &serde_json::Value) -> Result<serde_json::Value, String> {
    let mut times = TIMES.lock().unwrap_or_else(|err| err.into_inner());
    let Some(changed) = args[0].as_object() else {
        times.clear();
        return Ok(true.into());
    };
    for (key, time) in changed {
        match time.as_str() {
            Some(time) => times.insert(key.clone(), time.to_owned()),
            None => times.remove(key),
        };
    }
    Ok(true.into())
}

pub(crate) fn register() {
    natives::register("setReactionTimes", set_times);
}

#[cfg(test)]
pub(crate) fn time(key: &str) -> Option<String> {
    TIMES.lock().unwrap_or_else(|err| err.into_inner()).get(key).cloned()
}

pub fn install(image: &Image) -> String {
    let sites = match locate(image) {
        Ok(sites) => sites,
        Err(error) => return format!("reactors: {error}"),
    };
    let _ = VIEW.set(sites.view);
    let hook = |entry, detour, trampoline| {
        // SAFETY: locate checked that each function takes the arguments its detour forwards.
        unsafe { Hook::install(entry, detour, trampoline) }.map(|_| ())
    };
    let call = |(site, callee): (usize, usize), detour, original: &AtomicUsize| {
        original.store(callee, Ordering::Release);
        replace_direct_call(image, site, callee, detour, || Ok(()))
    };
    let done = call(sites.reactor_name, name_detour::<REACTORS> as *const () as usize, &PUSH[REACTORS])
        .and_then(|()| call(sites.username, username_detour as *const () as usize, &USERNAME))
        .and_then(|()| call(sites.voter_name, name_detour::<VOTERS> as *const () as usize, &PUSH[VOTERS]))
        .and_then(|()| hook(sites.reactor, reactor_detour as *const () as usize, &REACTOR))
        .and_then(|()| hook(sites.voter, voter_detour as *const () as usize, &VOTER))
        .and_then(|()| hook(sites.reactions, reactions_detour as *const () as usize, &REACTIONS));
    if let Err(error) = done {
        return format!("reactors: hook failed: {error}");
    }
    register();
    format!("reactors: hooked at {:#x}, voters at {:#x}", sites.reactor - image.base, sites.voter - image.base)
}

#[test]
fn reactors_locates_the_rows_and_the_window() {
    let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
        return;
    };
    let sites = locate(&image).unwrap();
    use crate::utils::pins::{Offset, Pins};
    let mut pins = Pins::open(&image, "reactors");
    pins.address("reactor", sites.reactor);
    pins.address("reactor_name", sites.reactor_name.0);
    pins.address("username", sites.username.0);
    pins.address("voter", sites.voter);
    pins.address("voter_name", sites.voter_name.0);
    pins.address("reactions", sites.reactions);
    pins.pin("channel_offset", Some(Offset(sites.view.channel)));
    pins.pin("emoji_offset", Some(Offset(sites.view.emoji)));
    pins.pin("burst_offset", Some(Offset(sites.view.burst)));
}

#[test]
fn reactors_know_the_time_of_the_reaction_that_is_shown() {
    let _lock = settings_model::tests::LOCK.lock().unwrap_or_else(|e| e.into_inner());
    settings_model::set("plugins.ReactionTimestamps.enabled", true);
    let mut heart = vec![1usize, 1];
    heart.push(usize::from_le_bytes(*b"\xe2\x9d\xa4\xef\xb8\x8f\0\0"));
    let standard = Emoji { kind: 0, id: 0, _between: [0; 5], name: heart.as_ptr() as usize, len: 6 };
    let custom = Emoji { kind: 1, id: 42, _between: [0; 5], name: 0, len: 0 };
    let reactions = [
        Reaction { emoji: standard, _count: [0; 9], burst: 0 },
        Reaction { emoji: custom, _count: [0; 9], burst: 1 },
    ];
    #[repr(C)]
    struct Window {
        place: [u64; 2],
        emoji: Emoji,
        burst: u8,
    }
    let view = View { channel: 0, emoji: 16, burst: 16 + size_of::<Emoji>() };
    let mut window = Window { place: [7, 8], emoji: Emoji { kind: 2, ..custom }, burst: 0 };
    let time = |window: &Window, len: usize| {
        // SAFETY: the list and the window live above.
        let found = unsafe { shown(std::ptr::from_ref(window) as usize, &view, [2, reactions.as_ptr() as usize, len]) };
        *SHOWN.lock().unwrap() = found;
        reacted_at(7, 9)
    };
    set_times(&serde_json::json!([{ "7:8:❤️:0:9": "first", "7:8:42:1:9": "second" }])).unwrap();
    assert_eq!(time(&window, 2).as_deref(), Some("first"));
    window.emoji.kind = 1;
    window.burst = 1;
    assert_eq!(time(&window, 2).as_deref(), Some("second"));
    assert_eq!(time(&window, 1).as_deref(), Some("first"), "the chosen reaction is gone");
    assert_eq!(time(&window, 0), None);
    time(&window, 2);
    assert_eq!(reacted_at(6, 9), None, "another channel");
    set_times(&serde_json::json!([{ "7:8:42:1:9": null }])).unwrap();
    assert_eq!(reacted_at(7, 9), None);
    set_times(&serde_json::json!([])).unwrap();
    assert!(TIMES.lock().unwrap().is_empty());
    settings_model::set("plugins.ReactionTimestamps.enabled", false);
}
