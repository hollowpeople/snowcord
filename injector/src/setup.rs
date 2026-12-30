//! Puts Snowcord into a Discord Phoenix folder and takes it out again.
//!
//! This is the setup of Equicord-2's `equicord-inject`, kept as it is but for the library coming out of this program
//! instead of a file beside it. Windows loads `version.dll` from Discord's own folder only once a flag in Discord's
//! program allows that, so installing sets that flag and keeps a record to put it back.

#[path = "../../engine/crates/equicord-loader/src/patches/repatch/load_config.rs"]
pub mod load_config;
#[path = "../../engine/crates/equicord-loader/src/patches/repatch/packaging.rs"]
pub mod packaging;

use load_config::{DependentFlags, FileOffset, SavedFlags};

#[derive(Debug)]
pub enum SetupError {
    NotInstalled(std::path::PathBuf),
    DiscordMissing(std::path::PathBuf),
    Branded,
    Foreign(std::path::PathBuf),
    Packaging(packaging::PackagingError),
    LoadFlagsNotFound(std::path::PathBuf),
    ExeNotWritable(std::path::PathBuf, std::io::Error),
    ExeWrite(std::path::PathBuf, std::io::Error),
    Write(&'static str, std::io::Error),
}

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            SetupError::DiscordMissing(path) => write!(f, "Discord Phoenix not found at {}", path.display()),
            SetupError::Branded => write!(f, "Equicord is installed here with a name or icon of its own. Uninstall Equicord first"),
            SetupError::Foreign(path) => write!(f, "Another mod is already in this Discord ({}). Uninstall it first", path.display()),
            SetupError::NotInstalled(app) => write!(f, "Discord Phoenix is not installed at {}", app.display()),
            SetupError::Packaging(packaging::PackagingError::Missing(path)) => {
                write!(f, "{} is missing. Update or reinstall Discord Phoenix", path.display())
            }
            SetupError::Packaging(err) => write!(f, "{err}"),
            SetupError::LoadFlagsNotFound(exe) => {
                write!(f, "couldn't locate DependentLoadFlags in {}", exe.display())
            }
            SetupError::ExeNotWritable(exe, err) => write!(
                f,
                "couldn't open {} for writing ({err}). Close Discord Phoenix if it is running. Nothing was changed",
                exe.display()
            ),
            SetupError::ExeWrite(exe, err) => write!(f, "couldn't write {}: {err}", exe.display()),
            SetupError::Write(what, err) => write!(f, "couldn't write {what}: {err}"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Installed {
    Patched { from: DependentFlags, to: DependentFlags },
    AlreadyAllowsAppDir,
}

impl std::fmt::Display for Installed {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Installed::Patched { from, to } => write!(f, "DependentLoadFlags {:#06x} -> {:#06x}", from.0, to.0),
            Installed::AlreadyAllowsAppDir => write!(f, "DependentLoadFlags already allows the app dir"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Uninstalled {
    Restored(DependentFlags),
    OtherFlags {
        exe: std::path::PathBuf,
        flags: DependentFlags,
    },
    OtherBuild {
        exe: std::path::PathBuf,
    },
    NoRecord,
}

impl std::fmt::Display for Uninstalled {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Uninstalled::Restored(flags) => write!(f, "restored DependentLoadFlags to {:#06x}", flags.0),
            Uninstalled::OtherFlags { exe, flags } => write!(
                f,
                "{} has other DependentLoadFlags ({:#06x}) than the install wrote, left its DependentLoadFlags alone",
                exe.display(),
                flags.0
            ),
            Uninstalled::OtherBuild { exe } => write!(
                f,
                "{} is not the build that was patched, left its DependentLoadFlags alone",
                exe.display()
            ),
            Uninstalled::NoRecord => write!(f, "no install record, left DependentLoadFlags as it is"),
        }
    }
}

pub fn phoenix_exe(app: &std::path::Path) -> Result<std::path::PathBuf, SetupError> {
    if !app.is_dir() {
        return Err(SetupError::NotInstalled(app.to_owned()));
    }
    let exe = packaging::runtime_executable(app).map_err(SetupError::Packaging)?;
    if !exe.is_file() {
        return Err(SetupError::DiscordMissing(exe));
    }
    Ok(exe)
}

impl SavedFlags {
    fn same_place(&self, now: &load_config::LoadFlags) -> bool {
        self.offset == now.offset && self.build.is_none_or(|build| build == now.build)
    }

    fn was_patched_into(&self, now: &load_config::LoadFlags) -> bool {
        self.same_place(now) && !self.value.allows_app_dir() && now.value == self.value.with_app_dir()
    }
}

fn open_for_patching(exe: &std::path::Path) -> Result<std::fs::File, SetupError> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(exe)
        .map_err(|err| SetupError::ExeNotWritable(exe.to_owned(), err))
}

fn write_flags(
    exe: &std::path::Path,
    file: &mut std::fs::File,
    offset: FileOffset,
    val: DependentFlags,
) -> Result<(), SetupError> {
    use std::io::{Seek, SeekFrom, Write};
    file.seek(SeekFrom::Start(offset.0))
        .and_then(|_| file.write_all(&val.0.to_le_bytes()))
        .and_then(|()| file.sync_all())
        .map_err(|err| SetupError::ExeWrite(exe.to_owned(), err))
}

fn remove_if_present(path: &std::path::Path, what: &'static str) -> Result<(), SetupError> {
    match std::fs::remove_file(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(SetupError::Write(what, err)),
        _ => Ok(()),
    }
}

/// Leaves another mod's files alone.
fn guard(app: &std::path::Path) -> Result<(), SetupError> {
    if app.join(load_config::BRANDING_RECORD).exists() {
        return Err(SetupError::Branded);
    }
    let there = app.join("version.dll");
    match std::fs::read(&there) {
        Ok(bytes) if !is_snowcord(&bytes) => Err(SetupError::Foreign(there)),
        _ => Ok(()),
    }
}

/// Whether a version.dll is some version of Snowcord's.
pub fn is_snowcord(bytes: &[u8]) -> bool {
    bytes.windows(MARK.len()).any(|part| part == MARK)
}

/// The name of its settings section, which every version of Snowcord's holds.
pub const MARK: &[u8] = b"Snowcord Settings";

pub fn install(
    app: &std::path::Path,
    loader: &[u8],
) -> Result<Installed, SetupError> {
    let exe = phoenix_exe(app)?;
    let flags = load_config::load_flags(&exe).ok_or_else(|| SetupError::LoadFlagsNotFound(exe.clone()))?;
    let val = flags.value;
    let mut patching = open_for_patching(&exe)?;
    guard(app)?;
    let staged = app.join("version.dll.new");
    std::fs::write(&staged, loader)
        .and_then(|()| std::fs::rename(&staged, app.join("version.dll")))
        .map_err(|err| {
            let _ = std::fs::remove_file(&staged);
            SetupError::Write("version.dll", err)
        })?;
    if val.allows_app_dir() {
        return Ok(Installed::AlreadyAllowsAppDir);
    }
    std::fs::write(app.join(load_config::RECORD), flags.record())
        .map_err(|err| SetupError::Write(load_config::RECORD, err))?;
    let patched = val.with_app_dir();
    write_flags(&exe, &mut patching, flags.offset, patched)?;
    Ok(Installed::Patched { from: val, to: patched })
}

pub fn uninstall(app: &std::path::Path) -> Result<Option<Uninstalled>, SetupError> {
    let exe = phoenix_exe(app)?;
    let bak = app.join(load_config::RECORD);
    let saved = std::fs::read_to_string(&bak)
        .ok()
        .and_then(|text| SavedFlags::parse(&text));
    let mut patching = open_for_patching(&exe)?;
    guard(app)?;
    remove_if_present(&app.join("version.dll"), "version.dll")?;
    let outcome = if let Some(saved) = saved {
        match load_config::load_flags(&exe) {
            Some(now) if saved.was_patched_into(&now) => {
                write_flags(&exe, &mut patching, now.offset, saved.value)?;
                Some(Uninstalled::Restored(saved.value))
            }
            Some(now) if (now.offset, now.value) == (saved.offset, saved.value) => None,
            Some(now) if saved.same_place(&now) => Some(Uninstalled::OtherFlags { exe, flags: now.value }),
            Some(_) => Some(Uninstalled::OtherBuild { exe }),
            None => return Err(SetupError::LoadFlagsNotFound(exe)),
        }
    } else if load_config::load_flags(&exe).is_some_and(|now| now.value.allows_app_dir()) {
        Some(Uninstalled::NoRecord)
    } else {
        None
    };
    remove_if_present(&bak, load_config::RECORD)?;
    Ok(outcome)
}
