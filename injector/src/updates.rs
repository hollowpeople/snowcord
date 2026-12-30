//! Verified stable client and launcher updates, applied only after a click.

use std::{env, fs, path::{Path, PathBuf}, process::Command};
use serde_json::Value;
use sha2::{Digest, Sha256};
use crate::places::Places;

pub const REPOSITORY: &str = "hollowpeople/snowcord";
const API: &str = "https://api.github.com/repos/hollowpeople/snowcord/releases?per_page=100";
const INSTALLER: &str = "Snowcord.Installer.exe";
const MAX_INSTALLER: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
    pub published: String,
    name: String,
    url: String,
    size: u64,
    digest: Option<String>,
    sums: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Available {
    pub client: Option<Release>,
    pub launcher: Option<(String, String)>,
    pub installed: bool,
    pub launcher_asset: Option<Release>,
}

fn version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split('.');
    let value = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    parts.next().is_none().then_some(value)
}

fn tag_ok(tag: &str) -> bool {
    !tag.is_empty() && tag.len() <= 100 && tag.bytes().all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
        && !tag.contains("..")
}

fn asset_url(tag: &str, name: &str) -> String {
    format!("https://github.com/{REPOSITORY}/releases/download/{tag}/{name}")
}

fn hash_ok(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit())
}

pub fn parse(bytes: &[u8]) -> Result<Available, String> {
    let data: Value = serde_json::from_slice(bytes).map_err(|_| "GitHub returned an unreadable release list")?;
    let releases = data.as_array().ok_or("GitHub did not return a release list")?;
    let mut found = Available::default();
    let mut newest_launcher = version(env!("CARGO_PKG_VERSION")).unwrap();
    for release in releases {
        if release["draft"].as_bool() != Some(false) || release["prerelease"].as_bool() != Some(false) { continue; }
        let Some(tag) = release["tag_name"].as_str().filter(|tag| tag_ok(tag)) else { continue; };
        let Some(assets) = release["assets"].as_array() else { continue; };
        if let Some(number) = tag.strip_prefix("launcher-v").and_then(version) {
            if number > newest_launcher {
                if let Some(asset) = assets.iter().find(|a| a["name"] == "Snowcord.Launcher.exe" && a["state"] == "uploaded") {
                    let candidate = release_asset(release, asset, tag, "Snowcord.Launcher.exe", assets)?;
                    if candidate.digest.is_none() && candidate.sums.is_none() { return Err("The launcher release has no SHA-256 checksum".into()); }
                    newest_launcher = number;
                    found.launcher = Some((tag.to_owned(), format!("https://github.com/{REPOSITORY}/releases/tag/{tag}")));
                    found.launcher_asset = Some(candidate);
                }
            }
            continue;
        }
        let Some(asset) = assets.iter().find(|a| a["name"] == INSTALLER && a["state"] == "uploaded") else { continue; };
        let published = release["published_at"].as_str().ok_or("Release has no publication date")?;
        if published.len() != 20 || !published.ends_with('Z') { return Err("Release has an invalid publication date".into()); }
        if found.client.as_ref().is_some_and(|old| old.published.as_str() >= published) { continue; }
        found.client = Some(release_asset(release, asset, tag, INSTALLER, assets)?);
    }
    if found.client.as_ref().is_some_and(|r| r.digest.is_none() && r.sums.is_none()) {
        return Err("The newest stable release has no SHA-256 checksum. Ask the maintainer to attach SHA256SUMS.txt".into());
    }
    Ok(found)
}

