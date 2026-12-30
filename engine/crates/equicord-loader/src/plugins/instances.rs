//! MultiInstance's half of the system: more Discords next to this one, each with a data folder of its own. Phoenix takes
//! the folder from its environment, so an extra Discord never touches the accounts or files of the first.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{LazyLock, Mutex, MutexGuard};

use serde_json::{Value, json};

use super::illegalcord::spawn;

const NAME: &str = "SNOWCORD_INSTANCE";
const USER: &str = "user.json";

struct Instance {
    child: Child,
    mode: String,
    keeps: bool,
}

static OPEN: LazyLock<Mutex<HashMap<String, Instance>>> = LazyLock::new(Mutex::default);

fn open() -> MutexGuard<'static, HashMap<String, Instance>> {
    OPEN.lock().unwrap_or_else(|err| err.into_inner())
}

fn folder(home: &Path, id: &str) -> PathBuf {
    home.join("instances").join(id)
}

fn id(value: &Value) -> Result<String, String> {
    value
        .as_str()
        .filter(|id| (1..=32).contains(&id.len()))
        .filter(|id| id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')))
        .map(str::to_owned)
        .ok_or_else(|| "Invalid instance id.".into())
}

fn check() -> Result<(), String> {
    if std::env::var_os(NAME).is_some() {
        return Err("Open more instances from the first Discord.".into());
    }
    if crate::api::settings_model::get_or("plugins.MultiInstance.enabled", false) || cfg!(test) {
        Ok(())
    } else {
        Err("MultiInstance is off.".into())
    }
}

/// How the extra Discord is started. It gets a copy of the settings, so both can write theirs.
fn command(exe: &Path, folder: &Path, id: &str, slower: bool) -> Command {
    use std::os::windows::process::CommandExt;
    const BELOW_NORMAL: u32 = 0x4000;
    let mut command = Command::new(exe);
    command
        .arg("--multi-instance")
        .env("LIBDISCORD_DATA_DIR", folder.join("data"))
        .env("LIBDISCORD_ROAMING_DIR", folder.join("roaming"))
        .env("EQUICORD_HOME", folder.join("snowcord"))
        .env(NAME, id);
    if slower {
        command.creation_flags(BELOW_NORMAL);
    }
    command
}

fn prepare(home: &Path, folder: &Path) -> std::io::Result<()> {
    for name in ["data", "roaming", "snowcord/settings"] {
        std::fs::create_dir_all(folder.join(name))?;
    }
    let (from, to) = (home.join("settings"), folder.join("snowcord").join("settings"));
    for file in ["settings.json", "quickCss.css"] {
        if from.join(file).is_file() && !to.join(file).exists() {
            std::fs::copy(from.join(file), to.join(file))?;
        }
    }
    Ok(())
}

fn forget(folder: &Path) -> Result<(), String> {
    // A link would lead out of the folder.
    match std::fs::symlink_metadata(folder) {
        Ok(about) if about.is_dir() => std::fs::remove_dir_all(folder).map_err(|err| err.to_string()),
        Ok(_) => Err("The instance's folder is not a folder.".into()),
        Err(_) => Ok(()),
    }
}

fn sweep(open: &mut HashMap<String, Instance>) {
    open.retain(|id, instance| {
        let runs = matches!(instance.child.try_wait(), Ok(None));
        if !runs && !instance.keeps {
            let _ = forget(&folder(&crate::home(), id));
        }
        runs
    });
}

/// `openInstance(id, saveSession, slower, mode)`: starts it, or brings its window to the front.
fn open_instance(args: &Value) -> Result<Value, String> {
    check()?;
    let id = id(&args[0])?;
    let keeps = args[1].as_bool().unwrap_or(true);
    let slower = args[2].as_bool().unwrap_or(false);
    let mode = if args[3] == "grouped" { "grouped" } else { "detached" };
    let mut open = open();
    sweep(&mut open);
    if let Some(instance) = open.get(&id) {
        front(instance.child.id(), Ask::Show);
        return Ok(true.into());
    }
    let home = crate::home();
    let folder = folder(&home, &id);
    if !keeps {
        forget(&folder)?;
    }
    prepare(&home, &folder).map_err(|err| format!("The instance's folder could not be made: {err}"))?;
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let child = command(&exe, &folder, &id, slower).spawn().map_err(|err| format!("Discord could not be started: {err}"))?;
    if mode == "detached" {
        let (process, name) = (child.id(), format!("Snowcord.Instance.{id}"));
        // Its windows come up later, and it may open more than one.
        std::thread::spawn(move || {
            for _ in 0..120 {
                std::thread::sleep(std::time::Duration::from_millis(500));
                front(process, Ask::Own(&name));
            }
        });
    }
    open.insert(id, Instance { child, mode: mode.into(), keeps });
    Ok(true.into())
}

/// `openInstances()`: what runs, with the account each one says it has.
fn open_instances(_: &Value) -> Result<Value, String> {
    let mut open = open();
    sweep(&mut open);
    let home = crate::home();
    let list = open.iter().map(|(id, instance)| {
        let user = std::fs::read(folder(&home, id).join(USER)).ok();
        let user = user.and_then(|user| serde_json::from_slice::<Value>(&user).ok()).filter(Value::is_object);
        match user {
            Some(user) => json!({ "id": id, "mode": instance.mode, "user": user }),
            None => json!({ "id": id, "mode": instance.mode }),
        }
    });
    Ok(list.collect())
}

/// `closeInstance(id)`, or all of them without an id: asks the windows to close, and ends what is left after 5 seconds.
fn close_instance(args: &Value) -> Result<Value, String> {
    let wanted = if args[0].is_null() { None } else { Some(id(&args[0])?) };
    let mut closing: Vec<(String, Instance)> = Vec::new();
    {
        let mut open = open();
        let ids: Vec<String> = open.keys().filter(|id| wanted.as_ref().is_none_or(|wanted| wanted == *id)).cloned().collect();
        closing.extend(ids.into_iter().filter_map(|id| open.remove_entry(&id)));
    }
    spawn(move || {
        for (_, instance) in &closing {
            front(instance.child.id(), Ask::Close);
        }
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        for (id, mut instance) in closing {
            while matches!(instance.child.try_wait(), Ok(None)) && std::time::Instant::now() < end {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            // Closing the window may only send it to the tray.
            if matches!(instance.child.try_wait(), Ok(None)) {
                instance.child.kill().map_err(|err| err.to_string())?;
                let _ = instance.child.wait();
            }
            if !instance.keeps {
                let _ = forget(&folder(&crate::home(), &id));
            }
        }
        Ok(true.into())
    })
}

/// `clearInstance(id)`: deletes the folder of an instance that is closed.
fn clear_instance(args: &Value) -> Result<Value, String> {
    check()?;
    let id = id(&args[0])?;
    let mut open = open();
    sweep(&mut open);
    if open.contains_key(&id) {
        return Err("Close this instance before clearing its saved session.".into());
    }
    forget(&folder(&crate::home(), &id))?;
    Ok(true.into())
}

/// `reportInstanceUser(user)`: an extra Discord tells the first who is signed in: id, names and picture.
fn report_user(args: &Value) -> Result<Value, String> {
    let Some(name) = std::env::var_os(NAME) else {
        return Ok(false.into());
    };
    id(&json!(name.to_string_lossy()))?;
    let home = crate::home();
    let file = home.parent().ok_or("The instance has no folder")?.join(USER);
    if args[0].is_null() {
        let _ = std::fs::remove_file(file);
        return Ok(true.into());
    }
    let user: serde_json::Map<String, Value> = ["id", "username", "globalName", "avatarUrl"]
        .into_iter()
        .filter_map(|key| Some((key.to_owned(), args[0][key].as_str().filter(|text| text.len() <= 512)?.into())))
        .collect();
    std::fs::write(file, Value::Object(user).to_string()).map_err(|err| err.to_string())?;
    Ok(true.into())
}

#[derive(Clone, Copy)]
enum Ask<'a> {
    Show,
    Close,
    /// A taskbar button of its own, instead of one with every other Discord.
    Own(&'a str),
}

mod taskbar {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(PartialEq)]
    struct Guid(u32, u16, u16, [u8; 8]);
    #[repr(C)]
    struct Key(Guid, u32);
    /// A PROPVARIANT holding a string.
    #[repr(C)]
    struct Text {
        kind: u16,
        reserved: [u16; 3],
        text: *const u16,
        rest: usize,
    }
    type Method = unsafe extern "system" fn();
    /// IPropertyStore: IUnknown's three, GetCount, GetAt, GetValue, SetValue, Commit
    #[repr(C)]
    struct Store(*const [Method; 8]);

    static STORE: Guid = Guid(0x886d_8eeb, 0x8cf2, 0x4446, [0x8d, 0x02, 0xcd, 0xba, 0x1d, 0xbd, 0xcf, 0x99]);
    /// PKEY_AppUserModel_ID
    static ID: Key = Key(Guid(0x9f4c_2855, 0x9f79, 0x4b39, [0xa8, 0xd0, 0xe1, 0xd4, 0x2d, 0xe1, 0xd5, 0xf3]), 5);
    const STRING: u16 = 31;

    #[allow(clashing_extern_declarations)]
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetPropertyStoreForWindow(window: *mut c_void, wanted: *const Guid, store: *mut *mut Store) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, how: u32) -> i32;
        fn PropVariantClear(value: *mut Text) -> i32;
    }

    /// Runs `with` on the window's properties.
    fn store<T>(window: *mut c_void, with: impl FnOnce(*mut Store, &[Method; 8]) -> T) -> Option<T> {
        let mut store: *mut Store = std::ptr::null_mut();
        // SAFETY: Windows fills `store`, which is released below, and its methods are the ones named above.
        unsafe {
            CoInitializeEx(std::ptr::null_mut(), 0);
            if SHGetPropertyStoreForWindow(window, &raw const STORE, &raw mut store) < 0 || store.is_null() {
                return None;
            }
            let methods = &*(*store).0;
            let result = with(store, methods);
            let release: unsafe extern "system" fn(*mut Store) -> u32 = std::mem::transmute(methods[2]);
            release(store);
            Some(result)
        }
    }

    pub fn name(window: *mut c_void) -> Option<String> {
        store(window, |store, methods| {
            let mut value = Text { kind: 0, reserved: [0; 3], text: std::ptr::null(), rest: 0 };
            // SAFETY: GetValue fills a PROPVARIANT, which is cleared after its string was read up to its zero.
            unsafe {
                let get: unsafe extern "system" fn(*mut Store, *const Key, *mut Text) -> i32 = std::mem::transmute(methods[5]);
                if get(store, &raw const ID, &raw mut value) < 0 {
                    return None;
                }
                let text = (value.kind == STRING && !value.text.is_null()).then(|| {
                    let length = (0..).take_while(|&at| *value.text.add(at) != 0).count();
                    String::from_utf16_lossy(std::slice::from_raw_parts(value.text, length))
                });
                PropVariantClear(&raw mut value);
                text
            }
        })?
    }

    pub fn rename(window: *mut c_void, name: &str) -> bool {
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        store(window, |store, methods| {
            let value = Text { kind: STRING, reserved: [0; 3], text: wide.as_ptr(), rest: 0 };
            // SAFETY: SetValue copies the string, which lives until the end of this function.
            unsafe {
                let set: unsafe extern "system" fn(*mut Store, *const Key, *const Text) -> i32 = std::mem::transmute(methods[6]);
                let commit: unsafe extern "system" fn(*mut Store) -> i32 = std::mem::transmute(methods[7]);
                set(store, &raw const ID, &raw const value) >= 0 && commit(store) >= 0
            }
        })
        .unwrap_or(false)
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(each: extern "system" fn(*mut c_void, isize) -> i32, data: isize) -> i32;
    fn GetWindowThreadProcessId(window: *mut c_void, process: *mut u32) -> u32;
    fn IsWindowVisible(window: *mut c_void) -> i32;
    fn ShowWindow(window: *mut c_void, how: i32) -> i32;
    fn SetForegroundWindow(window: *mut c_void) -> i32;
    fn PostMessageW(window: *mut c_void, message: u32, first: usize, second: isize) -> i32;
}

