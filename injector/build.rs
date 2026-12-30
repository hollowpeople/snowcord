//! Lists the packed plugins in `dist/plugins` and packs Snowcord's runtime, which the installer
//! carries.

use std::{env, fmt::Write, fs, path::Path};

/// Sunbird has its own plugin for this, and two would tell everything twice.
const LEFT_OUT: [&str; 1] = ["RelationshipNotifier"];

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist/plugins");
    // Sunbird's own, from the same source as the runtime.
    let sunbird = folder.with_file_name("sunbird");
    println!("cargo:rerun-if-changed=../excluded-plugins.txt");
    let excluded: Vec<&str> = include_str!("../excluded-plugins.txt").lines().collect();
    let mut names: Vec<(String, bool)> = Vec::new();
    for (folder, sunbird) in [(&folder, false), (&sunbird, true)] {
        println!("cargo:rerun-if-changed={}", folder.display());
        let files = fs::read_dir(folder).unwrap_or_else(|_| panic!("{} is there; docs/BUILDING.md says how to get it", folder.display()));
        names.extend(files.filter_map(|file| Some(file.ok()?.file_name().to_str()?.strip_suffix(".wasm")?.to_owned())).filter(|name| !LEFT_OUT.contains(&name.as_str()) && !excluded.contains(&name.as_str())).map(|name| (name, sunbird)));
    }
    names.sort_by_key(|(name, _)| name.to_lowercase());
    let mut list = String::from("pub const PLUGINS: &[Plugin] = &[\n");
    let mut plugins = 0_u64;
    for (name, own) in names {
        let file = if own { &sunbird } else { &folder }.join(format!("{name}.wasm"));
        println!("cargo:rerun-if-changed={}", file.display());
        plugins = plugins.rotate_left(1) ^ hash(&fs::read(&file).unwrap());
        writeln!(list, "    Plugin {{ name: {name:?}, sunbird: {own}, bytes: include_bytes!({:?}) }},", file.display().to_string()).unwrap();
    }
    list.push_str("];\n");
    let out = env::var("OUT_DIR").unwrap();
    // Windows Explorer reads the executable resource before the UI starts.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-env-changed=ZIG_EXE");
        println!("cargo:rerun-if-changed=assets/snowcord.ico");
        println!("cargo:rerun-if-changed=assets/snowcord.rc");
        let resource = Path::new(&out).join("snowcord.res");
        let zig = env::var_os("ZIG_EXE").unwrap_or_else(|| "zig".into());
        let status = std::process::Command::new(zig)
            .args(["rc", "--", "assets/snowcord.rc"])
            .arg(&resource)
            .status()
            .expect("Set ZIG_EXE or add Zig to PATH to compile the Windows icon");
        assert!(status.success(), "Failed to compile Snowcord icon");
        println!("cargo:rustc-link-arg-bins={}", resource.display());
    }
    let dist = folder.parent().unwrap();
    let (dll, source) = (dist.join("phoenix.dll"), dist.join("source.tar.gz"));
    for file in [&dll, &source] {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let bytes = fs::read(&dll).expect("dist/phoenix.dll is there, Snowcord's build of Sunbird's runtime");
    assert!(source.is_file(), "dist/source.tar.gz is there, the source of that runtime");
    fs::write(Path::new(&out).join("phoenix.z"), miniz_oxide::deflate::compress_to_vec(&bytes, 6)).unwrap();
    writeln!(list, "const RUNTIME: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/phoenix.z\"));").unwrap();
    writeln!(list, "const RUNTIME_SIZE: usize = {};", bytes.len()).unwrap();
    // Short names for this version, as others show their commits.
    writeln!(list, "pub const PLUGINS_ID: &str = \"{:08x}\";", plugins as u32).unwrap();
    writeln!(list, "pub const RUNTIME_ID: &str = \"{:08x}\";", hash(&bytes) as u32).unwrap();
    writeln!(list, "const RUNTIME_HASH: u64 = {};", hash(&bytes)).unwrap();
    writeln!(list, "const SOURCE: &[u8] = include_bytes!({:?});", source.display().to_string()).unwrap();
    fs::write(Path::new(&out).join("plugins.rs"), list).unwrap();
}

/// FNV-1a over words of eight bytes, the same as `places::hash`.
fn hash(bytes: &[u8]) -> u64 {
    bytes.chunks(8).fold(0xcbf2_9ce4_8422_2325, |hash, part| {
        let mut word = [0; 8];
        word[..part.len()].copy_from_slice(part);
        (hash ^ u64::from_le_bytes(word)).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
    })
}
