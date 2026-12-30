//! Puts Snowcord into Discord Phoenix, takes it out and starts it.
//!
//! Snowcord is one library that Discord itself loads, so it is there however Discord is started.
//! `setup` puts it in; this finds the folders, closes and starts Discord, and clears away what the
//! Snowcord that ran on Sunbird left behind.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

use crate::setup::{self, load_config, packaging};

include!(concat!(env!("OUT_DIR"), "/runtime.rs"));

/// Every plugin that the Snowcord on Sunbird installed holds this, so clearing up never deletes someone else's.
const OLD_MARK: &[u8] = b"\"author\":\"phoenix-commands\"";
/// The folders Discord keeps its channels in, besides the one Phoenix has on its own.
const CHANNELS: [&str; 4] = ["Discord", "DiscordPTB", "DiscordCanary", "DiscordDevelopment"];

#[derive(Clone)]
pub struct Places {
    pub discord: PathBuf,
    local: PathBuf,
    /// Tests leave the shortcuts alone.
    shortcuts: bool,
}

/// What is in place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Held {
    #[default]
    Missing,
    /// Another version, or Discord updated itself and no longer loads it.
    Outdated,
    Current,
    /// Another mod has the file.
    Foreign,
}

impl Held {
    /// Whether there is nothing left to install or update.
    pub fn whole(self) -> bool {
        self == Self::Current
    }

    pub fn some(self) -> bool {
        matches!(self, Self::Current | Self::Outdated)
    }
}

impl Places {
    /// A display-only target; the preview never inspects the installed Discord.
    pub fn preview() -> Self {
        Self { discord: PathBuf::from(r"C:\Apps\DiscordPhoenix"), local: PathBuf::new(), shortcuts: false }
    }

    /// `discord` is the folder the user named, if any.
    pub fn new(discord: Option<PathBuf>) -> Result<Self, String> {
        let local = env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or("This runs on Windows only")?;
        Ok(Self { discord: discord.unwrap_or_else(|| usual(&local)), local, shortcuts: true })
    }

    /// The same, for a folder the user named.
    pub fn with(&self, discord: PathBuf) -> Self {
        Self { discord, ..self.clone() }
    }

    /// The folder of Discord's program: `app` in Phoenix's own folder, the newest `phoenix-…` in a channel's, or the
    /// named folder itself.
    pub fn app(&self) -> PathBuf {
        let own = self.discord.join("app");
        if own.join(packaging::PACKAGING).is_file() {
            return own;
        }
        newest(&self.discord).unwrap_or_else(|| if self.discord.join(packaging::PACKAGING).is_file() { self.discord.clone() } else { own })
    }

    pub fn exe(&self) -> PathBuf {
        let app = self.app();
        packaging::runtime_executable(&app).unwrap_or_else(|_| app.join("Discord.exe"))
    }

    pub fn found(&self) -> bool {
        setup::phoenix_exe(&self.app()).is_ok()
    }

    pub fn held(&self) -> Held {
        let app = self.app();
        let Ok(bytes) = fs::read(app.join("version.dll")) else { return Held::Missing };
        if bytes.len() == RUNTIME_SIZE && hash(&bytes) == RUNTIME_HASH {
            let loads = load_config::load_flags(&self.exe()).is_some_and(|flags| flags.value.allows_app_dir());
            return if loads { Held::Current } else { Held::Outdated };
        }
        if setup::is_snowcord(&bytes) { Held::Outdated } else { Held::Foreign }
    }

    /// Windows refuses to open a running program for writing.
    pub fn running(&self) -> bool {
        self.found() && fs::OpenOptions::new().write(true).open(self.exe()).is_err_and(|err| err.raw_os_error() == Some(32))
    }

    fn check(&self) -> Result<(), String> {
        if self.found() { Ok(()) } else { Err(format!("Discord Phoenix isn't in {}", self.discord.display())) }
    }