fn release_asset(release: &Value, asset: &Value, tag: &str, name: &str, assets: &[Value]) -> Result<Release, String> {
    let published = release["published_at"].as_str().ok_or("Release has no publication date")?;
    if published.len() != 20 || !published.ends_with('Z') { return Err("Release has an invalid publication date".into()); }
    let size = asset["size"].as_u64().filter(|n| *n > 0 && *n <= MAX_INSTALLER).ok_or("Release asset size is invalid")?;
    let url = asset_url(tag, name);
    if asset["browser_download_url"].as_str() != Some(&url) { return Err("Asset is outside the Snowcord release repository".into()); }
    let digest = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|h| hash_ok(h)).map(str::to_lowercase);
    let sums = assets.iter().find(|a| a["name"] == "SHA256SUMS.txt" && a["state"] == "uploaded" && a["size"].as_u64().is_some_and(|n| n <= 65536))
        .filter(|a| a["browser_download_url"].as_str() == Some(&asset_url(tag, "SHA256SUMS.txt"))).map(|_| asset_url(tag, "SHA256SUMS.txt"));
    Ok(Release { tag: tag.into(), published: published.into(), name: name.into(), url, size, digest, sums })
}

fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // No console window for downloads or the installer worker.
    }
    cmd
}

fn download(url: &str, limit: u64, output: &Path) -> Result<(), String> {
    // Use the Windows-supplied curl, never a helper from the working directory.
    let curl = PathBuf::from(env::var_os("SystemRoot").ok_or("Windows could not be located")?).join("System32/curl.exe");
    let result = command(curl).args(["--disable", "--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--proto-redir", "=https",
        "--connect-timeout", "15", "--max-time", "180", "--max-redirs", "5", "--user-agent", concat!("Snowcord-Launcher/", env!("CARGO_PKG_VERSION")), "--header", "Accept: application/vnd.github+json", "--max-filesize"])
        .arg(limit.to_string()).arg("--output").arg(output).arg(url).output().map_err(|_| "Could not start Windows curl. Windows 10 or later is required")?;
    if !result.status.success() {
        let _ = fs::remove_file(output);
        return Err("Could not download from GitHub. Check your connection or try again later; GitHub may be rate limiting requests. Your installation was not changed".into());
    }
    if fs::metadata(output).map_err(|e| e.to_string())?.len() > limit {
        let _ = fs::remove_file(output);
        return Err("The download exceeded its size limit".into());
    }
    Ok(())
}

fn root() -> Result<PathBuf, String> {
    env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Snowcord/updates")).ok_or("Local app data is unavailable".into())
}

