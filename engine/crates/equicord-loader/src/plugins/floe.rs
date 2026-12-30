//! FloeP2PService's half of the system: starts the Floe program for a transfer, reads what it prints, and installs it.
//! Only Floe can be started, only with paths the user picked in a dialog of this module. The original also ran an install
//! script from the web unchecked when everything else failed, and took a release without a checksum. Neither happens here.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsString, c_void};
use std::io::Read;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::illegalcord::spawn;

type Result<T> = std::result::Result<T, String>;

const NO_WINDOW: u32 = 0x0800_0000;
const MOST_OUTPUT: usize = 64 * 1024;
const MOST_SESSIONS: usize = 16;
const LIMIT: Duration = Duration::from_secs(10 * 60);
const LATEST: &str = "https://api.github.com/repos/jannskiee/floe/releases/latest";
const DOWNLOAD: &str = "https://github.com/jannskiee/floe/releases/download";
const PROGRAM: &str = "floe.exe";

struct Session {
    child: Child,
    output: Arc<Mutex<String>>,
}

static SESSIONS: LazyLock<Mutex<HashMap<u64, Session>>> = LazyLock::new(Mutex::default);
static PICKED: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);

fn locked<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

fn check() -> Result<()> {
    if crate::api::settings_model::get_or("plugins.FloeP2PService.enabled", false) || cfg!(test) {
        Ok(())
    } else {
        Err("FloeP2PService is off.".into())
    }
}

// ---- The program

fn under(variable: &str, rest: &str) -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os(variable)?).join(rest))
}

fn installed() -> Option<PathBuf> {
    under("LOCALAPPDATA", r"Programs\floe").map(|folder| folder.join(PROGRAM))
}

fn program() -> Result<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let named = std::env::split_paths(&path).filter(|folder| folder.is_absolute()).map(|folder| folder.join(PROGRAM));
    [installed(), under("LOCALAPPDATA", r"Microsoft\WinGet\Links\floe.exe")]
        .into_iter()
        .flatten()
        .chain(named)
        .find(|path| path.is_file())
        .ok_or_else(|| "Floe was not found. Install Floe first.".into())
}

fn start(program: &Path, args: &[OsString]) -> Result<(Child, Arc<Mutex<String>>)> {
    let mut child = Command::new(program)
        .args(args)
        .creation_flags(NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Could not start the command.")?;
    let output = Arc::new(Mutex::new(String::new()));
    let pipes: [Option<Box<dyn Read + Send>>; 2] =
        [child.stdout.take().map(|pipe| Box::new(pipe) as _), child.stderr.take().map(|pipe| Box::new(pipe) as _)];
    for mut pipe in pipes.into_iter().flatten() {
        let output = output.clone();
        std::thread::spawn(move || {
            let mut part = [0; 4096];
            while let Ok(read @ 1..) = pipe.read(&mut part) {
                add(&mut locked(&output), &String::from_utf8_lossy(&part[..read]));
            }
        });
    }
    Ok((child, output))
}

/// Keeps the end of what a program printed.
fn add(output: &mut String, text: &str) {
    output.push_str(text);
    if output.len() > MOST_OUTPUT {
        let mut from = output.len() - MOST_OUTPUT;
        while !output.is_char_boundary(from) {
            from += 1;
        }
        output.drain(..from);
    }
}

/// Runs a program to its end.
fn run(program: &Path, args: &[&str]) -> Result<(Option<i32>, String)> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let (mut child, output) = start(program, &args)?;
    let end = Instant::now() + LIMIT;
    let code = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                add(&mut locked(&output), "\nCommand timed out.");
                break None;
            }
        }
    };
    // The pipes are read by their own threads, which end a moment after the program.
    let end = Instant::now() + Duration::from_secs(1);
    while Arc::strong_count(&output) > 1 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
    }
    let text = locked(&output).trim().to_owned();
    Ok((code, text))
}

fn answer((code, output): (Option<i32>, String)) -> Value {
    json!({ "code": code, "output": output })
}

// ---- Sessions

/// A code or link as Floe takes it. One that starts with a dash would be an option.
fn locator(value: &Value) -> Result<String> {
    value
        .as_str()
        .map(str::trim)
        .filter(|text| (1..=2048).contains(&text.len()) && !text.starts_with('-') && !text.contains(char::is_control))
        .map(str::to_owned)
        .ok_or_else(|| "Enter a valid Floe code or link.".into())
}