    /// Puts Snowcord in, or this version of it. With `again`, also when it is there already.
    /// Discord has to be closed, since its program can't change while it runs.
    pub fn install(&self, again: bool) -> Result<String, String> {
        self.check()?;
        let held = self.held();
        let mut said = if held.whole() && !again {
            format!("Snowcord and its {PLUGINS} plugins are already up to date")
        } else {
            let runtime = miniz_oxide::inflate::decompress_to_vec_with_limit(RUNTIME, RUNTIME_SIZE).ok().filter(|bytes| hash(bytes) == RUNTIME_HASH).ok_or("This installer is damaged. Download it again")?;
            setup::install(&self.app(), &runtime).map_err(|err| self.explain(&err))?;
            match held {
                Held::Missing | Held::Foreign => format!("Installed Snowcord with {PLUGINS} plugins"),
                Held::Outdated => format!("Updated Snowcord. It has {PLUGINS} plugins"),
                Held::Current => format!("Repaired Snowcord. It has {PLUGINS} plugins"),
            }
        };
        self.sweep();
        // The licence asks that whoever gets the program can get its source too.
        let home = self.home();
        fs::create_dir_all(&home)
            .and_then(|()| fs::write(home.join("source.tar.gz"), SOURCE))
            .and_then(|()| fs::write(home.join("snowcord.ico"), include_bytes!("../assets/snowcord.ico")))
            .map_err(|err| format!("Snowcord is in, but its source and icon couldn't be written: {err}"))?;
        #[cfg(feature = "bundle-launcher")]
        if let Err(why) = crate::updates::install_launcher(&self.app_launcher(), include_bytes!("../../dist/Snowcord Launcher.exe")) {
            said.push_str(&format!(". {why}"));
        }
        let old = self.clear_old()?;
        if self.shortcuts && self.make_shortcuts(true, "", RUN_KEY).is_err() {
            said.push_str(". The shortcut couldn't be made, so start Discord as you always do");
        }
        if old {
            said.push_str(". The Snowcord that needed Sunbird is gone, and what started it starts this one");
        }
        Ok(said)
    }

    fn explain(&self, err: &setup::SetupError) -> String {
        match err {
            setup::SetupError::ExeNotWritable(..) if self.running() => "Close Discord first. Nothing was changed".to_owned(),
            err => {
                let text = err.to_string();
                text[..1].to_uppercase() + &text[1..]
            }
        }
    }

    /// Where Snowcord keeps its settings and log.
    fn home(&self) -> PathBuf {
        self.local.join("Snowcord")
    }

    /// Removes libraries that an update moved aside, except one that is still in use.
    fn sweep(&self) {
        for file in fs::read_dir(self.app()).into_iter().flatten().flatten() {
            if file.file_name().to_string_lossy().starts_with("version.dll.old-") {
                let _ = fs::remove_file(file.path());
            }
        }
    }