struct Work(PathBuf);
impl Work {
    fn new(root: &Path) -> Result<Self, String> {
        fs::create_dir_all(root).map_err(|e| e.to_string())?;
        // create_dir is exclusive: concurrent launcher instances cannot share partial downloads.
        for n in 0..100 {
            let folder = root.join(format!("work-{}-{n}", std::process::id()));
            match fs::create_dir(&folder) {
                Ok(()) => return Ok(Self(folder)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("Another update is still being prepared".into())
    }
}
impl Drop for Work { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

const HELPER_URL: &str = "https://github.com/sunbird-tools/sunbird/releases/download/v0.8.8/sunbird-windows-x86_64.exe";
const HELPER_SIZE: u64 = 1073664;
const HELPER_HASH: &str = "8cff96a527457e6e8991b84f7a855609c500b41925d34441c8bd53f466b643db";

pub(crate) fn verify_helper(path: &Path) -> Result<(), String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() != HELPER_SIZE ||
        format!("{:x}", Sha256::digest(fs::read(path).map_err(|e| e.to_string())?)) != HELPER_HASH {
        return Err("Sunbird verification failed. Run Repair with an internet connection.".into());
    }
    Ok(())
}

pub(crate) fn prepare_helper(target: &Path) -> Result<(), String> {
    if verify_helper(target).is_ok() { return Ok(()); }
    let work = Work::new(target.parent().ok_or("Missing dependency folder")?)?;
    let staged = work.0.join("sunbird.exe");
    download(HELPER_URL, HELPER_SIZE, &staged).map_err(|e| format!("Sunbird setup failed. {e}"))?;
    verify_helper(&staged)?;
    fs::rename(staged, target).map_err(|e| format!("Could not install Sunbird: {e}"))
}

// Publish a complete launcher without replacing a user's newer self-updated copy.
#[cfg(any(feature = "bundle-launcher", test))]
pub(crate) fn install_launcher(target: &Path, bytes: &[u8]) -> Result<(), String> {
    if target.is_file() { return Ok(()); }
    let work = Work::new(target.parent().ok_or("Missing launcher folder")?)?;
    let staged = work.0.join("launcher.exe");
    fs::write(&staged, bytes).map_err(|e| e.to_string())?;
    match fs::hard_link(staged, target) {
        Ok(()) => Ok(()),
        Err(_) if target.is_file() => Ok(()),
        Err(e) => Err(format!("Could not save Snowcord Launcher: {e}")),
    }
}

fn record(root: &Path, discord: &Path) -> PathBuf {
    let path = discord.to_string_lossy().replace('/', "\\").to_lowercase();
    root.join(format!("installed-{:x}.json", Sha256::digest(path.as_bytes())))
}

fn saved(root: &Path, discord: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(record(root, discord)).ok()?).ok()
}

pub fn check(discord: &Path) -> Result<Available, String> {
    let root = root()?;
    let work = Work::new(&root)?;
    let path = work.0.join("releases.json");
    download(API, 4 * 1024 * 1024, &path)?;
    let mut available = parse(&fs::read(path).map_err(|e| e.to_string())?)?;
    if let Some(release) = &mut available.client {
        if release.digest.is_none() {
            let sums = work.0.join("SHA256SUMS.txt");
            download(release.sums.as_deref().ok_or("No checksum is available")?, 65536, &sums)?;
            release.digest = Some(checksum(&fs::read_to_string(sums).map_err(|e| e.to_string())?)?);
        }
    }
    if let (Some(release), Some(state)) = (&available.client, saved(&root, discord)) {
        available.installed = state["tag"] == release.tag && release.digest.as_ref().is_some_and(|hash| state["sha256"] == *hash);
    }
    Ok(available)
}

fn checksum(text: &str) -> Result<String, String> { checksum_for(text, INSTALLER) }

fn checksum_for(text: &str, name: &str) -> Result<String, String> {
    let hashes: Vec<_> = text.lines().filter_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        (file == name && hash_ok(hash) && parts.next().is_none()).then(|| hash.to_lowercase())
    }).collect();
    if hashes.len() != 1 { return Err("Checksum file must contain exactly one Snowcord installer checksum".into()); }
    Ok(hashes[0].clone())
}

fn verified(path: &Path, release: &Release, hash: &str) -> bool {
    fs::read(path).is_ok_and(|bytes| bytes.len() as u64 == release.size && bytes.starts_with(b"MZ") && format!("{:x}", Sha256::digest(&bytes)) == hash)
}

// Kept injectable so tests can prove unverified downloads never reach an executable.
fn prepare(release: &Release, folder: &Path, mut fetch: impl FnMut(&str, u64, &Path) -> Result<(), String>) -> Result<(PathBuf, String), String> {
    let hash = match &release.digest {
        Some(hash) => hash.clone(),
        None => {
            let sums = folder.join("SHA256SUMS.txt");
            fetch(release.sums.as_deref().ok_or("No checksum is available")?, 65536, &sums)?;
            checksum_for(&fs::read_to_string(sums).map_err(|e| e.to_string())?, &release.name)?
        }
    };
    let target = folder.join(&release.name);
    fetch(&release.url, MAX_INSTALLER, &target)?;
    if !verified(&target, release, &hash) { return Err("The installer failed SHA-256 or size verification. Nothing was run".into()); }
    Ok((target, hash))
}

