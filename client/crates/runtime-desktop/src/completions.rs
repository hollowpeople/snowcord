//! Plugin aliases and native rows in the message box's `:` autocomplete,
//! with exact/prefix alias priority and optional custom-emoji filtering.
//!
//! Each row is one of Discord's mention items without a user id, which draws
//! its label beside an avatar showing the label's first letter. Discord's
//! accept inserts its text and a space, as for any item. Rows match when the
//! state builder returns, against names lowercased once when a plugin adds
//! them.

#[path = "completions/items.rs"]
mod items;
use items::{Row, query_at, transform, Layout};

use std::sync::{
   OnceLock,
   PoisonError,
   RwLock,
   atomic::{
      AtomicBool,
      Ordering,
   },
};

use phoenix_hook::image::Image;
use phoenix_runtime::{
   UiRefusal,
   WasmCompletions,
};
use phoenix_sigs::locate::autocomplete::Autocomplete;

/// Some arguments are narrow integers with unspecified high bits. Forward their
/// object representation in the platform's integer registers and stack slots.
type Word = std::mem::MaybeUninit<usize>;
type BuildFn = unsafe extern "C" fn(
   *mut u8,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
) -> *mut u8;

type WideBuildFn = unsafe extern "C" fn(
   *mut u8,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
   Word,
) -> *mut u8;

struct Registration {
   id:     u64,
   plugin: String,
   rows:   Vec<Row>,
   bytes:  usize,
   filter: Option<(Option<u64>, Vec<u64>)>,
}

static FOUND: OnceLock<Autocomplete> = OnceLock::new();
static BUILD: OnceLock<BuildFn> = OnceLock::new();
static WIDE_BUILD: OnceLock<WideBuildFn> = OnceLock::new();
static ROWS: RwLock<Vec<Registration>> = RwLock::new(Vec::new());
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Locates and hooks the autocomplete state builder.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   // arm64 returns the state through `x8`, which this detour doesn't take.
   if !crate::X86_CODE {
      return;
   }
   let found = match crate::located::AUTOCOMPLETE.get(ix) {
      Ok(found) => found,
      Err(err) => {
         log::warn!("autocomplete: {err}");
         return;
      },
   };
   let target = found.build;
   let args = found.args;
   let _ = FOUND.set(found);
   // SAFETY: the locator checks the return slot and the exact number of
   // integer words. Keep separate signatures for both versions.
   let installed = unsafe {
      match args {
         12 => {
            crate::hook::<BuildFn>(
               image,
               target,
               build as *const () as usize,
               "autocomplete: hook failed",
            )
            .is_some_and(|orig| BUILD.set(orig).is_ok())
         },
         14 if cfg!(windows) => {
            crate::hook::<WideBuildFn>(
               image,
               target,
               build_wide as *const () as usize,
               "autocomplete: hook failed",
            )
            .is_some_and(|orig| WIDE_BUILD.set(orig).is_ok())
         },
         _ => false,
      }
   };
   if installed {
      log::info!("autocomplete: hooked {target:#x}");
   }
}

pub fn added(completions: WasmCompletions) -> Result<(), UiRefusal> {
   let (alloc, dealloc) = crate::discord::host_allocator();
   if (BUILD.get().is_none() && WIDE_BUILD.get().is_none()) || alloc.is_none() || dealloc.is_none() || (completions.filter.as_ref().is_some_and(|(channel, _)| channel.is_some()) && !crate::composer::input::tracks_channel()) {
      return Err(UiRefusal::NotFoundInThisBuild);
   }
   let rows: Vec<_> = completions
      .rows
      .into_iter()
      .map(|row| {
         Row {
            key:    row.name.to_lowercase(),
            name:   row.name,
            insert: row.insert,
         }
      })
      .collect();
   let bytes = rows
      .iter()
      .map(|row| row.key.len() + row.name.len() + row.insert.len())
      .sum::<usize>() + completions.filter.as_ref().map_or(0, |(_, ids)| ids.len() * 8);
   let mut all = ROWS.write().unwrap_or_else(PoisonError::into_inner);
   let own = all
      .iter()
      .filter(|set| set.plugin == completions.plugin)
      .map(|set| set.rows.len())
      .sum::<usize>();
   if all.len() >= 128 || all.iter().filter(|set| set.plugin == completions.plugin).count() >= 16 || own + rows.len() > 1024
      || all.iter().map(|set| set.rows.len()).sum::<usize>() + rows.len() > 4096
      || all.iter().map(|set| set.bytes).sum::<usize>() + bytes > 1024 * 1024
   {
      return Err(UiRefusal::Failed);
   }
   ACTIVE.store(true, Ordering::Release);
   all.push(Registration {
      id: completions.id,
      plugin: completions.plugin,
      rows,
      bytes,
      filter: completions.filter,
   });
   drop(all);
   Ok(())
}

pub fn removed(id: u64) {
   let mut all = ROWS.write().unwrap_or_else(PoisonError::into_inner);
   all.retain(|set| set.id != id);
   ACTIVE.store(!all.is_empty(), Ordering::Release);
}

unsafe extern "C" fn build(
   out: *mut u8,
   a1: Word,
   a2: Word,
   a3: Word,
   a4: Word,
   a5: Word,
   a6: Word,
   a7: Word,
   a8: Word,
   a9: Word,
   a10: Word,
   a11: Word,
) -> *mut u8 {
   // The jump is written just before `BUILD` is set, all before Discord runs.
   let original = *BUILD.wait();
   // SAFETY: forwards Discord's arguments to the original builder.
   let ret = unsafe { original(out, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11) };
   // SAFETY: the original builder has initialized the state.
   unsafe { after_build(out) };
   ret
}

