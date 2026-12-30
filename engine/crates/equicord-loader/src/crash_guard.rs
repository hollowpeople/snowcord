//! Keeps Phoenix usable when a plugin or the loader itself makes it close: notes where it happened, and after two
//! launches in a row that closed right away, goes back to the plugins of the last launch that kept running.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};

use crate::api::settings_model;

/// Running this long makes a launch a good one.
const SETTLED: Duration = Duration::from_secs(60);
const MOST_FAILED: u64 = 2;

type Flags = BTreeMap<String, bool>;

fn path() -> PathBuf {
    crate::home().join("startup.json")
}

fn read() -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path()).ok()?).ok()
}

fn write(failed: u64, good: Option<&Flags>) {
    let staged = path().with_extension("json.new");
    let text = json!({ "failed": failed, "good": good }).to_string();
    let saved = std::fs::create_dir_all(crate::home())
        .and_then(|()| std::fs::write(&staged, text))
        .and_then(|()| std::fs::rename(&staged, path()));
    if let Err(error) = saved {
        crate::log(&format!("startup guard: could not save its file: {error}"));
    }
}

/// What the user chose for each plugin. A plugin without a choice follows its default.
fn flags() -> Flags {
    settings_model::with_read(|values| {
        values
            .iter()
            .filter(|(key, _)| key.starts_with("plugins.") && key.ends_with(".enabled"))
            .filter_map(|(key, value)| Some((key.clone(), value.as_bool()?)))
            .collect()
    })
}

/// The choices to change so that only plugins of `good` run.
fn changes(now: &Flags, good: &Flags) -> Vec<(String, Option<bool>)> {
    now.iter()
        .filter(|&(key, &on)| on && good.get(key) != Some(&true))
        .map(|(key, _)| (key.clone(), good.get(key).copied()))
        .collect()
}

/// Launches that closed early before this file existed: Phoenix leaves an empty `native-<pid>-<ms>` for each.
fn recent_crashes(folder: Option<PathBuf>) -> u64 {
    let day = Duration::from_secs(24 * 60 * 60);
    folder
        .and_then(|folder| std::fs::read_dir(folder).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("native-"))
        .filter(|entry| {
            let modified = entry.metadata().and_then(|metadata| metadata.modified());
            modified.is_ok_and(|at| at.elapsed().is_ok_and(|age| age < day))
        })
        .count() as u64
}

fn crash_folder() -> Option<PathBuf> {
    let data = match std::env::var_os("LIBDISCORD_DATA_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("DiscordPhoenix"),
    };
    Some(data.join("crashes"))
}

/// Runs before anything asks whether a plugin is on. Gives what to log and what to tell the user.
fn begin() -> Option<(String, String)> {
    let saved = read();
    let good: Option<Flags> = saved
        .as_ref()
        .and_then(|saved| serde_json::from_value(saved["good"].clone()).ok());
    let failed = match &saved {
        Some(saved) => saved["failed"].as_u64().unwrap_or(0),
        None => recent_crashes(crash_folder()),
    };
    if failed < MOST_FAILED {
        write(failed + 1, good.as_ref());
        return None;
    }
    write(1, good.as_ref());
    let changes = changes(&flags(), &good.unwrap_or_default());
    if changes.is_empty() {
        return Some((format!("startup guard: {failed} failed launches, no plugin to turn off"), String::new()));
    }
    let settings = crate::home().join("settings").join("settings.json");
    let _ = std::fs::copy(&settings, settings.with_file_name("settings.before-crash.json"));
    for (key, value) in &changes {
        settings_model::write_quiet(key, value.map(Value::Bool));
    }
    Some((
        format!("startup guard: {failed} failed launches, turned off {} plugins", changes.len()),
        format!(
            "Discord kept closing, so Snowcord turned off {} plugins. Turn them back on a few at a time.",
            changes.len()
        ),
    ))
}

pub fn start() {
    record::install();
    let launched = begin();
    let flags = flags();
    std::thread::spawn(move || {
        if let Some((line, told)) = launched {
            crate::log(&line);
            if !told.is_empty() {
                crate::plugin_api::notifications::show(told);
            }
        }
        std::thread::sleep(SETTLED);
        write(0, Some(&flags));
    });
}