pub fn apply(places: &Places, repair: bool) -> Result<String, String> {
    places.check_conflicts()?;
    if places.running() { return Err("Close Discord before updating. Your call will not be interrupted by this launcher".into()); }
    // Refresh on the actual click: never apply an obsolete cached release after a newer install.
    let release = check(&places.discord)?.client.ok_or("No stable Snowcord release is available yet. Preview releases are not installed automatically")?;
    let root = root()?;
    let _lock = Lock::new(&root)?;
    if let Some(old) = saved(&root, &places.discord) {
        if old["published"].as_str().is_some_and(|date| date > release.published.as_str()) {
            return Err("GitHub returned an older release than the one installed. Downgrading is blocked".into());
        }
    }
    let work = Work::new(&root)?;
    let (installer, hash) = prepare(&release, &work.0, download)?;
    if places.running() { return Err("Discord opened during the download. Close it and retry; nothing was installed".into()); }
    places.check_conflicts()?;
    finish(&release, &root, &places.discord, &work.0, &hash, || {
        let output = command(&installer).arg(if repair { "repair" } else { "install" }).arg("--discord").arg(&places.discord)
            .output().map_err(|e| format!("Could not start the verified installer: {e}"))?;
        if !output.status.success() { return Err("The installer reported a failure. The update was not marked as installed; try Repair or consult the installer".into()); }
        Ok(())
    })
}

fn finish(release: &Release, root: &Path, discord: &Path, work: &Path, hash: &str, execute: impl FnOnce() -> Result<(), String>) -> Result<String, String> {
    execute()?;
    let state = serde_json::json!({"tag": release.tag, "published": release.published, "sha256": hash});
    let fresh = work.join("installed.json");
    fs::write(&fresh, state.to_string()).and_then(|()| fs::rename(&fresh, record(root, discord)))
        .map_err(|_| "Snowcord was installed, but its update record could not be saved. Check again before starting")?;
    Ok(format!("Installed {}. Press Start Discord when you're ready", release.tag))
}

/// The already-verified download is swapped beside the current executable. Never runs an installer.
pub fn launcher_update(discord: &Path) -> Result<String, String> {
    let release = check(discord)?.launcher_asset.ok_or("This launcher is already up to date")?;
    let root = root()?;
    let _lock = Lock::new(&root)?;
    let work = Work::new(&root)?;
    let (fresh, _) = prepare(&release, &work.0, download)?;
    let current = env::current_exe().map_err(|e| e.to_string())?;
    replace_launcher(&current, &fresh, || command(&current).spawn().map(|_| ()).map_err(|e| e.to_string()))?;
    Ok(format!("Launcher updated to {} and reopening", release.tag))
}

fn replace_launcher(current: &Path, verified: &Path, start: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    use std::io::{self, Write};
    let parent = current.parent().ok_or("The launcher folder is unavailable")?;
    let fresh = parent.join(format!(".snowcord-new-{}.exe", std::process::id()));
    let backup = parent.join(format!(".snowcord-old-{}.exe", std::process::id()));
    if backup.exists() { return Err("A previous launcher backup already exists. Reopen the launcher before retrying".into()); }
    let mut output = fs::OpenOptions::new().write(true).create_new(true).open(&fresh)
        .map_err(|_| "The launcher folder is not writable. Move the launcher into a folder you own before updating")?;
    let copied = fs::File::open(verified).and_then(|mut source| io::copy(&mut source, &mut output)).and_then(|_| output.flush()).and_then(|_| output.sync_all());
    drop(output);
    if let Err(why) = copied { let _ = fs::remove_file(&fresh); return Err(format!("Could not stage the launcher: {why}")); }
    if let Err(why) = fs::rename(current, &backup) { let _ = fs::remove_file(&fresh); return Err(format!("Could not move the old launcher aside: {why}")); }
    if let Err(why) = fs::rename(&fresh, current) {
        let restored = fs::rename(&backup, current);
        let _ = fs::remove_file(&fresh);
        return Err(format!("Could not replace the launcher: {why}. Old launcher restored: {}", restored.is_ok()));
    }
    if let Err(why) = start() {
        let moved = fs::rename(current, &fresh);
        let restored = if moved.is_ok() { fs::rename(&backup, current).is_ok() } else { false };
        if moved.is_ok() { let _ = fs::remove_file(&fresh); }
        return Err(format!("Could not reopen the updated launcher: {why}. Old launcher restored: {restored}"));
    }
    Ok(())
}

