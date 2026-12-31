//! What the plugins converted from Illegalcord need from the system: random bytes and encryption for its password locked
//! plugins, drawn icons, and the Windows half of its native.ts files. Nothing here takes a path or a command from a plugin.

use std::sync::atomic::{AtomicU64, Ordering};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

const FINISHED: &str = "equicord:native-job";
const MAX_BYTES: usize = 64 * 1024 * 1024;

pub(super) fn bytes(value: &Value, what: &str) -> Result<Vec<u8>, String> {
    let text = value.as_str().ok_or_else(|| format!("{what} must be base64"))?;
    if text.len() > MAX_BYTES * 4 / 3 {
        return Err(format!("{what} is too large"));
    }
    STANDARD.decode(text).map_err(|_| format!("{what} must be base64"))
}

/// Runs `job` off the plugin thread and answers with an id. Its result comes with the "equicord:native-job" event.
pub(super) fn spawn(job: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Result<Value, String> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("equicord-native-job".into())
        .spawn(move || {
            let data = match job() {
                Ok(value) => json!({ "id": id, "value": value }),
                Err(error) => json!({ "id": id, "error": error }),
            };
            crate::bridge::dispatch_event(FINISHED, data);
        })
        .map_err(|err| err.to_string())?;
    Ok(id.into())
}

/// `randomBytes(size)`: bytes from the system's generator, as base64.
fn random_bytes(args: &Value) -> Result<Value, String> {
    let size = args[0]
        .as_u64()
        .filter(|&size| size <= 65_536)
        .ok_or("randomBytes expects a size up to 65536")?;
    let mut data = vec![0; size as usize];
    getrandom::fill(&mut data).map_err(|err| err.to_string())?;
    Ok(STANDARD.encode(data).into())
}

/// `deriveKey(password, salt, iterations, bits)`: PBKDF2 with SHA-256.
fn derive_key(args: &Value) -> Result<Value, String> {
    let (password, salt) = (bytes(&args[0], "The password")?, bytes(&args[1], "The salt")?);
    let rounds = args[2]
        .as_u64()
        .filter(|rounds| (1..=10_000_000).contains(rounds))
        .and_then(|rounds| std::num::NonZeroU32::new(rounds as u32))
        .ok_or("deriveKey expects 1 to 10000000 iterations")?;
    let bits = args[3]
        .as_u64()
        .filter(|bits| matches!(bits, 128 | 256))
        .ok_or("deriveKey makes 128 or 256 bits")?;
    spawn(move || {
        let mut key = vec![0; bits as usize / 8];
        aws_lc_rs::pbkdf2::derive(aws_lc_rs::pbkdf2::PBKDF2_HMAC_SHA256, rounds, &salt, &password, &mut key);
        Ok(STANDARD.encode(key).into())
    })
}

/// `aesGcm(seal, key, iv, additionalData, data)`: the tag is at the end of the sealed data, as in WebCrypto.
fn aes_gcm(args: &Value) -> Result<Value, String> {
    use aws_lc_rs::aead::{AES_128_GCM, AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};

    let seal = args[0].as_bool().ok_or("aesGcm expects whether to seal")?;
    let key = bytes(&args[1], "The key")?;
    let nonce = Nonce::try_assume_unique_for_key(&bytes(&args[2], "The iv")?).map_err(|_| "The iv must be 12 bytes")?;
    let extra = Aad::from(bytes(&args[3], "The additional data")?);
    let mut data = bytes(&args[4], "The data")?;
    let kind = if key.len() == 16 { &AES_128_GCM } else { &AES_256_GCM };
    let key = LessSafeKey::new(UnboundKey::new(kind, &key).map_err(|_| "The key must be 16 or 32 bytes")?);
    if seal {
        key.seal_in_place_append_tag(nonce, extra, &mut data)
            .map_err(|_| "The data could not be encrypted")?;
    } else {
        let len = key
            .open_in_place(nonce, extra, &mut data)
            .map_err(|_| "The data could not be decrypted")?
            .len();
        data.truncate(len);
    }
    Ok(STANDARD.encode(data).into())
}

