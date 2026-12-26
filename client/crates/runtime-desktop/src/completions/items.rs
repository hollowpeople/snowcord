//! Ownership-preserving transformations of located native autocomplete items.
#[allow(dead_code)]
#[path = "policy.rs"]
mod policy;
type HostAllocFn = unsafe extern "C" fn(usize, usize) -> *mut u8;
type HostDeallocFn = unsafe extern "C" fn(*mut u8, usize, usize);

pub struct Layout {
   pub drop_item: usize,
   pub item_size: usize,
   pub label: usize,
   pub insert: usize,
   pub absent: Vec<usize>,
}

/// Discord's emoji search keeps its first 20 matches (gbd95647), and plugin
/// rows stop at as many.
const MAX_ROWS: usize = 20;
/// The longest query read off the state.
const MAX_QUERY: usize = 256;
/// The most items a state is believed to hold.
const MAX_ITEMS: usize = 4096;
/// Items hold `u64`s and `String`s.
const ITEM_ALIGN: usize = 8;

/// A plugin's row, with its name lowercased for matching.
#[derive(Clone)]
pub struct Row {
   pub key:    String,
   pub name:   String,
   pub insert: String,
}

/// A `String` or `Vec` as its three words: capacity, pointer, length.
#[repr(C)]
#[derive(Clone, Copy)]
struct Raw {
   cap: usize,
   ptr: *mut u8,
   len: usize,
}

/// The lowercased text after `:`, when there is any.
///
/// # Safety
///
/// `field` is a live `String`.
pub unsafe fn query_at(field: *const u8) -> Option<String> {
   // SAFETY: the caller's `String`, three words.
   let raw = unsafe { read_raw(field) };
   if raw.ptr.is_null() || raw.len > raw.cap || raw.len > MAX_QUERY {
      return None;
   }
   // SAFETY: a `String`'s first `len` bytes are initialized and live with it.
   let bytes = unsafe { std::slice::from_raw_parts(raw.ptr, raw.len) };
   let text = std::str::from_utf8(bytes).ok()?;
   let text = text.strip_prefix(':').unwrap_or(text);
   (!text.is_empty()).then(|| text.to_lowercase())
}

/// Validated Strings only; unrecognized serialized insert formats remain untouched.
unsafe fn item_text(found: &Layout, item: *const u8) -> Option<String> {
   // SAFETY: the locator verified this owned String field in a live item.
   let raw = unsafe { read_raw(item.add(found.insert)) };
   if raw.len > raw.cap || raw.len > 2048 || raw.ptr.is_null() { return None }
   // SAFETY: these are the String's initialized bytes, including the empty dangling case.
   std::str::from_utf8(unsafe { std::slice::from_raw_parts(raw.ptr, raw.len) }).ok().map(str::to_owned)
}

pub unsafe fn transform(found: &Layout, vec: *mut u8, query: &str, rows: &[Row], filters: &[Vec<u64>], alloc: HostAllocFn, dealloc: HostDeallocFn) {
   // SAFETY: caller provides the builder's live Vec header.
   let raw = unsafe { read_raw(vec) };
   if raw.len > raw.cap || raw.cap > MAX_ITEMS || (raw.cap > 0 && (raw.ptr.is_null() || !raw.ptr.addr().is_multiple_of(ITEM_ALIGN))) { return }
   let native: Option<Vec<_>> = (0..raw.len).map(|i| unsafe { item_text(found, raw.ptr.add(i * found.item_size)) }).collect();
   let Some(native) = native else { return };
   let aliases: Vec<_> = rows.iter().map(|row| (row.key.clone(), row.insert.clone())).collect();
   let plan = policy::plan(query, &aliases, &native, filters, MAX_ROWS);
   let added: Vec<_> = plan.iter().filter_map(|pick| match pick { policy::Pick::Alias(i) => Some(rows[*i].clone()), _ => None }).collect();
   // SAFETY: appends fully initialized owned items, publishing each success independently.
   unsafe { push(found, vec, &added, alloc, dealloc) };
   let after = unsafe { read_raw(vec) };
   if after.len == 0 { return }
   let mut next = raw.len;
   let order: Vec<_> = plan.iter().filter_map(|pick| match pick {
      policy::Pick::Native(i) => Some(*i),
      policy::Pick::Alias(_) => { let i = next; next += 1; (i < after.len).then_some(i) },
   }).collect();
   // Allocate all scratch space before moving ownership; u64 keeps native fields aligned.
   let bytes = after.len * found.item_size;
   let mut scratch = vec![std::mem::MaybeUninit::<u64>::uninit(); bytes.div_ceil(8)];
   let mut kept = vec![false; after.len];
   for &i in &order { kept[i] = true; }
   let scratch = scratch.as_mut_ptr().cast::<u8>();
   // SAFETY: each item moves exactly once; stale copies outside len never own their fields.
   unsafe {
      std::ptr::copy_nonoverlapping(after.ptr, scratch, bytes);
      vec.add(16).cast::<usize>().write_unaligned(0);
      for (at, &i) in order.iter().enumerate() {
         std::ptr::copy_nonoverlapping(scratch.add(i * found.item_size), after.ptr.add(at * found.item_size), found.item_size);
         vec.add(16).cast::<usize>().write_unaligned(at + 1);
      }
      let drop_item: unsafe extern "C" fn(*mut u8) = std::mem::transmute(found.drop_item);
      for (i, kept) in kept.into_iter().enumerate() {
         if !kept { drop_item(scratch.add(i * found.item_size)); }
      }
   }
}