struct Lock(PathBuf);
impl Lock {
    fn new(root: &Path) -> Result<Self, String> {
        let path = root.join("applying.lock");
        fs::create_dir(&path).map_err(|_| "Another launcher is applying an update. If it crashed, close every launcher and remove %LOCALAPPDATA%\\Snowcord\\updates\\applying.lock")?;
        Ok(Self(path))
    }
}
impl Drop for Lock { fn drop(&mut self) { let _ = fs::remove_dir(&self.0); } }

#[cfg(test)]
mod tests {
    use super::*;
    fn release(tag: &str, pre: bool, date: &str) -> Value {
        serde_json::json!({"tag_name":tag,"draft":false,"prerelease":pre,"published_at":date,"assets":[{
            "name":INSTALLER,"state":"uploaded","size":3,"digest":format!("sha256:{}", "a".repeat(64)),"browser_download_url":asset_url(tag,INSTALLER)}]})
    }
    #[test]
    fn selects_newest_stable_not_preview_or_draft() {
        let mut draft=release("draft",false,"2026-12-30T00:00:00Z"); draft["draft"]=true.into();
        let parsed=parse(&serde_json::to_vec(&vec![release("preview",true,"2026-12-29T00:00:00Z"),release("old",false,"2026-12-25T00:00:00Z"),draft,release("new",false,"2026-12-28T00:00:00Z")]).unwrap()).unwrap();
        assert_eq!(parsed.client.unwrap().tag,"new");
        assert!(parse(b"[]").unwrap().client.is_none());
    }
    #[test]
    fn refuses_foreign_assets_missing_hashes_and_unsafe_tags() {
        let mut value=release("new",false,"2026-12-28T00:00:00Z");
        value["assets"][0]["browser_download_url"]="https://evil.example/installer.exe".into();
        assert!(parse(&serde_json::to_vec(&vec![value]).unwrap()).is_err());
        let mut value=release("new",false,"2026-12-28T00:00:00Z"); value["assets"][0]["digest"]=Value::Null;
        assert!(parse(&serde_json::to_vec(&vec![value]).unwrap()).is_err());
        for tag in ["../escape","x/y","x%2fy","", "x..y"] {assert!(!tag_ok(tag));}
    }
    #[test]
    fn launcher_updates_are_verified_and_separate() {
        let mut item=release("launcher-v99.0.0",false,"2026-12-28T00:00:00Z"); item["assets"][0]["name"]="Snowcord.Launcher.exe".into(); item["assets"][0]["browser_download_url"]=asset_url("launcher-v99.0.0","Snowcord.Launcher.exe").into();
        let parsed=parse(&serde_json::to_vec(&vec![item]).unwrap()).unwrap();
        assert!(parsed.client.is_none()); assert_eq!(parsed.launcher.unwrap().0,"launcher-v99.0.0"); assert_eq!(parsed.launcher_asset.unwrap().name,"Snowcord.Launcher.exe");
        assert!(version("0.4.0-extra").is_none());
    }
    #[test]
    fn rejects_corruption_before_execution_and_accepts_matching_payload() {
        let root=env::temp_dir().join(format!("snowcord-update-test-{}",std::process::id()));
        let work=Work::new(&root).unwrap();
        let mut item=parse(&serde_json::to_vec(&vec![release("test",false,"2026-12-28T00:00:00Z")]).unwrap()).unwrap().client.unwrap();
        let fetch=|_: &str, _:u64, path:&Path| fs::write(path,b"MZx").map_err(|e|e.to_string());
        assert!(prepare(&item,&work.0,fetch).is_err());
        item.digest=Some(format!("{:x}",Sha256::digest(b"MZx")));
        assert!(prepare(&item,&work.0,fetch).is_ok());
        item.size=4; assert!(prepare(&item,&work.0,fetch).is_err());
        drop(work); let _=fs::remove_dir(root);
    }
    #[test]
    fn checksum_requires_one_exact_filename() {
        let hash="b".repeat(64);
        assert_eq!(checksum(&format!("{hash}  {INSTALLER}\n")).unwrap(),hash);
        assert!(checksum(&format!("{hash}  other.exe")).is_err());
        assert!(checksum(&format!("{hash}  {INSTALLER}\n{hash}  {INSTALLER}")).is_err());
    }

