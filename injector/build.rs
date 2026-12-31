//! Packs Snowcord's engine and its source, which the installer carries.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
    let (dll, source, list) = (dist.join("snowcord.dll"), dist.join("source.tar.gz"), Path::new(env!("CARGO_MANIFEST_DIR")).join("../PLUGINS.md"));
    for file in [&dll, &source, &list] {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let bytes = fs::read(&dll).expect("dist/snowcord.dll is there; docs/BUILDING.md says how to build it");
    assert!(source.is_file(), "dist/source.tar.gz is there, the source of that engine");
    // The list counts the scripted plugins and the engine's own.
    let list = fs::read_to_string(&list).expect("PLUGINS.md is there");
    let count: usize = list.lines().find_map(|line| line.split_once(" plugins: ")?.0.parse().ok()).expect("PLUGINS.md says how many plugins there are");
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
    fs::write(Path::new(&out).join("runtime.z"), miniz_oxide::deflate::compress_to_vec(&bytes, 6)).unwrap();
    let mut code = String::from("const RUNTIME: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/runtime.z\"));\n");
    writeln!(code, "const RUNTIME_SIZE: usize = {};", bytes.len()).unwrap();
    writeln!(code, "const RUNTIME_HASH: u64 = {};", hash(&bytes)).unwrap();
    // A short name for this version, as others show their commits.
    writeln!(code, "pub const RUNTIME_ID: &str = \"{:08x}\";", hash(&bytes) as u32).unwrap();
    writeln!(code, "pub const PLUGINS: usize = {count};").unwrap();
    writeln!(code, "const SOURCE: &[u8] = include_bytes!({:?});", source.display().to_string()).unwrap();
    fs::write(Path::new(&out).join("runtime.rs"), code).unwrap();
}

/// FNV-1a over words of eight bytes, the same as `places::hash`.
fn hash(bytes: &[u8]) -> u64 {
    bytes.chunks(8).fold(0xcbf2_9ce4_8422_2325, |hash, part| {
        let mut word = [0; 8];
        word[..part.len()].copy_from_slice(part);
        (hash ^ u64::from_le_bytes(word)).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
    })
}
