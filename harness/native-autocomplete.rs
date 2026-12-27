//! Compile and test the real desktop autocomplete registration/detour module without APK signing.
//! These stand-ins never install a hook or touch Discord. Item ownership tests use real allocations.
#![allow(dead_code)]
extern crate self as phoenix_hook;
extern crate self as phoenix_runtime;
extern crate self as phoenix_sigs;
extern crate self as log;
#[macro_export] macro_rules! warn { ($($arg:tt)*) => { let _ = format_args!($($arg)*); } }
#[macro_export] macro_rules! info { ($($arg:tt)*) => { let _ = format_args!($($arg)*); } }
pub mod image { pub struct Image<'a>(pub std::marker::PhantomData<&'a ()>); }
#[derive(Debug)] pub enum UiRefusal { NotFoundInThisBuild, Failed }
pub struct Completion { pub name: String, pub insert: String }
pub struct WasmCompletions { pub id: u64, pub plugin: String, pub rows: Vec<Completion>, pub filter: Option<(Option<u64>, Vec<u64>)> }
pub mod locate {
 pub mod pending {
    pub struct PendingDelete { pub record: usize, pub remove: usize, pub replay: Replay }
    pub enum Replay { Shared, Copy(usize), Inline(Vec<ReplaySite>) }
    pub struct ReplaySite { pub stored: usize, pub cached: usize }
 }
 pub mod autocomplete {
    #[derive(Clone)] pub struct Autocomplete { pub build: usize, pub args: usize, pub drop_item: usize, pub state_size: usize, pub none: u32, pub trigger: usize, pub query: usize, pub items: usize, pub item_size: usize, pub label: usize, pub insert: usize, pub absent: Vec<usize> }
} }
pub mod located {
    pub struct LazyIndex<'a>(pub std::marker::PhantomData<&'a ()>);
    pub struct Locator;
    pub static AUTOCOMPLETE: Locator = Locator;
    impl Locator { pub fn get(&self, _: &LazyIndex<'_>) -> Result<crate::locate::autocomplete::Autocomplete, &'static str> { Err("isolated test has no binary") } }
}
pub const X86_CODE: bool = true;
pub unsafe fn hook<T>(_: &image::Image<'_>, _: usize, _: usize, _: &str) -> Option<T> { None }
pub mod discord {
    pub type HostAllocFn = unsafe extern "C" fn(usize, usize) -> *mut u8;
    pub type HostDeallocFn = unsafe extern "C" fn(*mut u8, usize, usize);
    pub fn host_allocator() -> (Option<HostAllocFn>, Option<HostDeallocFn>) { (None, None) }
}
pub mod composer { pub mod input {
    pub static CHANNEL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    pub fn tracks_channel() -> bool { true }
    pub fn drawn_channel() -> Option<u64> { Some(CHANNEL.load(std::sync::atomic::Ordering::Relaxed)) }
} }
#[path = "../client/crates/runtime-desktop/src/completions.rs"] mod completions;

// Pending replay tests exercise the real callbacks with no gateway or installed client.
pub mod gateway {
    pub fn check_optimistic_delete(_: u64, _: u64) -> bool { false }
}
#[path = "../client/crates/runtime/src/pending_delete.rs"] mod pending_delete;
