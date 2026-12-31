//! What a plugin's settings page last drew. Phoenix draws the page again on every scroll step and hover, and each draw
//! waited for the plugin thread. The page can only differ once the plugin has run, a setting changed, or time went by.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::Value;

/// For what a page reads from Discord by itself, such as who is online.
const FRESH: Duration = Duration::from_millis(250);

#[derive(Default)]
struct Page {
    version: u64,
    parts: HashMap<Option<String>, Part>,
}

struct Part {
    version: u64,
    settings: u64,
    at: Instant,
    drawn: Option<Arc<Value>>,
}

static PAGES: Mutex<Option<HashMap<String, Page>>> = Mutex::new(None);
static ANY: AtomicBool = AtomicBool::new(false);
static SETTINGS: AtomicU64 = AtomicU64::new(0);

fn pages() -> MutexGuard<'static, Option<HashMap<String, Page>>> {
    PAGES.lock().unwrap_or_else(|err| err.into_inner())
}

/// The plugin ran, so what it draws may differ.
pub(super) fn changed(plugin: &str) {
    if ANY.load(Ordering::Acquire)
        && let Some(page) = pages().as_mut().and_then(|pages| pages.get_mut(plugin))
    {
        page.version += 1;
        page.parts.clear();
    }
}

pub(crate) fn setting_changed() {
    SETTINGS.fetch_add(1, Ordering::AcqRel);
}

/// `ask` gives None when the plugin thread was busy, which the next draw tries again.
pub(super) fn read(plugin: &str, key: Option<&str>, ask: impl FnOnce() -> Option<Option<Value>>) -> Option<Arc<Value>> {
    ANY.store(true, Ordering::Release);
    let key = key.map(str::to_owned);
    let settings = SETTINGS.load(Ordering::Acquire);
    let version = {
        let mut pages = pages();
        let page = pages.get_or_insert_default().entry(plugin.to_owned()).or_default();
        if let Some(part) = page.parts.get(&key).filter(|part| part.version == page.version && part.settings == settings && part.at.elapsed() < FRESH) {
            return part.drawn.clone();
        }
        page.version
    };
    let at = Instant::now();
    let drawn = ask()?.map(Arc::new);
    if let Some(page) = pages().as_mut().and_then(|pages| pages.get_mut(plugin)) {
        page.parts.insert(key, Part { version, settings, at, drawn: drawn.clone() });
    }
    drawn
}

#[test]
fn a_page_is_asked_for_again_only_after_a_change() {
    let asked = std::cell::Cell::new(0);
    let draw = |key| {
        read("UiCacheTest", key, || {
            asked.set(asked.get() + 1);
            Some(Some(Value::from(asked.get())))
        })
    };
    assert_eq!(*draw(Some("")).unwrap(), 1);
    assert_eq!(*draw(Some("")).unwrap(), 1);
    assert_eq!(*draw(None).unwrap(), 2);
    changed("AnotherPlugin");
    assert_eq!(*draw(Some("")).unwrap(), 1);
    changed("UiCacheTest");
    assert_eq!(*draw(Some("")).unwrap(), 3);
    setting_changed();
    assert_eq!(*draw(Some("")).unwrap(), 4);
    std::thread::sleep(FRESH);
    assert_eq!(*draw(Some("")).unwrap(), 5);
}