fn was_picked(value: &Value) -> Result<PathBuf> {
    let path = PathBuf::from(value.as_str().unwrap_or_default());
    if path.is_absolute() && locked(&PICKED).contains(&path) { Ok(path) } else { Err("Choose the files or folder again.".into()) }
}

fn arguments(args: &Value) -> Result<Vec<OsString>> {
    match args[0].as_str() {
        Some("send") => {
            let paths = args[1].as_array().filter(|paths| !paths.is_empty()).ok_or("Choose what to send.")?;
            let paths = paths.iter().map(was_picked).collect::<Result<Vec<_>>>()?;
            Ok([OsString::from("send")].into_iter().chain(paths.into_iter().map(PathBuf::into_os_string)).collect())
        }
        Some("receive") => {
            let into = match args[2].as_str().filter(|path| !path.trim().is_empty()) {
                Some(_) => was_picked(&args[2])?,
                None => under("USERPROFILE", "Downloads").ok_or("Choose a valid download folder.")?,
            };
            if !into.is_dir() {
                return Err("Choose a valid download folder.".into());
            }
            Ok(vec!["receive".into(), locator(&args[1])?.into(), "-y".into(), "-o".into(), into.into_os_string()])
        }
        _ => Err("floeStart expects send or receive".into()),
    }
}

/// `floeStart("send", paths)` or `floeStart("receive", codeOrLink, folder)`: the session's id
fn floe_start(args: &Value) -> Result<Value> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    check()?;
    let arguments = arguments(args)?;
    let mut sessions = locked(&SESSIONS);
    if sessions.len() >= MOST_SESSIONS {
        sessions.retain(|_, session| matches!(session.child.try_wait(), Ok(None)));
    }
    if sessions.len() >= MOST_SESSIONS {
        return Err("Too many Floe sessions are running.".into());
    }
    let (child, output) = start(&program()?, &arguments)?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    sessions.insert(id, Session { child, output });
    Ok(id.into())
}

/// `floeOutput(id)`: what it printed so far, and how it ended once it has
fn floe_output(args: &Value) -> Result<Value> {
    let mut sessions = locked(&SESSIONS);
    let session = args[0].as_u64().and_then(|id| sessions.get_mut(&id)).ok_or("No such Floe session.")?;
    let ended = session.child.try_wait().map_err(|err| err.to_string())?;
    // Its last words may still be on their way.
    let done = ended.is_some() && Arc::strong_count(&session.output) == 1;
    let output = locked(&session.output).clone();
    Ok(json!({ "output": output, "done": done, "code": ended.and_then(|status| status.code()) }))
}

/// `floeStop(id)`
fn floe_stop(args: &Value) -> Result<Value> {
    let session = args[0].as_u64().and_then(|id| locked(&SESSIONS).remove(&id));
    Ok(session.is_some_and(|mut session| session.child.kill().is_ok() && session.child.wait().is_ok()).into())
}

/// `floeRun("version" | "check")`
fn floe_run(args: &Value) -> Result<Value> {
    check()?;
    let arguments: &[&str] = match args[0].as_str() {
        Some("version") => &["version"],
        Some("check") => &["update", "--check"],
        _ => return Err("floeRun expects version or check".into()),
    };
    spawn(move || Ok(answer(run(&program()?, arguments)?)))
}

// ---- Installing

fn download(url: &str, limit: u64) -> Result<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .https_only(true)
        .max_redirects(3)
        .user_agent("Snowcord")
        .build()
        .into();
    let mut response = agent.get(url).call().map_err(|err| format!("Download failed: {err}"))?;
    response.body_mut().with_config().limit(limit).read_to_vec().map_err(|err| format!("Download failed: {err}"))
}

fn version(release: &[u8]) -> Result<String> {
    let release: Value = serde_json::from_slice(release).map_err(|_| "Could not determine latest version.")?;
    let tag = release["tag_name"].as_str().unwrap_or_default();
    let tag = tag.strip_prefix('v').unwrap_or(tag);
    let numbers = tag.split(['-', '+']).next().unwrap_or_default();
    let fits = numbers.split('.').count() == 3 && numbers.split('.').all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    let plain = tag.len() < 64 && tag.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'));
    if fits && plain { Ok(tag.to_owned()) } else { Err("Could not determine latest version.".into()) }
}