/// Pushes a mention item per row onto the items `Vec` at `vec`, growing it
/// through Discord's allocator.
///
/// # Safety
///
/// `vec` is a live `Vec` of `found.item_size`-byte items Discord allocated,
/// which no other thread touches.
unsafe fn push(
   found: &Layout,
   vec: *mut u8,
   rows: &[Row],
   alloc: HostAllocFn,
   dealloc: HostDeallocFn,
) {
   let size = found.item_size;
   // SAFETY: the caller's `Vec`, three words.
   let raw = unsafe { read_raw(vec) };
   let (cap, data, len) = (raw.cap, raw.ptr, raw.len);
   if len > cap
      || cap > MAX_ITEMS
      || (cap > 0 && (data.is_null() || !data.addr().is_multiple_of(ITEM_ALIGN)))
   {
      return;
   }
   let total = len + rows.len();
   if total > MAX_ITEMS {
      return;
   }
   let data = if cap >= total {
      data
   } else {
      // SAFETY: the original allocation and its initialized prefix belong to this
      // Vec.
      let Some(grown) = (unsafe { grow(data, cap, len, total, size, alloc, dealloc) }) else {
         return;
      };
      // SAFETY: the header is exclusively borrowed. The new buffer owns its old
      // prefix.
      unsafe {
         vec.cast::<Raw>().write_unaligned(Raw {
            cap: total,
            ptr: grown,
            len,
         });
      }
      grown
   };
   for (index, row) in rows.iter().enumerate() {
      let Some(label) = host_string(&row.name, alloc) else {
         break;
      };
      let Some(insert) = host_string(&row.insert, alloc) else {
         // SAFETY: label has not moved into an item yet.
         unsafe { free_string(label, dealloc) };
         break;
      };
      // SAFETY: the locator reads every owned field off the item's drop glue,
      // and the stride off the builder. Zero leaves the id, color, flags and
      // kind as plain values the drop never frees. Each nullable String and the
      // optional server avatar have a verified absent niche. Publish length
      // only after both owned Strings and every niche are initialized.
      unsafe {
         let next = data.add((len + index) * size);
         next.write_bytes(0, size);
         for &offset in &found.absent {
            next.add(offset).cast::<u64>().write_unaligned(u64::MAX);
         }
         next.add(found.label).cast::<Raw>().write_unaligned(label);
         next.add(found.insert).cast::<Raw>().write_unaligned(insert);
         vec.add(16).cast::<usize>().write_unaligned(len + index + 1);
      }
   }
}

/// A buffer of `total` items holding the first `len` of `data`, which it
/// frees.
///
/// # Safety
///
/// `data` holds `cap` items of `size` bytes from Discord's allocator, `len`
/// of them initialized.
unsafe fn grow(
   data: *mut u8,
   cap: usize,
   len: usize,
   total: usize,
   size: usize,
   alloc: HostAllocFn,
   dealloc: HostDeallocFn,
) -> Option<*mut u8> {
   let bytes = total.checked_mul(size)?;
   // SAFETY: Discord's `__rust_alloc`, which returns null when it fails.
   let grown = unsafe { alloc(bytes, ITEM_ALIGN) };
   if grown.is_null() {
      return None;
   }
   if cap > 0 {
      // SAFETY: the old buffer's `len` items move to the new one, which no
      // longer overlaps it, and the old one goes back with its own layout.
      unsafe {
         std::ptr::copy_nonoverlapping(data, grown, len * size);
         dealloc(data, cap * size, ITEM_ALIGN);
      }
   }
   Some(grown)
}