/// Does something with the windows of a process this one started.
fn front(process: u32, ask: Ask<'_>) {
    extern "system" fn each(window: *mut c_void, data: isize) -> i32 {
        const RESTORE: i32 = 9;
        const CLOSE: u32 = 0x10;
        // SAFETY: `data` is the pair below, which outlives the call.
        let (process, ask) = unsafe { *(data as *const (u32, Ask<'_>)) };
        let mut owner = 0;
        // SAFETY: Windows gives a window that exists.
        unsafe {
            GetWindowThreadProcessId(window, &mut owner);
            if owner == process && IsWindowVisible(window) != 0 {
                match ask {
                    Ask::Show => {
                        ShowWindow(window, RESTORE);
                        SetForegroundWindow(window);
                    }
                    Ask::Close => {
                        PostMessageW(window, CLOSE, 0, 0);
                    }
                    Ask::Own(name) => {
                        if taskbar::name(window).as_deref() != Some(name) {
                            taskbar::rename(window, name);
                        }
                    }
                }
            }
        }
        1
    }
    let data = (process, ask);
    // SAFETY: the callback only runs during the call.
    unsafe { EnumWindows(each, (&raw const data) as isize) };
}

pub fn register() {
    use super::natives::register;

    register("openInstance", open_instance);
    register("openInstances", open_instances);
    register("closeInstance", close_instance);
    register("clearInstance", clear_instance);
    register("reportInstanceUser", report_user);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instance_has_its_own_folders() {
        let home = std::env::temp_dir().join(format!("snowcord-instances-{}", std::process::id()));
        std::fs::create_dir_all(home.join("settings")).unwrap();
        std::fs::write(home.join("settings/settings.json"), "{}").unwrap();
        let folder = folder(&home, "second");
        prepare(&home, &folder).unwrap();
        assert!(folder.join("snowcord/settings/settings.json").is_file());
        // Built, not started.
        let command = command(Path::new("Discord.exe"), &folder, "second", true);
        let envs: HashMap<_, _> = command.get_envs().collect();
        for key in ["LIBDISCORD_DATA_DIR", "LIBDISCORD_ROAMING_DIR", "EQUICORD_HOME"] {
            assert!(Path::new(envs[std::ffi::OsStr::new(key)].unwrap()).starts_with(&folder));
        }
        forget(&folder).unwrap();
        assert!(!folder.exists() && home.join("settings/settings.json").is_file());
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_window_gets_its_own_taskbar_name() {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn CreateWindowExW(
                ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, width: i32, height: i32,
                parent: *mut c_void, menu: *mut c_void, module: *mut c_void, data: *mut c_void,
            ) -> *mut c_void;
            fn DestroyWindow(window: *mut c_void) -> i32;
        }
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let null = std::ptr::null_mut();
        // SAFETY: a window that is never shown, of a class every process has.
        let window = unsafe { CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 1, 1, null, null, null, null) };
        assert!(!window.is_null());
        assert!(taskbar::rename(window, "Snowcord.Instance.test"));
        assert_eq!(taskbar::name(window).as_deref(), Some("Snowcord.Instance.test"));
        // SAFETY: made above on this thread.
        unsafe { DestroyWindow(window) };
    }

    #[test]
    fn ids_stay_inside_the_folder() {
        for bad in ["", "..", "a/b", r"a\b", "a.b", "C:", "Upper"] {
            assert!(id(&json!(bad)).is_err(), "{bad}");
        }
        assert_eq!(id(&json!("alt-2_x")).unwrap(), "alt-2_x");
    }
}
