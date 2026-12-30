//! SecureZipper: files that are not pictures become 7z archives with a password before Phoenix takes them. 7-Zip, which
//! the user has installed, makes them. When an archive can't be made, none of the files is attached.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::api::settings_model;

const EVENT: &str = "equicord:secure-zipper";
const MOST_BYTES: u64 = 1024 * 1024 * 1024;
/// Phoenix waits for this, so it is shorter than the five minutes of the original.
const LIMIT: Duration = Duration::from_secs(60);
const PICTURES: &[&str] = &[
    "apng", "avif", "bmp", "cur", "gif", "heic", "heif", "ico", "jfif", "jpe", "jpg", "jpeg", "jxl", "pjp", "pjpeg", "png",
    "svg", "tif", "tiff", "webp",
];

pub fn on() -> bool {
    settings_model::get_or("plugins.SecureZipper.enabled", false)
}

fn tell(error: bool, text: &str) {
    crate::bridge::dispatch_event(EVENT, json!({ "error": error, "text": text }));
}

pub fn is_picture(path: &Path) -> bool {
    let extension = path.extension().map(|extension| extension.to_string_lossy().to_ascii_lowercase());
    extension.is_some_and(|extension| PICTURES.contains(&extension.as_str()))
}

fn archive_name(path: &Path) -> String {
    let name = path.file_name().map_or_else(|| "file".into(), |name| name.to_string_lossy().into_owned());
    let base = if path.is_dir() { None } else { name.rfind('.').filter(|&dot| dot > 0) };
    let base = base.map_or(name.as_str(), |dot| &name[..dot]);
    let archive = format!("{base}.7z");
    if archive.eq_ignore_ascii_case(&name) { format!("{base}.secure.7z") } else { archive }
}

fn find_7zip() -> Option<PathBuf> {
    let under = |variable: &str, rest: &str| Some(PathBuf::from(std::env::var_os(variable)?).join(rest));
    let known = [
        std::env::var_os("SECUREZIPPER_7Z_PATH").map(PathBuf::from),
        under("ProgramFiles", r"7-Zip\7z.exe"),
        under("ProgramFiles(x86)", r"7-Zip\7z.exe"),
        under("LOCALAPPDATA", r"Programs\7-Zip\7z.exe"),
    ];
    let named = std::env::var_os("PATH").into_iter().flat_map(|path| {
        std::env::split_paths(&path)
            .filter(|folder| folder.is_absolute())
            .flat_map(|folder| ["7z.exe", "7zz.exe", "7za.exe"].map(|name| folder.join(name)))
            .collect::<Vec<_>>()
    });
    known.into_iter().flatten().chain(named).find(|path| path.is_file())
}

fn archive(program: &Path, path: &Path, password: &str, into: &Path) -> Result<PathBuf, String> {
    const NO_WINDOW: u32 = 0x0800_0000;
    let size = std::fs::metadata(path).map_err(|_| "Invalid file data.")?;
    if size.is_file() && size.len() > MOST_BYTES {
        return Err("File is too large to process safely.".into());
    }
    let name = archive_name(path);
    std::fs::create_dir_all(into).map_err(|_| "Could not create the archive.")?;
    let target = into.join(name);
    let mut child = Command::new(program)
        .args(["a", "-t7z", "-m0=lzma2", "-mx=9", "-mhe=on", "-mmt=on", "-y"])
        .arg(format!("-p{password}"))
        .arg("--")
        .arg(&target)
        .arg(path)
        .current_dir(into)
        .creation_flags(NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "7-Zip could not create the archive.")?;
    let end = Instant::now() + LIMIT;
    let done = loop {
        match child.try_wait() {
            Ok(Some(done)) => break done,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(15)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("7-Zip timed out.".into());
            }
        }
    };
    let mut magic = [0; 6];
    let read = std::fs::File::open(&target).and_then(|mut file| std::io::Read::read_exact(&mut file, &mut magic));
    if !done.success() || read.is_err() || magic != [0x37, 0x7a, 0xbc, 0xaf, 0x27, 0x1c] {
        return Err("7-Zip could not create the archive.".into());
    }
    Ok(target)
}

/// The file to attach for each path, or `None` when nothing may be attached.
pub fn secured(paths: &[&Path], into: &Path) -> Option<Vec<Option<PathBuf>>> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let wanted = paths.iter().filter(|path| !is_picture(path)).count();
    if wanted == 0 {
        return Some(vec![None; paths.len()]);
    }
    let password = settings_model::value("plugins.SecureZipper.password");
    let password = password.as_ref().and_then(|value| value.as_str()).unwrap_or_default();
    if password.is_empty() {
        tell(true, "Set a SecureZipper password before sending files.");
        return None;
    }
    if password.contains(['\r', '\n', '\0']) || password.len() > 4096 {
        tell(true, "Password cannot contain line breaks.");
        return None;
    }
    let Some(program) = find_7zip() else {
        tell(true, "7-Zip was not found. Install 7-Zip or add 7z to PATH.");
        return None;
    };
    tell(false, if wanted == 1 { "Creating encrypted 7z archive." } else { "Creating encrypted 7z archives." });
    let mut out = Vec::new();
    for path in paths {
        if is_picture(path) {
            out.push(None);
            continue;
        }
        let into = into.join(format!("secure-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        match archive(&program, path, password, &into) {
            Ok(archive) => out.push(Some(archive)),
            Err(err) => {
                let _ = std::fs::remove_dir_all(into);
                tell(true, &err);
                return None;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_pictures() {
        assert!(is_picture(Path::new("a.PNG")) && !is_picture(Path::new("a.txt")) && !is_picture(Path::new("png")));
        assert_eq!(archive_name(Path::new("notes.tar.gz")), "notes.tar.7z");
        assert_eq!(archive_name(Path::new("a.7z")), "a.secure.7z");
        assert_eq!(archive_name(Path::new(".env")), ".env.7z");
    }

    #[test]
    fn the_installed_7zip_makes_a_locked_archive() {
        let Some(program) = find_7zip() else { return };
        let root = std::env::temp_dir().join(format!("snowcord 7z {}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("-note.txt"), "a secret line").unwrap();
        let made = archive(&program, &root.join("-note.txt"), "a \"b\" c", &root.join("out")).unwrap();
        let test = |password: &str| {
            let out = Command::new(&program).args(["t", &format!("-p{password}")]).arg(&made).output().unwrap();
            out.status.success()
        };
        assert!(test("a \"b\" c") && !test("wrong"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