/// Phoenix closes the normal way, so this launch did not fail.
pub fn closed() {
    let Some(saved) = read() else { return };
    if saved["failed"].as_u64() != Some(0) {
        write(0, serde_json::from_value(saved["good"].clone()).ok().as_ref());
    }
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
mod record {
    pub fn install() {}
}

/// Writes where a crash happened to `crash.log`, next to `equicord.log`. Phoenix keeps no such record of its own.
#[cfg(all(windows, target_arch = "x86_64"))]
mod record {
    use std::ffi::c_void;
    use std::fs::File;
    use std::io::{Cursor, Write};
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[repr(C)]
    struct Record {
        code: u32,
        flags: u32,
        next: *mut Record,
        address: usize,
        count: u32,
        details: [usize; 15],
    }

    #[repr(C)]
    struct Pointers {
        record: *const Record,
        context: *mut c_void,
    }

    unsafe extern "system" {
        fn AddVectoredExceptionHandler(first: u32, handler: extern "system" fn(*const Pointers) -> i32) -> *mut c_void;
        fn RtlCaptureStackBackTrace(skip: u32, count: u32, frames: *mut usize, hash: *mut u32) -> u16;
        fn RtlPcToFileHeader(address: usize, base: *mut usize) -> usize;
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetCurrentThreadId() -> u32;
    }

    const ACCESS_VIOLATION: u32 = 0xc000_0005;
    const ILLEGAL_INSTRUCTION: u32 = 0xc000_001d;
    const DIVIDE_BY_ZERO: u32 = 0xc000_0094;
    const PRIVILEGED_INSTRUCTION: u32 = 0xc000_0096;
    const STACK_OVERFLOW: u32 = 0xc000_00fd;
    const MOST: usize = 12;

    static FILE: OnceLock<(File, usize, usize)> = OnceLock::new();
    static WRITTEN: AtomicUsize = AtomicUsize::new(0);
    static PANICS: AtomicUsize = AtomicUsize::new(0);

    fn place(out: &mut impl Write, address: usize, host: usize, own: usize) {
        let mut base = 0;
        // SAFETY: looks the address up in the loaded modules without reading it.
        unsafe { RtlPcToFileHeader(address, &mut base) };
        let name = match base {
            0 => return drop(write!(out, " {address:#x}")),
            base if base == host => "Discord",
            base if base == own => "Snowcord",
            _ => "other",
        };
        let _ = write!(out, " {name}+{:#x}", address - base);
    }

    // The heap or a lock may be what broke, so this only uses its own stack and a file that is already open.
    extern "system" fn on_exception(pointers: *const Pointers) -> i32 {
        // SAFETY: Windows passes a valid record for the length of the call.
        let record = unsafe { &*(*pointers).record };
        if !matches!(
            record.code,
            ACCESS_VIOLATION | ILLEGAL_INSTRUCTION | DIVIDE_BY_ZERO | PRIVILEGED_INSTRUCTION | STACK_OVERFLOW
        ) {
            return 0;
        }
        let Some((file, host, own)) = FILE.get() else { return 0 };
        if WRITTEN.fetch_add(1, Ordering::Relaxed) >= MOST {
            return 0;
        }
        let (host, own) = (*host, *own);
        let mut text = Cursor::new([0u8; 1536]);
        // SAFETY: only reads the thread's id.
        let thread = unsafe { GetCurrentThreadId() };
        let _ = write!(text, "pid {} thread {thread} code {:#x} at", std::process::id(), record.code);
        place(&mut text, record.address, host, own);
        for detail in record.details.iter().take((record.count as usize).min(2)) {
            let _ = write!(text, " ({detail:#x})");
        }
        // A full stack has no room left for the walk.
        if record.code != STACK_OVERFLOW {
            let mut frames = [0usize; 40];
            // SAFETY: fills at most the 40 frames there is room for.
            let count = unsafe { RtlCaptureStackBackTrace(1, 40, frames.as_mut_ptr(), std::ptr::null_mut()) };
            let _ = write!(text, " from");
            for &frame in &frames[..count as usize] {
                place(&mut text, frame, host, own);
            }
        }
        let used = (text.position() as usize).min(1535);
        let bytes = text.get_mut();
        bytes[used] = b'\n';
        let _ = (&*file).write_all(&bytes[..=used]);
        0
    }

    pub fn install() {
        let home = crate::home();
        let _ = std::fs::create_dir_all(&home);
        let path = home.join("crash.log");
        if std::fs::metadata(&path).is_ok_and(|file| file.len() > 1 << 18) {
            let _ = std::fs::remove_file(&path);
        }
        let Ok(file) = std::fs::OpenOptions::new().create(true).append(true).open(path) else {
            return;
        };
        let mut own = 0;
        // SAFETY: a null name is the program itself, and the lookup reads nothing.
        let host = unsafe {
            RtlPcToFileHeader(install as *const () as usize, &mut own);
            GetModuleHandleW(std::ptr::null()) as usize
        };
        if FILE.set((file, host, own)).is_err() {
            return;
        }
        // SAFETY: the handler lives as long as the process, which never unloads this library.
        unsafe { AddVectoredExceptionHandler(0, on_exception) };
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if PANICS.fetch_add(1, Ordering::Relaxed) < 40 {
                crate::log(&format!("error in Snowcord: {info}"));
            }
            before(info);
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::settings_model::tests::Home;

    fn flags_of(names: &[(&str, bool)]) -> Flags {
        names.iter().map(|&(name, on)| (format!("plugins.{name}.enabled"), on)).collect()
    }

    #[test]
    fn only_plugins_that_were_added_go_off() {
        let now = flags_of(&[("Old", true), ("New", true), ("Off", false), ("WasOff", true)]);
        let good = flags_of(&[("Old", true), ("WasOff", false)]);
        assert_eq!(
            changes(&now, &good),
            [
                ("plugins.New.enabled".to_owned(), None),
                ("plugins.WasOff.enabled".to_owned(), Some(false))
            ]
        );
    }

    #[test]
    fn two_failed_launches_bring_the_last_good_plugins_back() {
        let _home = Home::new("crash-guard");
        write(0, Some(&flags_of(&[("GuardOld", true)])));
        settings_model::write_quiet("plugins.GuardOld.enabled", Some(true.into()));
        settings_model::write_quiet("plugins.GuardNew.enabled", Some(true.into()));
        assert!(begin().is_none());
        // Closing normally starts the count again.
        closed();
        assert!(begin().is_none());
        assert!(begin().is_none());
        assert!(settings_model::get("plugins.GuardNew.enabled"));
        assert!(begin().is_some());
        assert!(settings_model::get("plugins.GuardOld.enabled"));
        assert!(!settings_model::get("plugins.GuardNew.enabled"));
        assert!(begin().is_none());
        settings_model::write_quiet("plugins.GuardOld.enabled", None);
    }

    #[test]
    fn crashes_from_before_the_guard_count() {
        let home = Home::new("crash-guard-first");
        let _ = &home;
        let folder = crate::home().join("crashes");
        std::fs::create_dir_all(&folder).unwrap();
        for name in ["native-1-2", "native-3-4", "feature-1"] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        assert_eq!(recent_crashes(Some(folder)), 2);
        assert_eq!(recent_crashes(None), 0);
    }
}