/// `registerIcon(body, viewBox)`: serves a drawing made of plain SVG shapes and gives back its path.
fn register_icon(args: &Value) -> Result<Value, String> {
    use sha2::{Digest, Sha256};

    let body = args[0].as_str().filter(|body| body.len() <= 65_536).ok_or("registerIcon expects SVG shapes")?;
    let view = args[1].as_str().unwrap_or("0 0 24 24");
    let numbers = view.split([' ', ',']).filter(|part| !part.is_empty()).map(str::parse::<f32>);
    if numbers.clone().count() != 4 || numbers.into_iter().any(|part| !part.is_ok_and(f32::is_finite)) {
        return Err("registerIcon expects four numbers as the view box".into());
    }
    let plain = body.to_ascii_lowercase();
    if ["<script", "<image", "<foreignobject", "<use", "<style", "<!", "<?", "href", "url("]
        .iter()
        .any(|part| plain.contains(part))
    {
        return Err("registerIcon only takes shapes".into());
    }
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}">{body}</svg>"#);
    let name: String = Sha256::digest(svg.as_bytes())[..8].iter().map(|byte| format!("{byte:02x}")).collect();
    let path = format!("equicord/drawn/{name}.svg");
    if !crate::components::artwork::served(&path) {
        crate::components::artwork::add(path.clone(), svg.into_bytes());
    }
    Ok(path.into())
}

/// `registerPicture(picture)`: serves a picture of the plugin's own and gives back its path.
fn register_picture(args: &Value) -> Result<Value, String> {
    use sha2::{Digest, Sha256};
    use std::sync::atomic::{AtomicUsize, Ordering};

    // They stay for as long as Phoenix runs, since a window may still show them.
    static SERVED: AtomicUsize = AtomicUsize::new(0);
    const LIMIT: usize = 64 * 1024 * 1024;

    let data = bytes(&args[0], "The picture")?;
    let kind = match image::guess_format(&data) {
        Ok(image::ImageFormat::Png) => "png",
        Ok(image::ImageFormat::Jpeg) => "jpg",
        Ok(image::ImageFormat::Gif) => "gif",
        Ok(image::ImageFormat::WebP) => "webp",
        _ => return Err("registerPicture takes PNG, JPEG, GIF and WebP pictures".into()),
    };
    let name: String = Sha256::digest(&data)[..8].iter().map(|byte| format!("{byte:02x}")).collect();
    let path = format!("equicord/drawn/{name}.{kind}");
    if !crate::components::artwork::served(&path) {
        if data.len() > 8 * 1024 * 1024 || SERVED.load(Ordering::Relaxed) + data.len() > LIMIT {
            return Err("There are too many pictures".into());
        }
        SERVED.fetch_add(data.len(), Ordering::Relaxed);
        crate::components::artwork::add(path.clone(), data);
    }
    Ok(path.into())
}

/// `coverPicture(picture, width, height, quality, fit)`: a JPEG that fills the size, or fits in it.
fn cover_picture(args: &Value) -> Result<Value, String> {
    use image::imageops::FilterType::CatmullRom;

    let data = bytes(&args[0], "The picture")?;
    let side = |value: &Value| value.as_u64().filter(|side| (1..=4096).contains(side)).map(|side| side as u32);
    let (Some(width), Some(height)) = (side(&args[1]), side(&args[2])) else {
        return Err("coverPicture expects a size up to 4096".into());
    };
    let quality = (args[3].as_f64().unwrap_or(0.92).clamp(0.01, 1.0) * 100.0) as u8;
    let fit = args[4].as_bool().unwrap_or(false);
    spawn(move || {
        let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
            .with_guessed_format()
            .map_err(|err| err.to_string())?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(16_384);
        limits.max_image_height = Some(16_384);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let picture = reader.decode().map_err(|_| "That picture could not be read")?;
        let picture = if fit {
            picture.resize(width, height, CatmullRom)
        } else {
            picture.resize_to_fill(width, height, CatmullRom)
        };
        // What shows through is black, as on the canvas the original paints.
        let mut flat = image::RgbImage::new(picture.width(), picture.height());
        for (to, from) in flat.pixels_mut().zip(picture.to_rgba8().pixels()) {
            let [red, green, blue, alpha] = from.0.map(u32::from);
            to.0 = [red, green, blue].map(|part| (part * alpha / 255) as u8);
        }
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
            .encode_image(&flat)
            .map_err(|err| err.to_string())?;
        Ok(json!({ "data": STANDARD.encode(out), "width": flat.width(), "height": flat.height() }))
    })
}

