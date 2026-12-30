//! Local names at the three Windows UI string conversions, before layout.
//! The real name, its click handlers and the user's account stay in Phoenix.
use std::{panic::catch_unwind, sync::OnceLock};

use phoenix_hook::image::Image;
use phoenix_runtime::wasm::decorations::local_names_active;
use phoenix_sigs::locate::profiles::{ProfileAt, ProfileName};

use super::{hook, island, user_at};
use crate::{
   accessories::{self, RenderedAccessory},
   headers::{self, SmolStr},
   located,
   members::{HEADERS, MEMBERS, MIN_SNOWFLAKE},
};

/// Both constructors take (out, str pointer, str length). The inline attempt in
/// chat also accepts a non-owning result, which releases the original Arc.
type MakeText = unsafe extern "C" fn(*mut SmolStr, *const u8, usize) -> *mut SmolStr;

static AUTHOR: OnceLock<MakeText> = OnceLock::new();
static DISPLAY: OnceLock<MakeText> = OnceLock::new();
static USERNAME: OnceLock<MakeText> = OnceLock::new();
static IDENTITY: OnceLock<(usize, usize)> = OnceLock::new();

pub(super) fn install(image: &Image<'static>, ix: &located::LazyIndex<'_>) {
   match located::AUTHOR_TEXT.get(ix) {
      Ok(site) => attach(image, site, &[], author as *const () as usize, &AUTHOR),
      Err(err) => log::warn!("desktop names: chat unavailable: {err}"),
   }
   let Ok(ProfileName { profile: ProfileAt::Slot(slot), frame, user_offset, .. }) = located::PROFILE_NAME.get(ix)
   else { return };
   let labels = match located::PROFILE_LABELS.get(ix) {
      Ok(labels) => labels,
      Err(err) => {
         log::warn!("desktop names: profile labels unavailable: {err}");
         return;
      }
   };
   let _ = IDENTITY.set((slot, user_offset));
   let code = island(image, 3, frame, None);
   attach(image, labels.display, &code, profile::<false> as *const () as usize, &DISPLAY);
   attach(image, labels.username, &code, profile::<true> as *const () as usize, &USERNAME);
}

fn attach(image: &Image<'static>, site: usize, code: &[u8], detour: usize, original: &'static OnceLock<MakeText>) {
   // SAFETY: the locators identify only a three-argument string conversion.
   // On profiles the unused fourth register receives the render's frame.
   unsafe {
      hook(image, site, code, detour, |target| {
         let _ = original.set(std::mem::transmute::<usize, MakeText>(target));
      });
   }
}

fn replacement(user: u64, drawn: &[RenderedAccessory], username: bool, current: impl FnOnce() -> Option<u64>) -> Option<SmolStr> {
   let local = headers::local_label(user, drawn, current)?;
   SmolStr::alias(if username { &local.username } else { &local.label })
}

fn resolve(user: u64, profile: bool, username: bool) -> Option<SmolStr> {
   if user < MIN_SNOWFLAKE { return None; }
   let drawn = if profile { MEMBERS.lookup(user) } else { HEADERS.lookup(user) }?;
   replacement(user, &drawn, username, phoenix_runtime::account::current_user)
}

/// # Safety
/// Arguments belong to this call to the original string constructor.
unsafe fn make(
   original: &OnceLock<MakeText>, out: *mut SmolStr, data: *const u8, len: usize, local: Option<SmolStr>,
) -> *mut SmolStr {
   if !out.is_null() && let Some(alias) = local {
      // SAFETY: the caller provided an uninitialized SmolStr return slot.
      unsafe { out.write(alias) };
      return out;
   }
   let Some(orig) = original.get() else { return out };
   // SAFETY: forward exactly once, with the original input still owned by Phoenix.
   unsafe { orig(out, data, len) }
}

unsafe extern "C" fn author(out: *mut SmolStr, data: *const u8, len: usize) -> *mut SmolStr {
   let local = catch_unwind(|| {
      if !local_names_active() { return None; }
      let message = accessories::current_rendering_message_id();
      if message < MIN_SNOWFLAKE { return None; }
      resolve(headers::author_of(message)?, false, false)
   }).ok().flatten();
   // SAFETY: called at the author producer's inline conversion.
   unsafe { make(&AUTHOR, out, data, len, local) }
}

unsafe extern "C" fn profile<const HANDLE: bool>(
   out: *mut SmolStr, data: *const u8, len: usize, frame: *const u8,
) -> *mut SmolStr {
   let local = catch_unwind(|| {
      if !local_names_active() || frame.is_null() { return None; }
      let &(slot, offset) = IDENTITY.get()?;
      // SAFETY: both sites retain the same profile pointer in this frame slot.
      let user = unsafe { user_at(frame, Some(slot), offset) }?;
      resolve(user, true, HANDLE)
   }).ok().flatten();
   let original = if HANDLE { &USERNAME } else { &DISPLAY };
   // SAFETY: the matching conversion for this field, with its own inputs.
   unsafe { make(original, out, data, len, local) }
}

#[cfg(test)]
mod tests {
   use super::*;
   use crate::accessories::LocalName;
   use phoenix_runtime::Piece;

   fn item(parts: &[(u32, &str)]) -> RenderedAccessory {
      let pieces = parts.iter().map(|&(index, text)| Piece {
         index, text: text.to_owned(), icons: vec![], color: None,
      }).collect::<Vec<_>>();
      RenderedAccessory { local_name: Some(LocalName::from_pieces(&pieces)), ..Default::default() }
   }

   #[test]
   fn profile_handles_and_labels_survive_skipped_empty_pieces() {
      let me = MIN_SNOWFLAKE + 5;
      let both = [item(&[(0, "Snow"), (1, "winter")])];
      let nickname = [item(&[(1, "winter")])];
      let display = [item(&[(0, "Snow")])];
      assert_eq!(replacement(me, &both, false, || Some(me)), SmolStr::alias("Snow"));
      assert_eq!(replacement(me, &both, true, || Some(me)), SmolStr::alias("winter"));
      assert_eq!(replacement(me, &nickname, false, || Some(me)), None);
      assert_eq!(replacement(me, &nickname, true, || Some(me)), SmolStr::alias("winter"));
      assert_eq!(replacement(me, &display, true, || Some(me)), None);
      assert_eq!(replacement(me, &both, true, || Some(me+1)), None);
      assert_eq!(replacement(me, &[], false, || Some(me)), None);
   }

   #[test]
   fn constructors_return_one_string_and_leave_the_original_untouched() {
      unsafe extern "C" fn native(out: *mut SmolStr, _: *const u8, _: usize) -> *mut SmolStr {
         // SAFETY: the test provides a live result slot.
         unsafe { out.write(SmolStr::borrowed("original")) };
         out
      }
      let ctor = OnceLock::from(native as MakeText);
      let original = String::from("original");
      for (local, expected) in [(Some("Snow"), "Snow"), (None, "original"), (Some("winter"), "winter")] {
         let mut slot = SmolStr::borrowed("unused");
         let ptr = &raw mut slot;
         // SAFETY: the input lives until the call returns, with a separate output.
         let result = unsafe { make(&ctor, ptr, original.as_ptr(), original.len(), local.and_then(SmolStr::alias)) };
         assert_eq!(result, ptr);
         assert_eq!(slot, SmolStr::borrowed(expected));
         assert_eq!(original, "original");
      }
   }
}