/// `text` copied to Discord's heap.
fn host_string(text: &str, alloc: HostAllocFn) -> Option<Raw> {
   if text.is_empty() {
      return Some(Raw {
         cap: 0,
         ptr: std::ptr::NonNull::<u8>::dangling().as_ptr(),
         len: 0,
      });
   }
   // SAFETY: Discord's `__rust_alloc`, which returns null when it fails.
   let ptr = unsafe { alloc(text.len(), 1) };
   if ptr.is_null() {
      return None;
   }
   // SAFETY: `ptr` holds `text.len()` fresh bytes.
   unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len()) };
   Some(Raw {
      cap: text.len(),
      ptr,
      len: text.len(),
   })
}

/// # Safety
///
/// `raw` came from [`host_string`] and nothing else holds it.
unsafe fn free_string(raw: Raw, dealloc: HostDeallocFn) {
   if raw.cap > 0 {
      // SAFETY: allocated by Discord's allocator with this size and align.
      unsafe { dealloc(raw.ptr, raw.cap, 1) };
   }
}

/// # Safety
///
/// `field` points at three readable words.
const unsafe fn read_raw(field: *const u8) -> Raw {
   // SAFETY: the live String or Vec has the three-word host layout.
   unsafe { field.cast::<Raw>().read_unaligned() }
}

#[cfg(test)]
mod tests {
   use super::*;
   use std::sync::atomic::Ordering;
   use std::{alloc::{Layout as AllocLayout, alloc, dealloc}, sync::atomic::AtomicUsize};
   static DROPS: AtomicUsize = AtomicUsize::new(0);
   unsafe extern "C" fn allocate(size: usize, align: usize) -> *mut u8 { unsafe { alloc(AllocLayout::from_size_align(size, align).unwrap()) } }
   unsafe extern "C" fn release(ptr: *mut u8, size: usize, align: usize) { unsafe { dealloc(ptr, AllocLayout::from_size_align(size, align).unwrap()) } }
   unsafe extern "C" fn drop_item(item: *mut u8) {
      unsafe { free_string(read_raw(item), release); free_string(read_raw(item.add(24)), release); }
      DROPS.fetch_add(1, Ordering::SeqCst);
   }
   #[test]
   fn native_items_are_moved_or_dropped_once() {
      let found = Layout { drop_item: drop_item as *const () as usize, item_size: 48, label: 0, insert: 24, absent: vec![] };
      let mut vec = Raw { cap: 0, ptr: std::ptr::NonNull::<u8>::dangling().as_ptr(), len: 0 };
      let raw = (&raw mut vec).cast::<u8>();
      let row = |name: &str, insert: &str| Row { key: name.to_lowercase(), name: name.into(), insert: insert.into() };
      unsafe {
         push(&found, raw, &[row("native", "🌟"), row("custom", "<:party:42>"), row("foreign", "<a:foreign:43>")], allocate, release);
         let before = DROPS.load(Ordering::SeqCst);
         transform(&found, raw, "par", &[row("party", "<:renamed:42>"), row("parrot", "🦜")], &[vec![42]], allocate, release);
         assert_eq!(vec.len, 3);
         assert_eq!(item_text(&found, vec.ptr).as_deref(), Some("<:party:42>"));
         assert_eq!(item_text(&found, vec.ptr.add(48)).as_deref(), Some("🦜"));
         assert_eq!(DROPS.load(Ordering::SeqCst) - before, 1);
         // With no registrations, the next native build is untouched by the inactive detour.
         for i in 0..vec.len { drop_item(vec.ptr.add(i * 48)); }
         release(vec.ptr, vec.cap * 48, 8);
         assert_eq!(DROPS.load(Ordering::SeqCst) - before, 4);
      }
   }
   #[test]
   fn invalid_headers_are_left_untouched() {
      let found = Layout { drop_item: 0, item_size: 48, label: 0, insert: 24, absent: vec![] };
      let mut bad = Raw { cap: 1, ptr: std::ptr::NonNull::<u8>::dangling().as_ptr(), len: 2 };
      // This must return before accessing any item or calling the unprovided destructor.
      unsafe { transform(&found, (&raw mut bad).cast(), "x", &[], &[vec![]], allocate, release); }
      assert_eq!((bad.cap, bad.len), (1, 2));
      let empty = Raw { cap: 0, ptr: std::ptr::NonNull::<u8>::dangling().as_ptr(), len: 0 };
      assert!(unsafe { query_at((&raw const empty).cast()) }.is_none());
   }

}