fn verify(archive: &[u8], name: &str, checksums: &str) -> Result<()> {
    let wanted = checksums
        .lines()
        .filter_map(|line| line.trim().split_once(char::is_whitespace))
        .find(|(_, file)| file.trim().trim_start_matches('*') == name)
        .ok_or("The release has no checksum for this file.")?
        .0;
    let real: String = Sha256::digest(archive).iter().map(|byte| format!("{byte:02x}")).collect();
    if real.eq_ignore_ascii_case(wanted) { Ok(()) } else { Err(format!("Checksum verification failed. Expected {wanted}, got {real}.")) }
}

/// One file out of a zip, by its name in any folder.
fn unzip(archive: &[u8], name: &str) -> Result<Vec<u8>> {
    const BROKEN: &str = "The archive is damaged.";
    const LARGEST: usize = 256 << 20;
    let short = |at: usize| Some(u16::from_le_bytes(archive.get(at..at + 2)?.try_into().ok()?) as usize);
    let long = |at: usize| Some(u32::from_le_bytes(archive.get(at..at + 4)?.try_into().ok()?) as usize);
    let find = || -> Option<Option<Vec<u8>>> {
        let end = (0..=archive.len().checked_sub(22)?).rev().take(66_000).find(|&at| archive[at..].starts_with(b"PK\x05\x06"))?;
        let (count, mut at) = (short(end + 10)?, long(end + 16)?);
        for _ in 0..count {
            if !archive.get(at..)?.starts_with(b"PK\x01\x02") {
                return None;
            }
            let (method, packed, size) = (short(at + 10)?, long(at + 20)?, long(at + 24)?);
            let (length, extra, comment, local) = (short(at + 28)?, short(at + 30)?, short(at + 32)?, long(at + 42)?);
            let path = String::from_utf8_lossy(archive.get(at + 46..at + 46 + length)?).into_owned();
            if path.rsplit(['/', '\\']).next() == Some(name) {
                if size > LARGEST || !archive.get(local..)?.starts_with(b"PK\x03\x04") {
                    return None;
                }
                let from = local + 30 + short(local + 26)? + short(local + 28)?;
                let data = archive.get(from..from.checked_add(packed)?)?;
                let data = match method {
                    0 => data.to_vec(),
                    8 => miniz_oxide::inflate::decompress_to_vec_with_limit(data, size).ok()?,
                    _ => return None,
                };
                return (data.len() == size).then_some(Some(data));
            }
            at += 46 + length + extra + comment;
        }
        Some(None)
    };
    find().ok_or(BROKEN)?.ok_or_else(|| format!("{name} not found in archive."))
}

fn from_github() -> Result<String> {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => return Err("Unsupported platform or architecture.".into()),
    };
    let target = installed().ok_or("Unsupported platform or architecture.")?;
    let version = version(&download(LATEST, 1 << 20)?)?;
    let name = format!("floe_{version}_windows_{arch}.zip");
    let archive = download(&format!("{DOWNLOAD}/v{version}/{name}"), 256 << 20)?;
    let checksums = download(&format!("{DOWNLOAD}/v{version}/checksums.txt"), 1 << 20)?;
    verify(&archive, &name, &String::from_utf8_lossy(&checksums))?;
    let program = unzip(&archive, PROGRAM)?;
    let folder = target.parent().ok_or("Unsupported platform or architecture.")?;
    std::fs::create_dir_all(folder).map_err(|err| err.to_string())?;
    let fresh = target.with_extension("new");
    std::fs::write(&fresh, program).map_err(|err| err.to_string())?;
    if let Err(err) = std::fs::rename(&fresh, &target) {
        let _ = std::fs::remove_file(&fresh);
        return Err(format!("{err} Is Floe still running?"));
    }
    Ok(format!("Installed floe v{version} to {}.", target.display()))
}

/// `floeInstall(updating)`: from Floe's own release, or with Winget when that fails
fn floe_install(args: &Value) -> Result<Value> {
    check()?;
    let verb = if args[0].as_bool().unwrap_or(false) { "upgrade" } else { "install" };
    spawn(move || {
        let failed = match from_github() {
            Ok(text) => return Ok(answer((Some(0), text))),
            Err(err) => format!("GitHub Releases failed.\n{err}"),
        };
        let Some(winget) = under("LOCALAPPDATA", r"Microsoft\WindowsApps\winget.exe") else {
            return Ok(answer((None, failed)));
        };
        let options = [verb, "--id", "jannskiee.floe", "--exact", "--accept-package-agreements", "--accept-source-agreements"];
        let (code, output) = run(&winget, &options).unwrap_or_else(|_| (None, "Winget was not found on this Windows install.".into()));
        let word = if code == Some(0) { "succeeded" } else { "failed" };
        Ok(answer((code, format!("{failed}\n\nWinget {word}.\n{output}"))))
    })
}

