//! The "Did you know" line of Phoenix's connecting screen. One function gives the tip for a number, so a plugin's own
//! lines go in there. Phoenix asks again on every frame and the number stays, so one number always gives one line.

use std::ffi::c_void;
use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::locate::{functions_referencing, x86_entry};
use crate::api::SharedString;
use crate::utils::hook::Hook;
use crate::utils::image::Image;

const TIP: &[u8] = b"Group DMs can have up to ten members";
const MOST: usize = 1000;
const LONGEST: usize = 500;

/// Phoenix's answer: no "nothing here" mark, then the text.
#[repr(C)]
struct Tip {
    missing: usize,
    text: SharedString,
}

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static QUOTES: RwLock<Vec<&'static str>> = RwLock::new(Vec::new());

/// Shows `quotes` in place of Phoenix's tips, or Phoenix's own when there are none.
pub fn set(quotes: &[String]) {
    // The text is kept for good, since a frame may still show it. The same line is kept once.
    static KEPT: RwLock<Vec<&'static str>> = RwLock::new(Vec::new());
    let mut kept = KEPT.write().unwrap_or_else(|err| err.into_inner());
    let lines = quotes
        .iter()
        .map(|quote| quote.trim())
        .filter(|quote| !quote.is_empty() && quote.len() <= LONGEST)
        .take(MOST)
        .map(|quote| {
            kept.iter().copied().find(|old| *old == quote).unwrap_or_else(|| {
                let quote: &'static str = Box::leak(quote.to_owned().into_boxed_str());
                kept.push(quote);
                quote
            })
        })
        .collect();
    *QUOTES.write().unwrap_or_else(|err| err.into_inner()) = lines;
}

fn quote(number: usize) -> Option<&'static str> {
    let quotes = QUOTES.read().ok()?;
    // Phoenix has fewer tips than there may be lines, so each start of Phoenix begins at another place.
    let start = std::process::id() as usize / 4;
    let at = start.wrapping_mul(31).wrapping_add(number).checked_rem(quotes.len())?;
    quotes.get(at).copied()
}

extern "C-unwind" fn tip_detour(out: *mut Tip, number: usize) -> *mut c_void {
    if let Some(text) = quote(number & 0xff) {
        // SAFETY: `out` is where the caller wants its answer, which is not yet written.
        unsafe { out.write(Tip { missing: 0, text: SharedString::new(text) }) };
        return out.cast();
    }
    // SAFETY: set before the entry is patched.
    let original: extern "C-unwind" fn(*mut Tip, usize) -> *mut c_void =
        unsafe { std::mem::transmute(ORIGINAL.load(Ordering::Acquire)) };
    original(out, number)
}

fn locate(image: &Image) -> Result<usize, String> {
    let found = functions_referencing(image, TIP);
    let mut found = found.into_iter();
    match (found.next(), found.next()) {
        (Some(target), None) => x86_entry(image, target, 2),
        (None, _) => Err("the loading tips were not found".to_owned()),
        _ => Err("the loading tips are not unique".to_owned()),
    }
}

pub fn install(image: &Image) -> String {
    match locate(image) {
        // SAFETY: the target starts the function that gives a tip, and the detour takes and returns what it does.
        Ok(target) => match unsafe { Hook::install(target, tip_detour as *const () as usize, &ORIGINAL) } {
            Ok(hook) => {
                std::mem::forget(hook);
                format!("LoadingQuotes: hooked the tips at {:#x}", target - image.base)
            }
            Err(err) => format!("LoadingQuotes: {err}"),
        },
        Err(err) => format!("LoadingQuotes: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locates_the_tips() {
        let Some((_memory, image)) = crate::utils::image::testing::load("EQUICORD_TEST_PE") else {
            return;
        };
        let target = locate(&image).unwrap();
        let (start, end) = image.function_bounds(target).unwrap();
        assert_eq!(start, target);
        assert!(end > start);
    }

    #[test]
    fn a_number_keeps_its_line() {
        assert_eq!(quote(3), None);
        set(&["one".into(), "  ".into(), " two ".into()]);
        let first = quote(3).unwrap();
        assert!(["one", "two"].contains(&first));
        assert_eq!(quote(3), Some(first));
        assert_ne!(quote(4), Some(first));
        let mut out = std::mem::MaybeUninit::<Tip>::uninit();
        tip_detour(out.as_mut_ptr(), 3);
        // SAFETY: the detour wrote it.
        let tip = unsafe { out.assume_init() };
        assert_eq!(tip.missing, 0);
        assert_eq!(std::mem::size_of::<Tip>(), 32);
        std::mem::forget(tip);
        set(&[]);
        assert_eq!(quote(3), None);
    }
}