    /// Takes out the runtime and the plugins of the Snowcord that ran on Sunbird. Sunbird's own stay.
    fn clear_old(&self) -> Result<bool, String> {
        let home = self.local.join("Legalcord");
        let mut gone = false;
        for file in fs::read_dir(&home).into_iter().flatten().flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            // The first Snowcord's own launcher. It takes the shortcuts back whenever it is opened, but while it is open
            // Windows keeps it, and a later install takes it out.
            if name.starts_with("legalcord.exe") {
                let _ = fs::remove_file(file.path());
                continue;
            }
            if name == "phoenix.dll" || name.starts_with("phoenix.old") || ["source.tar.gz", "snowcord.ico", "legalcord.ico"].contains(&name.as_str()) {
                fs::remove_file(file.path()).map_err(|err| format!("Snowcord is in, but the old {name} couldn't be removed: {err}"))?;
                gone |= name == "phoenix.dll";
            }
        }
        let _ = fs::remove_file(self.private());
        // These only go when nothing else is in them.
        let _ = fs::remove_dir(home.join("dependencies"));
        let _ = fs::remove_dir(&home);
        for file in fs::read_dir(self.discord.join("sunbird").join("plugins")).into_iter().flatten().flatten() {
            let path = file.path();
            if path.extension().is_some_and(|kind| kind == "wasm") && fs::read(&path).is_ok_and(|bytes| holds(&bytes, OLD_MARK)) {
                fs::remove_file(&path).map_err(|err| format!("Snowcord is in, but the old {} couldn't be removed: {err}", path.display()))?;
                gone = true;
            }
        }
        Ok(gone)
    }

    /// Makes the shortcut Snowcord, in the Start menu and on the desktop, or with `make` off removes it. It starts
    /// Discord, which has a fixed place only in Phoenix's own folder. Shortcuts, pins and the start with Windows that
    /// went to the old Snowcord, through its own launcher or Sunbird's, then start Discord itself. `folder` stands in for the real
    /// folders in tests.
    #[cfg(windows)]
    fn make_shortcuts(&self, make: bool, folder: &str, run: &str) -> io::Result<()> {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        // Everything that varies comes in through the environment, so nothing in a path is run.
        const SCRIPT: &str = r#"$ErrorActionPreference = 'Stop'
$shell = New-Object -ComObject WScript.Shell
$places = if ($env:SC_FOLDER) { @($env:SC_FOLDER) } else { @([Environment]::GetFolderPath('Programs'), [Environment]::GetFolderPath('DesktopDirectory')) }
$pins = if ($env:SC_FOLDER) { @() } else { @(Join-Path $env:APPDATA 'Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar') }
foreach ($folder in $places) {
    if (-not $folder -or -not (Test-Path -LiteralPath $folder)) { continue }
    foreach ($name in 'Legalcord', 'Legalcord (no plugins)', 'Legalcord (access gate only)', 'Snow Phoenix', 'Snowcord') {
        $file = Join-Path $folder ($name + '.lnk')
        if (-not (Test-Path -LiteralPath $file)) { continue }
        $target = $shell.CreateShortcut($file).TargetPath
        if ($target -in $env:SC_LAUNCHER, $env:SC_PRIVATE, $env:SC_FIRST, $env:SC_EXE) { Remove-Item -LiteralPath $file }
    }
    if ($env:SC_MAKE) {
        $link = $shell.CreateShortcut((Join-Path $folder 'Snowcord.lnk'))
        $link.TargetPath = $env:SC_EXE
        $link.Arguments = ''
        $link.WorkingDirectory = Split-Path $env:SC_EXE
        $link.IconLocation = $env:SC_ICON
        $link.Save()
    }
    $file = Join-Path $folder 'Snowcord Launcher.lnk'
    if ($env:SC_KEEP -and (Test-Path -LiteralPath $env:SC_APP -PathType Leaf)) {
        $link = $shell.CreateShortcut($file)
        $link.TargetPath = $env:SC_APP
        $link.Arguments = '--open-discord "' + $env:SC_DISCORD + '"'
        $link.WorkingDirectory = Split-Path $env:SC_APP
        $link.IconLocation = $env:SC_APP + ',0'
        $link.Save()
    } elseif (-not $env:SC_KEEP -and (Test-Path -LiteralPath $file)) { Remove-Item -LiteralPath $file }
}
foreach ($folder in $places + $pins) {
    if (-not $folder -or -not (Test-Path -LiteralPath $folder)) { continue }
    foreach ($file in Get-ChildItem -LiteralPath $folder -Filter '*.lnk') {
        $link = $shell.CreateShortcut($file.FullName)
        $first = $link.TargetPath -eq $env:SC_FIRST
        if (-not $first -and ($link.TargetPath -notin $env:SC_LAUNCHER, $env:SC_PRIVATE -or -not $link.Arguments.Contains($env:SC_OLD))) { continue }
        if ($link.IconLocation.StartsWith($env:SC_FIRST, 'OrdinalIgnoreCase')) { $link.IconLocation = $env:SC_EXE + ',0' }
        $link.TargetPath = $env:SC_EXE
        $link.Arguments = ''
        $link.WorkingDirectory = Split-Path $env:SC_EXE
        $link.Save()
    }
}
$starts = @{ Sunbird = '"' + $env:SC_LAUNCHER + '" "' + $env:SC_OLD + '"'; Legalcord = '"' + $env:SC_FIRST + '"'; Snowcord = '"' + $env:SC_FIRST + '"' }
foreach ($name in $starts.Keys) {
    $old = (Get-ItemProperty -LiteralPath $env:SC_RUN -ErrorAction SilentlyContinue).$name
    if (-not $old -or -not $old.StartsWith($starts[$name], 'OrdinalIgnoreCase')) { continue }
    $rest = $old.Substring($starts[$name].Length).Trim()
    if ($rest.StartsWith('-- ')) { $rest = $rest.Substring(3).Trim() }
    $new = (@(('"' + $env:SC_EXE + '"'), $rest) | Where-Object { $_ }) -join ' '
    Set-ItemProperty -LiteralPath $env:SC_RUN -Name $name -Value $new
}"#;
        let fixed = self.app() == self.discord.join("app");
        let done = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
            .env("SC_MAKE", if make && fixed { "1" } else { "" })
            .env("SC_EXE", self.exe())
            .env("SC_ICON", format!("{},0", self.home().join("snowcord.ico").display()))
            .env("SC_LAUNCHER", self.launcher())
            .env("SC_KEEP", if make { "1" } else { "" })
            .env("SC_APP", self.app_launcher())
            .env("SC_DISCORD", &self.discord)
            .env("SC_PRIVATE", self.private())
            .env("SC_FIRST", self.local.join("Legalcord").join("legalcord.exe"))
            .env("SC_OLD", self.local.join("Legalcord").join("phoenix.dll"))
            .env("SC_FOLDER", folder)
            .env("SC_RUN", run)
            .creation_flags(NO_WINDOW)
            .stdin(std::process::Stdio::null())
            .output()?;
        if done.status.success() { Ok(()) } else { Err(io::Error::other(String::from_utf8_lossy(&done.stderr).into_owned())) }
    }

    #[cfg(not(windows))]
    fn make_shortcuts(&self, _make: bool, _folder: &str, _run: &str) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }

    /// Where the installer puts Snowcord's own launcher.
    fn app_launcher(&self) -> PathBuf {
        self.home().join("Snowcord.Launcher.exe")
    }

    /// The copy of Sunbird that Snowcord 0.1.7 and 0.1.8 got for themselves.
    fn private(&self) -> PathBuf {
        self.local.join("Legalcord").join("dependencies").join("sunbird-0.8.8.exe")
    }

    /// Sunbird's launcher, which started the Snowcord before this one.
    fn launcher(&self) -> PathBuf {
        self.local.join("Sunbird").join("sunbird.exe")
    }

    /// Takes Snowcord out and leaves its settings, for when it comes back.
    pub fn uninstall(&self) -> Result<String, String> {
        self.check()?;
        let there = self.held().some() || self.app().join(load_config::RECORD).exists();
        if there {
            setup::uninstall(&self.app()).map_err(|err| self.explain(&err))?;
            self.sweep();
        }
        let old = self.clear_old()?;
        if self.shortcuts {
            let _ = self.make_shortcuts(false, "", RUN_KEY);
        }
        // Stays when it is what runs this.
        let _ = fs::remove_file(self.app_launcher());
        let _ = fs::remove_file(self.home().join("source.tar.gz"));
        let _ = fs::remove_file(self.home().join("snowcord.ico"));
        Ok(if there || old { format!("Removed Snowcord. Its settings stay in {}", self.home().display()) } else { "There was nothing to remove".to_owned() })
    }

    /// Closes Discord when it is open, and says whether it was.
    pub fn quit(&self) -> Result<bool, String> {
        if !self.running() {
            return Ok(false);
        }
        close(&self.exe()).map_err(|err| format!("Couldn't close Discord: {err}"))?;
        let mut waited = 0;
        while self.running() {
            if waited == 50 {
                return Err("Discord didn't close. Quit it from its icon by the clock, then try again".to_owned());
            }
            waited += 1;
            thread::sleep(Duration::from_millis(100));
        }
        thread::sleep(Duration::from_secs(2));
        Ok(true)
    }

    /// Starts Discord, closing it first when it is open.
    pub fn launch(&self) -> Result<String, String> {
        self.check()?;
        self.quit()?;
        Command::new(self.exe()).current_dir(self.app()).spawn().map_err(|err| format!("Couldn't start Discord: {err}"))?;
        Ok("Starting Discord. Your plugins are in Settings, under Snowcord Settings".to_owned())
    }

    pub fn status(&self) -> String {
        format!(
            "Discord Phoenix: {}{}\nSnowcord:        {}\nPlugins:         {PLUGINS} in this version",
            if self.found() { "found" } else { "not found" },
            if self.running() { ", open" } else { "" },
            match self.held() {
                Held::Missing => "not installed",
                Held::Outdated => "another version, or Discord updated itself",
                Held::Current => "installed",
                Held::Foreign => "another mod is installed",
            }
        )
    }
}