// ---- Dialogs

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const DIALOG: Guid = Guid(0xDC1C_5A9C, 0xE88A, 0x4DDE, [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7]);
const OPEN_DIALOG: Guid = Guid(0xD57C_7288, 0xD4AD, 0x4768, [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60]);

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, model: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(class: *const Guid, outer: *mut c_void, context: u32, id: *const Guid, out: *mut *mut c_void) -> i32;
    fn CoTaskMemFree(memory: *mut c_void);
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(window: *mut c_void, process: *mut u32) -> u32;
}

/// A COM object, let go at the end.
struct Object(*mut c_void);

impl Object {
    /// The function at `index` of its table.
    ///
    /// # Safety
    /// `F` must be that function's type.
    unsafe fn method<F: Copy>(&self, index: usize) -> F {
        unsafe { (*self.0.cast::<*const F>()).add(index).read() }
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: IUnknown::Release is the third function of every COM object.
        unsafe { self.method::<unsafe extern "system" fn(*mut c_void) -> u32>(2)(self.0) };
    }
}

/// Windows' own dialog, on a thread of its own. `None` when the user closes it.
fn pick(title: &str, folder: bool) -> Option<Vec<PathBuf>> {
    type Get = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let title: Vec<u16> = std::ffi::OsStr::new(title).encode_wide().chain([0]).collect();
    let options = if folder { 0x20 | 0x40 | 0x800 } else { 0x40 | 0x200 | 0x800 | 0x1000 };
    let show = || {
        let mut raw = std::ptr::null_mut();
        // SAFETY: the indexes and types are those of IFileOpenDialog, IShellItemArray and IShellItem in ShObjIdl_core.h.
        unsafe {
            if CoCreateInstance(&DIALOG, std::ptr::null_mut(), 1, &OPEN_DIALOG, &mut raw) < 0 || raw.is_null() {
                return None;
            }
            let dialog = Object(raw);
            dialog.method::<unsafe extern "system" fn(*mut c_void, u32) -> i32>(9)(dialog.0, options);
            dialog.method::<unsafe extern "system" fn(*mut c_void, *const u16) -> i32>(17)(dialog.0, title.as_ptr());
            let (mut owner, mut process) = (GetForegroundWindow(), 0);
            GetWindowThreadProcessId(owner, &mut process);
            if process != std::process::id() {
                owner = std::ptr::null_mut();
            }
            if dialog.method::<unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32>(3)(dialog.0, owner) != 0 {
                return None;
            }
            let mut raw = std::ptr::null_mut();
            if dialog.method::<Get>(27)(dialog.0, &mut raw) < 0 || raw.is_null() {
                return None;
            }
            let (items, mut count) = (Object(raw), 0);
            items.method::<unsafe extern "system" fn(*mut c_void, *mut u32) -> i32>(7)(items.0, &mut count);
            let mut paths = Vec::new();
            for index in 0..count {
                let (mut raw, mut name) = (std::ptr::null_mut(), std::ptr::null_mut::<u16>());
                if items.method::<unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32>(8)(items.0, index, &mut raw) < 0 {
                    continue;
                }
                let item = Object(raw);
                let named = item.method::<unsafe extern "system" fn(*mut c_void, u32, *mut *mut u16) -> i32>(5)(item.0, 0x8005_8000, &mut name);
                if named >= 0 && !name.is_null() {
                    let length = (0..).take_while(|&at| *name.add(at) != 0).count();
                    paths.push(PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(name, length))));
                    CoTaskMemFree(name.cast());
                }
            }
            Some(paths)
        }
    };
    // SAFETY: the thread is this job's own, and nothing of COM outlives the call.
    unsafe {
        if CoInitializeEx(std::ptr::null_mut(), 0x2) < 0 {
            return None;
        }
        let picked = show();
        CoUninitialize();
        picked.filter(|paths| !paths.is_empty())
    }
}