/// `resolveVoiceHost(name)`: the IPv4 addresses of one of Discord's voice servers.
fn resolve_voice_host(args: &Value) -> Result<Value, String> {
    let name = args[0].as_str().ok_or("resolveVoiceHost expects a name")?.to_ascii_lowercase();
    let plain = name.len() <= 253 && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'));
    if !plain || !(name.ends_with(".discord.gg") || name.ends_with(".discord.media")) {
        return Err("That is not one of Discord's voice servers".into());
    }
    spawn(move || {
        let found = std::net::ToSocketAddrs::to_socket_addrs(&(name.as_str(), 443)).map_err(|err| err.to_string())?;
        let mut list: Vec<String> = found.filter(|at| at.is_ipv4()).map(|at| at.ip().to_string()).collect();
        list.dedup();
        Ok(list.into())
    })
}

/// `cleanPhoenixFiles(cache, logs, temporary)`: deletes what Phoenix makes again, in its own folder only. Links are left
/// alone, and so is what was written in the last ten minutes.
fn clean_files(args: &Value) -> Result<Value, String> {
    let wants = [0, 1, 2].map(|at| args[at].as_bool().unwrap_or(false));
    #[cfg(windows)]
    let root = std::env::var_os("LOCALAPPDATA").map(|root| std::path::PathBuf::from(root).join("DiscordPhoenix"));
    #[cfg(not(windows))]
    let root: Option<std::path::PathBuf> = None;
    let root = root.filter(|root| root.is_dir()).ok_or("Phoenix's data folder was not found")?;
    spawn(move || {
        let (removed, failed) = clean(&root, wants);
        Ok(json!({ "removed": removed, "failed": failed }))
    })
}

fn clean(root: &std::path::Path, [cache, logs, temporary]: [bool; 3]) -> (u32, u32) {
    fn is_log(name: &str) -> bool {
        name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('.').ends_with(".log")
    }
    fn is_temporary(name: &str) -> bool {
        [".tmp", ".temp", ".dmp", ".mdmp"].iter().any(|end| name.ends_with(end))
    }
    let mut done = (0, 0);
    if cache {
        for folder in ["media", "notification-icons", "shell-icons"] {
            sweep(&root.join("cache").join(folder), 8, &|_| true, &mut done);
        }
    }
    if logs {
        sweep(&root.join("logs"), 2, &is_log, &mut done);
    }
    if temporary {
        sweep(root, 0, &is_temporary, &mut done);
        sweep(&root.join("crashes"), 1, &is_temporary, &mut done);
    }
    done
}

fn sweep(folder: &std::path::Path, deeper: u8, wanted: &dyn Fn(&str) -> bool, done: &mut (u32, u32)) {
    const FRESH: std::time::Duration = std::time::Duration::from_secs(600);
    if !std::fs::symlink_metadata(folder).is_ok_and(|about| about.is_dir()) {
        return;
    }
    for file in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(kind) = file.file_type() else { continue };
        if kind.is_dir() && deeper > 0 {
            sweep(&file.path(), deeper - 1, wanted, done);
        }
        if !kind.is_file() || !wanted(&file.file_name().to_string_lossy().to_ascii_lowercase()) {
            continue;
        }
        let written = file.metadata().and_then(|about| about.modified());
        if !written.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > FRESH)) {
            continue;
        }
        match std::fs::remove_file(file.path()) {
            Ok(()) => done.0 += 1,
            Err(_) => done.1 += 1,
        }
    }
}

