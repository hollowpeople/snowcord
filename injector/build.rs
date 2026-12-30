//! Packs Snowcord's engine and its source, which the installer carries.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
    let (dll, source, plugins) = (dist.join("snowcord.dll"), dist.join("source.tar.gz"), Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/dist/plugins"));
    for file in [&dll, &source, &plugins] {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let bytes = fs::read(&dll).expect("dist/snowcord.dll is there; docs/BUILDING.md says how to build it");
    assert!(source.is_file(), "dist/source.tar.gz is there, the source of that engine");
    // The scripted plugins and the engine's own.
    let scripted = fs::read_dir(&plugins).expect("engine/dist/plugins is there").filter(|file| file.as_ref().is_ok_and(|file| file.path().extension().is_some_and(|kind| kind == "js"))).count();
    let out = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out).join("runtime.z"), miniz_oxide::deflate::compress_to_vec(&bytes, 6)).unwrap();
    let mut code = String::from("const RUNTIME: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/runtime.z\"));\n");
    writeln!(code, "const RUNTIME_SIZE: usize = {};", bytes.len()).unwrap();
    writeln!(code, "const RUNTIME_HASH: u64 = {};", hash(&bytes)).unwrap();
    // A short name for this version, as others show their commits.
    writeln!(code, "pub const RUNTIME_ID: &str = \"{:08x}\";", hash(&bytes) as u32).unwrap();
    writeln!(code, "pub const PLUGINS: usize = {scripted};").unwrap();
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