const RUN_KEY: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run";

/// Where Phoenix usually is: in a folder of its own, or in the folder of one of Discord's channels.
fn usual(local: &Path) -> PathBuf {
    let own = local.join("DiscordPhoenix");
    if own.join("app").is_dir() {
        return own;
    }
    CHANNELS.iter().map(|name| local.join(name)).find(|folder| newest(folder).is_some()).unwrap_or(own)
}

/// The newest `phoenix-1.2.3` in a channel's folder that has its program.
fn newest(folder: &Path) -> Option<PathBuf> {
    fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let version = name.strip_prefix("phoenix-")?.split('.').map(str::parse::<u32>).collect::<Result<Vec<_>, _>>().ok()?;
            let dir = entry.path();
            packaging::runtime_executable(&dir).is_ok_and(|exe| exe.is_file()).then_some((version, dir))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, dir)| dir)
}

/// FNV-1a over words of eight bytes, the same as `build.rs`'s. It tells versions apart, no more.
fn hash(bytes: &[u8]) -> u64 {
    bytes.chunks(8).fold(0xcbf2_9ce4_8422_2325, |hash, part| {
        let mut word = [0; 8];
        word[..part.len()].copy_from_slice(part);
        (hash ^ u64::from_le_bytes(word)).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
    })
}