#[cfg(windows)]
pub(super) mod windows {
    use std::ffi::c_void;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    use super::*;

    type Handle = *mut c_void;

    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemory {
        size: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        peak_paged_pool: usize,
        paged_pool: usize,
        peak_pool: usize,
        pool: usize,
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }

    #[repr(C)]
    #[derive(Default)]
    struct SystemMemory {
        size: u32,
        load: u32,
        total: u64,
        free: u64,
        rest: [u64; 5],
    }

    #[repr(C)]
    struct Display {
        size: u32,
        name: [u16; 32],
        text: [u16; 128],
        state: u32,
        id: [u16; 128],
        key: [u16; 128],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> Handle;
        fn K32GetProcessMemoryInfo(process: Handle, memory: *mut ProcessMemory, size: u32) -> i32;
        fn GlobalMemoryStatusEx(memory: *mut SystemMemory) -> i32;
        fn GetProcessTimes(process: Handle, made: *mut u64, ended: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        fn SetProcessWorkingSetSize(process: Handle, least: usize, most: usize) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumDisplayDevicesW(device: *const u16, at: u32, display: *mut Display, flags: u32) -> i32;
        fn EnumWindows(each: extern "system" fn(Handle, isize) -> i32, data: isize) -> i32;
        fn GetWindowThreadProcessId(window: Handle, process: *mut u32) -> u32;
        fn IsWindowVisible(window: Handle) -> i32;
        fn SetWindowDisplayAffinity(window: Handle, affinity: u32) -> i32;
    }
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            root: isize,
            path: *const u16,
            name: *const u16,
            kinds: u32,
            kind: *mut u32,
            data: *mut c_void,
            size: *mut u32,
        ) -> i32;
        fn RegSetKeyValueW(root: isize, path: *const u16, name: *const u16, kind: u32, data: *const u16, size: u32) -> i32;
        fn RegDeleteKeyValueW(root: isize, path: *const u16, name: *const u16) -> i32;
    }

    const USER: isize = 0x8000_0001_u32 as i32 as isize;
    const MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
    const GPU: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    fn text(wide: &[u16]) -> String {
        String::from_utf16_lossy(&wide[..wide.iter().position(|&unit| unit == 0).unwrap_or(wide.len())])
    }

    pub fn read_text(root: isize, path: &str, name: &str) -> Option<String> {
        const TEXT: u32 = 2;
        let mut data = [0u16; 1024];
        let mut size = size_of_val(&data) as u32;
        // SAFETY: strings that end with a zero and live through the call, and a buffer of the size it says.
        let read = unsafe {
            RegGetValueW(
                root,
                wide(path).as_ptr(),
                wide(name).as_ptr(),
                TEXT,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (read == 0).then(|| text(&data[..(size as usize / 2).min(data.len())]))
    }

    fn read_number(root: isize, path: &str, name: &str) -> Option<u64> {
        const ANY: u32 = 0xffff;
        let mut data = [0u8; 8];
        let mut size = 8;
        // SAFETY: as above.
        let read = unsafe {
            RegGetValueW(
                root,
                wide(path).as_ptr(),
                wide(name).as_ptr(),
                ANY,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (read == 0).then(|| u64::from_le_bytes(data))
    }

    /// `processUsage()`: this process's memory and processor use, and the system's memory, in bytes.
    pub fn process_usage(_: &Value) -> Result<Value, String> {
        static LAST: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
        let mut memory = ProcessMemory { size: size_of::<ProcessMemory>() as u32, ..Default::default() };
        let mut system = SystemMemory { size: size_of::<SystemMemory>() as u32, ..Default::default() };
        let [mut made, mut ended, mut kernel, mut user] = [0u64; 4];
        // SAFETY: this process's own handle, and structures of the size they say.
        let read = unsafe {
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, memory.size) != 0
                && GlobalMemoryStatusEx(&mut system) != 0
                && GetProcessTimes(GetCurrentProcess(), &mut made, &mut ended, &mut kernel, &mut user) != 0
        };
        if !read {
            return Err("Windows did not say what Discord uses".into());
        }
        let (now, busy) = (Instant::now(), kernel + user);
        let before = LAST.lock().unwrap_or_else(|err| err.into_inner()).replace((now, busy));
        let cores = std::thread::available_parallelism().map_or(1, |count| count.get()) as f64;
        let percent = before.map_or(0.0, |(then, was)| {
            // Windows counts in 100 ns.
            let spent = busy.saturating_sub(was) as f64 / 1e7;
            let passed = now.duration_since(then).as_secs_f64();
            if passed > 0.0 { (spent / passed / cores * 100.0).min(100.0) } else { 0.0 }
        });
        Ok(json!({
            "workingSet": memory.working_set, "private": memory.private, "cpuPercent": percent,
            "systemFree": system.free, "systemTotal": system.total,
        }))
    }

    /// `trimMemory()`: gives the memory no one uses back to Windows. It comes back when read.
    pub fn trim_memory(_: &Value) -> Result<Value, String> {
        // SAFETY: this process's own handle. Two -1s ask for exactly that.
        Ok((unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) } != 0).into())
    }

    /// `gpuAdapters()`: the graphics cards, as Win32_VideoController names them.
    pub fn gpu_adapters(_: &Value) -> Result<Value, String> {
        let mut found: Vec<Value> = Vec::new();
        let mut ids: Vec<String> = Vec::new();
        for at in 0..64 {
            let mut display = Display {
                size: size_of::<Display>() as u32,
                name: [0; 32],
                text: [0; 128],
                state: 0,
                id: [0; 128],
                key: [0; 128],
            };
            // SAFETY: a structure of the size it says.
            if unsafe { EnumDisplayDevicesW(std::ptr::null(), at, &mut display, 0) } == 0 {
                break;
            }
            let id = text(&display.id);
            if !id.starts_with("PCI\\") || ids.contains(&id) {
                continue;
            }
            let key = text(&display.key);
            let path = key.get(18..).filter(|_| key.to_ascii_lowercase().starts_with(r"\registry\machine\"));
            let path = path.unwrap_or_default();
            found.push(json!({
                "Name": text(&display.text), "PNPDeviceID": id,
                "AdapterCompatibility": read_text(MACHINE, path, "ProviderName"),
                "DriverVersion": read_text(MACHINE, path, "DriverVersion"),
                "AdapterRAM": read_number(MACHINE, path, "HardwareInformation.qwMemorySize"),
            }));
            ids.push(id);
        }
        Ok(found.into())
    }

    fn program() -> Result<String, String> {
        std::env::current_exe()
            .map(|exe| exe.to_string_lossy().into_owned())
            .map_err(|err| err.to_string())
    }

    /// `gpuPreference()`: what Windows' own graphics settings say about Phoenix.
    pub fn gpu_preference(_: &Value) -> Result<Value, String> {
        Ok(read_text(USER, GPU, &program()?).unwrap_or_default().into())
    }

    /// `setGpuPreference(value)`: 0 to 2, or a card as "VENDOR&DEVICE&SUBSYSTEM". It counts from the next start.
    pub fn set_gpu_preference(args: &Value) -> Result<Value, String> {
        const TEXT: u32 = 1;
        const MISSING: i32 = 2;
        let (path, name) = (wide(GPU), wide(&program()?));
        let value = match &args[0] {
            Value::Number(number) => match number.as_u64() {
                // SAFETY: strings that end with a zero and live through the call.
                Some(0) => {
                    return Ok(matches!(
                        unsafe { RegDeleteKeyValueW(USER, path.as_ptr(), name.as_ptr()) },
                        0 | MISSING
                    )
                    .into());
                }
                Some(choice @ (1 | 2)) => format!("GpuPreference={choice};"),
                _ => return Err("setGpuPreference expects 0, 1 or 2".into()),
            },
            Value::String(card)
                if card.len() <= 64 && card.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'&') =>
            {
                format!("SpecificAdapter={card};GpuPreference=1073741824;")
            }
            _ => return Err("setGpuPreference expects a choice or a card".into()),
        };
        let value = wide(&value);
        // SAFETY: as above, and `value` is as long as it says.
        Ok((unsafe {
            RegSetKeyValueW(
                USER,
                path.as_ptr(),
                name.as_ptr(),
                TEXT,
                value.as_ptr(),
                size_of_val(value.as_slice()) as u32,
            )
        } == 0)
            .into())
    }

    static HIDDEN: AtomicBool = AtomicBool::new(false);

    extern "system" fn hide(window: Handle, _: isize) -> i32 {
        let mut process = 0;
        // SAFETY: EnumWindows passes a live window, and only this process's own ones are changed.
        unsafe {
            GetWindowThreadProcessId(window, &mut process);
            if process == std::process::id() && IsWindowVisible(window) != 0 {
                SetWindowDisplayAffinity(window, if HIDDEN.load(Ordering::Relaxed) { 0x11 } else { 0 });
            }
        }
        1
    }

    /// `setCaptureProtection(enabled)`: keeps Phoenix's windows out of screenshots, recordings and shared screens.
    pub fn capture_protection(args: &Value) -> Result<Value, String> {
        static KEEPER: AtomicBool = AtomicBool::new(false);
        let on = args[0].as_bool().ok_or("setCaptureProtection expects a boolean")?;
        HIDDEN.store(on, Ordering::Relaxed);
        // SAFETY: the callback keeps nothing past the call.
        unsafe { EnumWindows(hide, 0) };
        // Windows that open later are hidden too.
        if on && !KEEPER.swap(true, Ordering::Relaxed) {
            std::thread::spawn(|| {
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    if !HIDDEN.load(Ordering::Relaxed) {
                        KEEPER.store(false, Ordering::Relaxed);
                        // Turned on again right now, which left the job to this thread.
                        if !HIDDEN.load(Ordering::Relaxed) || KEEPER.swap(true, Ordering::Relaxed) {
                            return;
                        }
                    }
                    // SAFETY: as above.
                    unsafe { EnumWindows(hide, 0) };
                }
            });
        }
        Ok(true.into())
    }

    /// `setWindowIcon(picture)`: the icon of Phoenix's windows and their taskbar button, or null for its own.
    pub fn window_icon(args: &Value) -> Result<Value, String> {
        let picture = match &args[0] {
            Value::Null => None,
            data => {
                let data = bytes(data, "The icon")?;
                let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
                    .with_guessed_format()
                    .map_err(|err| err.to_string())?;
                let mut limits = image::Limits::default();
                limits.max_image_width = Some(4096);
                limits.max_image_height = Some(4096);
                reader.limits(limits);
                Some(reader.decode().map_err(|_| "That icon could not be read")?)
            }
        };
        crate::taskbar_icon::set_custom(picture)?;
        Ok(true.into())
    }

    /// `openPrivateWindow(browser, page)`: one of the search pages the plugin offers, in a browser's private window.
    pub fn private_window(args: &Value) -> Result<Value, String> {
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn ShellExecuteW(
                window: Handle,
                verb: *const u16,
                file: *const u16,
                with: *const u16,
                folder: *const u16,
                show: i32,
            ) -> isize;
        }
        const BROWSERS: [(&str, &str); 4] = [
            ("msedge.exe", "--inprivate"),
            ("chrome.exe", "--incognito"),
            ("brave.exe", "--incognito"),
            ("firefox.exe", "-private-window"),
        ];
        let page = match args[0].as_str() {
            Some("qwant") => "https://www.qwant.com/",
            Some("searloc") => "https://searloc.org/",
            Some("araa") => "https://araa.extravi.dev/",
            Some("degoog") => "https://degoog.org/",
            Some("heexy") => "https://heexy.org/",
            Some("browserleaks") => "https://browserleaks.com/",
            _ => return Err("That search engine is not one of the plugin's".into()),
        };
        for (program, switch) in BROWSERS {
            let (verb, program, with) = (wide("open"), wide(program), wide(&format!("{switch} {page}")));
            // SAFETY: strings that end with a zero and live through the call.
            let started = unsafe {
                ShellExecuteW(
                    std::ptr::null_mut(),
                    verb.as_ptr(),
                    program.as_ptr(),
                    with.as_ptr(),
                    std::ptr::null(),
                    1,
                )
            };
            // Windows' own rule: up to 32 is an error.
            if started > 32 {
                return Ok(true.into());
            }
        }
        Ok(false.into())
    }
}