unsafe extern "C" fn build_wide(
   out: *mut u8,
   a1: Word,
   a2: Word,
   a3: Word,
   a4: Word,
   a5: Word,
   a6: Word,
   a7: Word,
   a8: Word,
   a9: Word,
   a10: Word,
   a11: Word,
   a12: Word,
   a13: Word,
) -> *mut u8 {
   let original = *WIDE_BUILD.wait();
   // SAFETY: pass all fourteen words unchanged, then use the initialized state.
   unsafe {
      let ret = original(out, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13);
      after_build(out);
      ret
   }
}

unsafe fn after_build(out: *mut u8) {
   if ACTIVE.load(Ordering::Acquire)
      && !out.is_null()
      && let Some(found) = FOUND.get()
   {
      // SAFETY: the builder just built its state in `out`, which its caller
      // owns on this thread.
      let _ = std::panic::catch_unwind(|| unsafe { append(found, out) });
   }
}

/// Appends the rows matching an open `:` query to the state at `state`.
///
/// # Safety
///
/// `state` is a live autocomplete state laid out as `found` says, which no
/// other thread touches.
unsafe fn append(found: &Autocomplete, state: *mut u8) {
   // SAFETY: an empty state initializes only the discriminant.
   if unsafe { state.cast::<u32>().read_unaligned() } == found.none {
      return;
   }
   // SAFETY: the returned state is open and the locator bounds its trigger field.
   if unsafe { state.add(found.trigger).cast::<u32>().read_unaligned() } != u32::from(':') {
      return;
   }
   // SAFETY: the query is a `String` inside the state.
   let Some(query) = (unsafe { query_at(state.add(found.query)) }) else {
      return;
   };
   let (rows, filters) = snapshot();
   let (Some(alloc), Some(dealloc)) = crate::discord::host_allocator() else { return };
   // SAFETY: this live vector and the located item String/drop layout belong to the builder.
   let layout = Layout { drop_item: found.drop_item, item_size: found.item_size, label: found.label, insert: found.insert, absent: found.absent.clone() };
   unsafe { transform(&layout, state.add(found.items), &query, &rows, &filters, alloc, dealloc) };

}

fn snapshot() -> (Vec<Row>, Vec<Vec<u64>>) {
   let all = ROWS.read().unwrap_or_else(PoisonError::into_inner);
   let mut sets: Vec<_> = all.iter().collect();
   sets.sort_by(|a, b| (&a.plugin, a.id).cmp(&(&b.plugin, b.id)));
   let channel = crate::composer::input::drawn_channel();
   let filters = sets.iter().filter_map(|set| set.filter.as_ref()).map(|(expected, ids)| {
      if expected.is_some() && *expected != channel { Vec::new() } else { ids.clone() }
   }).collect();
   (sets.into_iter().flat_map(|set| set.rows.clone()).collect(), filters)
}


#[cfg(test)]
mod tests {
   use super::*;
   #[test]
   fn both_builders_preserve_every_argument() {
      unsafe extern "C" fn narrow(out: *mut u8, a1: Word, a2: Word, a3: Word, a4: Word,
         a5: Word, a6: Word, a7: Word, a8: Word, a9: Word, a10: Word, a11: Word) -> *mut u8 {
         // SAFETY: this test initializes every argument below.
         let words = unsafe { [a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11].map(|w| w.assume_init()) };
         assert_eq!(words, std::array::from_fn(|i| usize::MAX - i));
         assert!(out.is_null());
         out
      }
      unsafe extern "C" fn wide(out: *mut u8, a1: Word, a2: Word, a3: Word, a4: Word,
         a5: Word, a6: Word, a7: Word, a8: Word, a9: Word, a10: Word, a11: Word,
         a12: Word, a13: Word) -> *mut u8 {
         // SAFETY: this test initializes every argument below.
         let words = unsafe { [a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13].map(|w| w.assume_init()) };
         assert_eq!(words, std::array::from_fn(|i| usize::MAX - i));
         assert!(out.is_null());
         out
      }
      assert!(BUILD.set(narrow).is_ok());
      assert!(WIDE_BUILD.set(wide).is_ok());
      let w = |i| Word::new(usize::MAX - i);
      // SAFETY: mock builders accept these initialized words and a null output.
      unsafe {
         assert!(build(std::ptr::null_mut(), w(0), w(1), w(2), w(3), w(4), w(5),
            w(6), w(7), w(8), w(9), w(10)).is_null());
         assert!(build_wide(std::ptr::null_mut(), w(0), w(1), w(2), w(3), w(4), w(5),
            w(6), w(7), w(8), w(9), w(10), w(11), w(12)).is_null());
      }
   }

   #[test]
   fn registrations_compose_and_release() {
      let mut all = ROWS.write().unwrap();
      all.push(Registration { id: 91, plugin: "B".into(), rows: vec![], bytes: 0, filter: Some((None, vec![42])) });
      all.push(Registration { id: 92, plugin: "A".into(), rows: vec![], bytes: 0, filter: Some((Some(999), vec![42])) });
      drop(all);
      let (_, filters) = snapshot();
      assert_eq!(filters, [vec![], vec![42]]);
      removed(91);
      assert!(ACTIVE.load(Ordering::Acquire));
      removed(92);
      assert!(!ACTIVE.load(Ordering::Acquire));
      assert!(snapshot().1.is_empty());
      assert!(matches!(added(WasmCompletions { id: 93, plugin: "test".into(), rows: vec![], filter: Some((None, vec![])) }), Err(UiRefusal::NotFoundInThisBuild)));
      assert!(ROWS.read().unwrap().is_empty());
   }
}