pub(crate) fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

/// Ends the programs that run from `exe`, and no others of that name.
#[cfg(windows)]
fn close(exe: &Path) -> io::Result<()> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::{
            Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
            Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess},
        },
    };
    let exe = fs::canonicalize(exe)?;
    // SAFETY: the handles are checked and closed, and every buffer's true size is passed along.
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if all == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut more = Process32FirstW(all, &raw mut entry);
        let mut done = Ok(());
        while more != 0 {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
            if !process.is_null() {
                let mut path = [0u16; 1024];
                let mut len = path.len() as u32;
                let known = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &raw mut len) != 0;
                CloseHandle(process);
                if known && fs::canonicalize(OsString::from_wide(&path[..len as usize])).is_ok_and(|path| path == exe) {
                    let process = OpenProcess(PROCESS_TERMINATE, 0, entry.th32ProcessID);
                    if process.is_null() || TerminateProcess(process, 0) == 0 {
                        done = Err(io::Error::last_os_error());
                    }
                    if !process.is_null() {
                        CloseHandle(process);
                    }
                }
            }
            more = Process32NextW(all, &raw mut entry);
        }
        CloseHandle(all);
        done
    }
}

#[cfg(not(windows))]
fn close(_exe: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::setup::load_config::tests::{BUILD, SHIPPED_FLAGS, discord_exe};

    /// A pretend install under the temp folder, removed when dropped.
    struct Sandbox(PathBuf);

    fn build(folder: &Path, name: &str) {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join(name), discord_exe(BUILD, 0x3010, SHIPPED_FLAGS)).unwrap();
        fs::write(folder.join(packaging::PACKAGING), format!(r#"{{"runtime_executable": "{name}"}}"#)).unwrap();
    }

    impl Sandbox {
        fn new(name: &str) -> (Self, Places) {
            let root = env::temp_dir().join(format!("snowcord-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            build(&root.join("DiscordPhoenix/app"), "Discord.exe");
            let places = Places { discord: usual(&root), local: root.clone(), shortcuts: false };
            (Self(root), places)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn installs_updates_repairs_and_removes() {
        let (_sandbox, places) = Sandbox::new("cycle");
        let (dll, shipped) = (places.app().join("version.dll"), fs::read(places.exe()).unwrap());
        assert_eq!(places.held(), Held::Missing);
        assert_eq!(places.install(false).unwrap(), format!("Installed Snowcord with {PLUGINS} plugins"));
        assert!(places.held().whole() && places.home().join("source.tar.gz").is_file());
        assert_eq!(fs::read(&dll).unwrap().len(), RUNTIME_SIZE);
        assert_ne!(fs::read(places.exe()).unwrap(), shipped);
        assert_eq!(places.install(false).unwrap(), format!("Snowcord and its {PLUGINS} plugins are already up to date"));
        assert_eq!(places.install(true).unwrap(), format!("Repaired Snowcord. It has {PLUGINS} plugins"));
        fs::write(&dll, [b"older ", setup::MARK].concat()).unwrap();
        fs::write(places.app().join("version.dll.old-1"), "aside").unwrap();
        assert_eq!(places.held(), Held::Outdated);
        assert_eq!(places.install(false).unwrap(), format!("Updated Snowcord. It has {PLUGINS} plugins"));
        assert!(!places.app().join("version.dll.old-1").exists());
        fs::write(places.home().join("settings.json"), "{}").unwrap();
        assert!(places.uninstall().unwrap().starts_with("Removed Snowcord. Its settings stay in "));
        assert_eq!(fs::read(places.exe()).unwrap(), shipped);
        let left: Vec<_> = fs::read_dir(places.app()).unwrap().map(|file| file.unwrap().file_name()).collect();
        assert_eq!(left.len(), 2, "{left:?}");
        assert!(places.home().join("settings.json").is_file());
        assert_eq!(places.uninstall().unwrap(), "There was nothing to remove");
        assert!(!places.running());
    }

    #[test]
    fn a_discord_that_updated_itself_gets_it_again() {
        let (_sandbox, places) = Sandbox::new("updated");
        places.install(false).unwrap();
        fs::write(places.exe(), discord_exe(BUILD + 1, 0x3010, SHIPPED_FLAGS)).unwrap();
        assert_eq!(places.held(), Held::Outdated);
        places.install(false).unwrap();
        assert!(places.held().whole());
    }

    #[test]
    fn leaves_other_mods_alone() {
        let (_sandbox, places) = Sandbox::new("foreign");
        let (dll, shipped) = (places.app().join("version.dll"), fs::read(places.exe()).unwrap());
        fs::write(&dll, "someone else's").unwrap();
        assert_eq!(places.held(), Held::Foreign);
        assert!(places.install(true).unwrap_err().contains("Another mod"));
        assert_eq!(places.uninstall().unwrap(), "There was nothing to remove");
        assert_eq!(fs::read(&dll).unwrap(), b"someone else's");
        assert_eq!(fs::read(places.exe()).unwrap(), shipped);
        fs::remove_file(&dll).unwrap();
        fs::write(places.app().join(load_config::BRANDING_RECORD), "EQB1").unwrap();
        assert!(places.install(false).unwrap_err().contains("Uninstall Equicord first"));
        assert!(!dll.exists());
    }

    #[test]
    fn finds_every_kind_of_folder() {
        let (sandbox, places) = Sandbox::new("folders");
        assert_eq!(places.app(), sandbox.0.join("DiscordPhoenix/app"));
        for version in ["phoenix-2.0.9", "phoenix-2.0.10", "phoenix-old"] {
            build(&sandbox.0.join("DiscordCanary").join(version), "DiscordCanary.exe");
        }
        fs::create_dir_all(sandbox.0.join("DiscordCanary/phoenix-9.0.0")).unwrap();
        let canary = places.with(sandbox.0.join("DiscordCanary"));
        assert!(canary.found());
        assert_eq!(canary.exe(), sandbox.0.join("DiscordCanary/phoenix-2.0.10/DiscordCanary.exe"));
        assert_eq!(places.with(canary.app()).exe(), canary.exe());
        fs::remove_dir_all(sandbox.0.join("DiscordPhoenix")).unwrap();
        assert_eq!(usual(&sandbox.0), sandbox.0.join("DiscordCanary"));
        assert!(places.install(false).unwrap_err().contains("Discord Phoenix isn't in"));
        assert!(places.launch().is_err() && places.uninstall().is_err());
        assert_eq!(places.held(), Held::Missing);
    }

    #[test]
    fn clears_only_its_own_old_files() {
        let (sandbox, places) = Sandbox::new("old");
        let (home, plugins) = (sandbox.0.join("Legalcord"), places.discord.join("sunbird/plugins"));
        for folder in [&home, &plugins] {
            fs::create_dir_all(folder).unwrap();
        }
        fs::write(home.join("phoenix.dll"), "old").unwrap();
        fs::write(home.join("legalcord.exe"), "old").unwrap();
        fs::create_dir_all(home.join("dependencies")).unwrap();
        fs::write(places.private(), "a copy of Sunbird").unwrap();
        fs::write(home.join("notes.txt"), "the user's").unwrap();
        fs::write(plugins.join("Ours.wasm"), OLD_MARK).unwrap();
        fs::write(plugins.join("Theirs.wasm"), "someone else's").unwrap();
        assert!(places.install(false).unwrap().contains("needed Sunbird is gone"));
        assert!(!home.join("phoenix.dll").exists() && !home.join("legalcord.exe").exists() && !home.join("dependencies").exists() && !plugins.join("Ours.wasm").exists());
        assert!(home.join("notes.txt").exists() && plugins.join("Theirs.wasm").exists());
        assert!(!places.install(false).unwrap().contains("Sunbird"));
    }

    #[test]
    fn keeps_a_launcher_unless_it_needs_sunbird() {
        let (_sandbox, places) = Sandbox::new("launcher");
        let app = places.app_launcher();
        let read = || fs::read(&app).unwrap();
        crate::updates::install_launcher(&app, b"new").unwrap();
        crate::updates::install_launcher(&app, b"older").unwrap();
        assert_eq!(read(), b"new");
        fs::write(&app, "0.6.1 with sunbird-windows-x86_64.exe").unwrap();
        crate::updates::install_launcher(&app, b"new").unwrap();
        assert_eq!(read(), b"new");
        assert!(!app.with_extension("old").exists());
    }

    #[test]
    fn carries_the_engine() {
        let runtime = miniz_oxide::inflate::decompress_to_vec_with_limit(RUNTIME, RUNTIME_SIZE).unwrap();
        assert!(PLUGINS > 400 && runtime.starts_with(b"MZ") && setup::is_snowcord(&runtime));
        assert_eq!(hash(&runtime), RUNTIME_HASH);
        for name in include_str!("../../excluded-plugins.txt").lines() {
            assert!(!holds(&runtime, format!("// @name {name}\n").as_bytes()), "{name}");
        }
    }

    /// Runs `script` with the test's folder, programs and registry key in its environment.
    #[cfg(windows)]
    fn shell(places: &Places, folder: &Path, run: &str, script: &str) -> String {
        let done = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("T_FOLDER", folder)
            .env("T_EXE", places.launcher())
            .env("T_OLD", places.local.join("Legalcord").join("phoenix.dll"))
            .env("T_RUN", run)
            .output()
            .unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8_lossy(&done.stdout).replace("\r\n", "\n").trim().to_owned()
    }

    #[cfg(windows)]
    #[test]
    fn moves_the_old_starts_over_and_leaves_sunbirds() {
        let (sandbox, places) = Sandbox::new("route");
        let folder = sandbox.0.join("links");
        fs::create_dir_all(&folder).unwrap();
        fs::create_dir_all(places.launcher().parent().unwrap()).unwrap();
        fs::write(places.launcher(), "").unwrap();
        let run = format!(r"HKCU:\Software\SnowcordTest-{}", std::process::id());
        let look = "$s = New-Object -ComObject WScript.Shell; foreach ($f in Get-ChildItem \"$env:T_FOLDER\\*.lnk\" | Sort-Object Name) { $l = $s.CreateShortcut($f.FullName); $f.BaseName + '=' + (Split-Path $l.TargetPath -Leaf) + $l.Arguments }; 'run=' + (Get-ItemProperty $env:T_RUN).Sunbird";
        shell(&places, &folder, &run, "$s = New-Object -ComObject WScript.Shell; $q = '\"' + $env:T_OLD + '\"'; foreach ($n in @('Legalcord',$env:T_EXE,$q),@('pinned',$env:T_EXE,$q),@('plain',$env:T_EXE,''),@('Snow Phoenix',\"$env:SystemRoot\\notepad.exe\",'')) { $l = $s.CreateShortcut(\"$env:T_FOLDER\\$($n[0]).lnk\"); $l.TargetPath = $n[1]; $l.Arguments = $n[2]; $l.Save() }; $null = New-Item $env:T_RUN -Force; Set-ItemProperty $env:T_RUN Sunbird ('\"' + $env:T_EXE + '\" ' + $q + ' -- --start-minimized')");
        let place = folder.display().to_string();
        let kept = format!("pinned=Discord.exe\nplain=sunbird.exe\nSnow Phoenix=notepad.exe\n{{}}run=\"{}\" --start-minimized", places.exe().display());
        for _ in 0..2 {
            places.make_shortcuts(true, &place, &run).unwrap();
            assert_eq!(shell(&places, &folder, &run, look), kept.replace("{}", "Snowcord=Discord.exe\n"));
        }
        places.make_shortcuts(false, &place, &run).unwrap();
        assert_eq!(shell(&places, &folder, &run, look), kept.replace("{}", ""));
        // Sunbird's own start with Windows stays as it is.
        shell(&places, &folder, &run, "Set-ItemProperty $env:T_RUN Sunbird ('\"' + $env:T_EXE + '\" -- --start-minimized')");
        places.make_shortcuts(true, &place, &run).unwrap();
        assert!(shell(&places, &folder, &run, look).ends_with(&format!("run=\"{}\" -- --start-minimized", places.launcher().display())));
        shell(&places, &folder, &run, "Remove-Item $env:T_RUN");
    }

    #[cfg(windows)]
    #[test]
    fn moves_the_first_launchers_starts_over() {
        let (sandbox, places) = Sandbox::new("first");
        let folder = sandbox.0.join("links");
        fs::create_dir_all(&folder).unwrap();
        let run = format!(r"HKCU:\Software\SnowcordTestFirst-{}", std::process::id());
        shell(&places, &folder, &run, "$first = Join-Path (Split-Path $env:T_OLD) 'legalcord.exe'; $s = New-Object -ComObject WScript.Shell; foreach ($n in 'Snowcord', 'Discord Phoenix', 'Legalcord (no plugins)') { $l = $s.CreateShortcut(\"$env:T_FOLDER\\$n.lnk\"); $l.TargetPath = $first; $l.IconLocation = \"$first,0\"; if ($n -like 'Legalcord*') { $l.Arguments = '--no-runtime' }; $l.Save() }; $null = New-Item $env:T_RUN -Force; Set-ItemProperty $env:T_RUN Legalcord ('\"' + $first + '\" -- --start-minimized')");
        places.make_shortcuts(true, &folder.display().to_string(), &run).unwrap();
        let look = "$s = New-Object -ComObject WScript.Shell; foreach ($f in Get-ChildItem \"$env:T_FOLDER\\*.lnk\" | Sort-Object Name) { $l = $s.CreateShortcut($f.FullName); $f.BaseName + '=' + (Split-Path $l.TargetPath -Leaf) + $l.Arguments + '|' + (Split-Path $l.IconLocation -Leaf) }; 'run=' + (Get-ItemProperty $env:T_RUN).Legalcord; Remove-Item $env:T_RUN";
        let want = format!("Discord Phoenix=Discord.exe|Discord.exe,0\nSnowcord=Discord.exe|snowcord.ico,0\nrun=\"{}\" --start-minimized", places.exe().display());
        assert_eq!(shell(&places, &folder, &run, look), want);
    }

    #[cfg(windows)]
    #[test]
    fn closes_only_the_program_from_that_folder() {
        let (sandbox, places) = Sandbox::new("close");
        let source = Path::new(&env::var_os("SystemRoot").unwrap()).join("System32/ping.exe");
        let other = sandbox.0.join("Discord.exe");
        fs::copy(&source, places.exe()).unwrap();
        fs::copy(&source, &other).unwrap();
        let start = |exe: &Path| Command::new(exe).args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let (mut ours, mut theirs) = (start(&places.exe()), start(&other));
        assert!(places.running());
        assert_eq!(places.install(false).unwrap_err(), "Close Discord first. Nothing was changed");
        assert_eq!(places.held(), Held::Missing);
        assert!(places.quit().unwrap());
        ours.wait().unwrap();
        assert!(theirs.try_wait().unwrap().is_none());
        theirs.kill().unwrap();
        theirs.wait().unwrap();
        assert!(!places.running() && !places.quit().unwrap());
    }
}