/// `setReduceMotion(enabled)`: Phoenix's own switch for its animations.
fn set_reduce_motion(args: &Value) -> Result<Value, String> {
    let on = args[0].as_bool().ok_or("setReduceMotion expects a boolean")?;
    Ok(crate::components::gpui::set_reduce_motion(on).into())
}

/// `setLoadingQuotes(quotes)`: the lines of the connecting screen. None gives Phoenix its own back.
#[cfg(all(windows, target_arch = "x86_64"))]
fn set_loading_quotes(args: &Value) -> Result<Value, String> {
    let quotes: Vec<String> = args[0].as_array().into_iter().flatten().filter_map(|quote| Some(quote.as_str()?.to_owned())).collect();
    crate::patches::loading_quotes::set(&quotes);
    Ok(quotes.len().into())
}

const ASK_ENABLE: &str = "equicord:plugin-enable";
static GUARDED: std::sync::RwLock<Vec<String>> = std::sync::RwLock::new(Vec::new());

/// `guardPlugins(names)`: the plugins LegalWarnings asks about before the Plugins page switches them on.
fn guard_plugins(args: &Value) -> Result<Value, String> {
    let names: Vec<String> = args[0].as_array().into_iter().flatten().filter_map(|name| Some(name.as_str()?.to_owned())).collect();
    let count = names.len();
    *GUARDED.write().unwrap_or_else(|err| err.into_inner()) = names;
    Ok(count.into())
}