    #[test]
    fn failed_install_does_not_advance_the_record_and_lock_is_exclusive() {
        let root=env::temp_dir().join(format!("snowcord-update-record-test-{}",std::process::id()));
        let work=Work::new(&root).unwrap();
        let lock=Lock::new(&root).unwrap(); assert!(Lock::new(&root).is_err()); drop(lock);
        let discord=Path::new(r"C:\MockDiscord");
        let item=parse(&serde_json::to_vec(&vec![release("test",false,"2026-12-28T00:00:00Z")]).unwrap()).unwrap().client.unwrap();
        fs::write(record(&root,discord),b"{\"tag\":\"old\"}").unwrap();
        assert!(finish(&item,&root,discord,&work.0,"hash",||Err("mock installation failure".into())).is_err());
        assert_eq!(saved(&root,discord).unwrap()["tag"],"old");
        finish(&item,&root,discord,&work.0,"hash",||Ok(())).unwrap();
        assert_eq!(saved(&root,discord).unwrap()["tag"],"test");
        fs::remove_file(record(&root,discord)).unwrap(); drop(work); let _=fs::remove_dir(root);
    }

    #[test]
    fn download_failure_and_checksum_fallback_are_handled() {
        let root=env::temp_dir().join(format!("snowcord-update-fallback-test-{}",std::process::id()));
        let work=Work::new(&root).unwrap();
        let mut item=parse(&serde_json::to_vec(&vec![release("test",false,"2026-12-28T00:00:00Z")]).unwrap()).unwrap().client.unwrap();
        assert!(prepare(&item,&work.0,|_,_,_|Err("mock offline".into())).is_err());
        item.digest=None; item.sums=Some(asset_url("test","SHA256SUMS.txt"));
        let hash=format!("{:x}",Sha256::digest(b"MZx"));
        let outcome=prepare(&item,&work.0,|url,_,path| {
            let bytes=if url.ends_with(".txt") {format!("{hash}  {INSTALLER}\n").into_bytes()} else {b"MZx".to_vec()};
            fs::write(path,bytes).map_err(|e|e.to_string())
        });
        assert!(outcome.is_ok()); drop(work); let _=fs::remove_dir(root);
    }
    #[test]
    fn launcher_swap_keeps_backup_and_rolls_back_on_reopen_failure() {
        let root=env::temp_dir().join(format!("snowcord-swap-test-{}",std::process::id()));
        let work=Work::new(&root).unwrap();
        let current=work.0.join("launcher.exe"); let payload=work.0.join("verified.exe");
        fs::write(&current,b"MZold").unwrap(); fs::write(&payload,b"MZnew").unwrap();
        assert!(replace_launcher(&current,&payload,||Err("mock spawn failure".into())).is_err());
        assert_eq!(fs::read(&current).unwrap(),b"MZold");
        replace_launcher(&current,&payload,||Ok(())).unwrap();
        assert_eq!(fs::read(&current).unwrap(),b"MZnew");
        assert_eq!(fs::read(work.0.join(format!(".snowcord-old-{}.exe",std::process::id()))).unwrap(),b"MZold");
        assert!(replace_launcher(&current,&payload,||Ok(())).is_err());
        drop(work); let _=fs::remove_dir(root);
    }

}