/// `floePick("files" | "folder" | "receive")`: the chosen paths, or null
fn floe_pick(args: &Value) -> Result<Value> {
    check()?;
    let (title, folder) = match args[0].as_str() {
        Some("files") => ("Choose files to send with Floe", false),
        Some("folder") => ("Choose folder to send with Floe", true),
        Some("receive") => ("Choose Floe download folder", true),
        _ => return Err("floePick expects files, folder or receive".into()),
    };
    spawn(move || {
        let paths = pick(title, folder).unwrap_or_default();
        let shown: Vec<_> = paths.iter().filter_map(|path| path.to_str()).collect();
        let shown = if shown.is_empty() || shown.len() != paths.len() { Value::Null } else { json!(shown) };
        locked(&PICKED).extend(paths);
        Ok(shown)
    })
}

pub fn register() {
    use super::natives::register;

    register("floePick", floe_pick);
    register("floeStart", floe_start);
    register("floeOutput", floe_output);
    register("floeStop", floe_stop);
    register("floeRun", floe_run);
    register("floeInstall", floe_install);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_picked_paths_and_plain_codes_reach_floe() {
        let here = std::env::temp_dir();
        let path = here.join("floe test file.txt");
        assert!(arguments(&json!(["send", [path]])).is_err());
        locked(&PICKED).extend([path.clone(), here.clone()]);
        assert_eq!(arguments(&json!(["send", [path]])).unwrap(), ["send".into(), path.into_os_string()]);
        assert!(arguments(&json!(["send", []])).is_err());
        assert!(arguments(&json!(["send", ["--help"]])).is_err());
        let receive = arguments(&json!(["receive", " olive-tiger-castle ", here])).unwrap();
        assert_eq!(receive, ["receive".into(), "olive-tiger-castle".into(), "-y".into(), "-o".into(), here.into_os_string()]);
        for bad in ["", "--output=x", "a\nb"] {
            assert!(arguments(&json!(["receive", bad, ""])).is_err());
        }
        assert!(arguments(&json!(["update"])).is_err());
    }

    #[test]
    fn versions_and_checksums() {
        assert_eq!(version(br#"{"tag_name":"v1.2.3"}"#).unwrap(), "1.2.3");
        for bad in [r#"{"tag_name":"latest"}"#, r#"{"tag_name":"v1.2.3/../../x"}"#, "{}", "no"] {
            assert!(version(bad.as_bytes()).is_err());
        }
        let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify(b"abc", "a.zip", &format!("00  b.zip\n{sum}  a.zip\n")).is_ok());
        assert!(verify(b"abd", "a.zip", &format!("{sum}  a.zip")).is_err());
        assert!(verify(b"abc", "a.zip", &format!("{sum}  xa.zip")).is_err());
    }

    #[test]
    fn takes_one_file_out_of_a_zip() {
        let text = b"hello hello hello hello";
        let packed = miniz_oxide::deflate::compress_to_vec(text, 6);
        let zip = |method: u8, data: &[u8]| {
            let name = b"floe/floe.exe";
            let mut out = b"PK\x03\x04".to_vec();
            out.extend([0; 22]);
            out.extend([name.len() as u8, 0, 0, 0]);
            out.extend(name);
            out.extend(data);
            let start = out.len() as u32;
            out.extend(b"PK\x01\x02\0\0\0\0\0\0");
            out.extend([method, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((text.len() as u32).to_le_bytes());
            out.extend([name.len() as u8, 0]);
            out.extend([0; 16]);
            out.extend(name);
            let size = out.len() as u32 - start;
            out.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
            out.extend(size.to_le_bytes());
            out.extend(start.to_le_bytes());
            out.extend([0, 0]);
            out
        };
        assert_eq!(unzip(&zip(8, &packed), "floe.exe").unwrap(), text);
        assert_eq!(unzip(&zip(0, text), "floe.exe").unwrap(), text);
        assert!(unzip(&zip(8, &packed), "other.exe").unwrap_err().contains("not found"));
        assert!(unzip(&zip(8, &packed)[..60], "floe.exe").is_err());
        assert!(unzip(b"", "floe.exe").is_err());
    }

    #[test]
    fn keeps_the_end_of_the_output() {
        let mut output = String::new();
        add(&mut output, &"é".repeat(MOST_OUTPUT));
        add(&mut output, "end");
        assert!(output.len() <= MOST_OUTPUT && output.ends_with("end"));
    }

    #[test]
    fn runs_a_program_to_its_end() {
        let shell = under("SystemRoot", r"System32\cmd.exe").unwrap();
        assert_eq!(run(&shell, &["/c", "echo hi& exit 3"]).unwrap(), (Some(3), "hi".into()));
        assert!(run(Path::new(r"C:\no\such.exe"), &[]).is_err());
    }
}