/// Whether LegalWarnings asks about this plugin first. It then switches the plugin on itself.
pub fn asks_first(name: &str) -> bool {
    if !crate::api::settings_model::get_or("plugins.LegalWarnings.enabled", false)
        || !crate::api::settings_model::get_or("plugins.LegalWarnings.showActivationWarnings", true)
        || !GUARDED.read().is_ok_and(|names| names.iter().any(|other| other == name))
    {
        return false;
    }
    crate::bridge::try_dispatch_event(ASK_ENABLE, json!({ "name": name }))
}

pub fn register() {
    use super::natives::register;

    register("randomBytes", random_bytes);
    register("deriveKey", derive_key);
    register("aesGcm", aes_gcm);
    register("registerIcon", register_icon);
    register("registerPicture", register_picture);
    register("coverPicture", cover_picture);
    register("resolveVoiceHost", resolve_voice_host);
    register("cleanPhoenixFiles", clean_files);
    register("setReduceMotion", set_reduce_motion);
    register("hideSettingsSection", |args| {
        let hidden = args[0].as_bool().unwrap_or(false);
        crate::components::settings::hide_section(hidden && crate::api::settings_model::get_or("plugins.GhostClient.enabled", false));
        Ok(true.into())
    });
    register("guardPlugins", guard_plugins);
    super::dns_answers::register();
    super::nitro_sniper::register();
    super::pgp_messages::register();
    super::yandex_music::register();
    #[cfg(all(windows, target_arch = "x86_64"))]
    register("setLoadingQuotes", set_loading_quotes);
    #[cfg(windows)]
    {
        super::sound_router::register();
        super::instances::register();
        super::floe::register();
        register("secureZipperReady", |_| Ok(crate::patches::auto_zipper::ready().into()));
    }
    #[cfg(windows)]
    {
        register("processUsage", windows::process_usage);
        register("trimMemory", windows::trim_memory);
        register("gpuAdapters", windows::gpu_adapters);
        register("gpuPreference", windows::gpu_preference);
        register("setGpuPreference", windows::set_gpu_preference);
        register("setCaptureProtection", windows::capture_protection);
        register("setWindowIcon", windows::window_icon);
        register("openPrivateWindow", windows::private_window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(data: &[u8]) -> Value {
        STANDARD.encode(data).into()
    }

    #[test]
    fn sealed_data_opens_with_its_key_only() {
        let (key, iv, extra) = (encoded(&[7; 32]), encoded(&[1; 12]), encoded(b"extra"));
        let sealed = aes_gcm(&json!([true, key, iv, extra, encoded(b"secret")])).unwrap();
        assert_eq!(aes_gcm(&json!([false, key, iv, extra, sealed])).unwrap(), encoded(b"secret"));
        assert!(aes_gcm(&json!([false, encoded(&[8; 32]), iv, extra, sealed])).is_err());
        assert!(aes_gcm(&json!([false, key, iv, encoded(b"other"), sealed])).is_err());
    }

    #[test]
    fn key_matches_a_known_vector() {
        // RFC 7914, section 11, cut to 32 bytes.
        let mut key = [0; 32];
        let rounds = std::num::NonZeroU32::new(1).unwrap();
        aws_lc_rs::pbkdf2::derive(aws_lc_rs::pbkdf2::PBKDF2_HMAC_SHA256, rounds, b"salt", b"passwd", &mut key);
        assert_eq!(key[..8], [0x55, 0xac, 0x04, 0x6e, 0x56, 0xe3, 0x08, 0x9f]);
    }

    #[test]
    fn icons_are_shapes_only() {
        let path = register_icon(&json!([r#"<path d="M0 0h4v4z"/>"#, "0 0 4 4"])).unwrap();
        assert!(crate::components::artwork::served(path.as_str().unwrap()));
        assert!(register_icon(&json!(["<script/>", "0 0 4 4"])).is_err());
        assert!(register_icon(&json!(["<path/>", "0 0 \"><script>"])).is_err());
    }

    #[test]
    fn cleaning_leaves_what_is_fresh_or_kept() {
        let root = std::env::temp_dir().join(format!("equicord-clean-{}", std::process::id()));
        for folder in ["cache/media/public", "cache/games", "logs/process-1", "store"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(4000);
        for (name, aged) in [
            ("cache/media/public/a.png", true),
            ("cache/games/list.bin", true),
            ("logs/a.log", true),
            ("logs/a.log.2", true),
            ("logs/process-1/b.log", true),
            ("logs/new.log", false),
            ("x.tmp", true),
            ("store/keep.tmp", true),
        ] {
            let file = std::fs::File::create(root.join(name)).unwrap();
            if aged {
                file.set_modified(old).unwrap();
            }
        }
        assert_eq!(clean(&root, [true, true, true]), (5, 0));
        for kept in ["cache/games/list.bin", "logs/new.log", "store/keep.tmp"] {
            assert!(root.join(kept).exists(), "{kept}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn only_voice_servers_are_looked_up() {
        assert!(resolve_voice_host(&json!(["example.com"])).is_err());
        assert!(resolve_voice_host(&json!(["evildiscord.media"])).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn usage_is_read() {
        let usage = windows::process_usage(&json!([])).unwrap();
        assert!(usage["workingSet"].as_u64().unwrap() > 0 && usage["systemTotal"].as_u64().unwrap() > 0);
        assert!(windows::set_gpu_preference(&json!(["10DE&2684;x"])).is_err());
        assert!(windows::private_window(&json!(["https://example.com"])).is_err());
    }
}
