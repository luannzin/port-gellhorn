//! Puts the icon and the version into port-gellhorn.exe, with the resource compiler of the Windows SDK (it is there
//! wherever Rust can link on Windows).

use std::path::{Path, PathBuf};

#[path = "src/mark.rs"]
mod mark;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/mark.rs");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let (icon, rc, res) = (out.join("icon.ico"), out.join("app.rc"), out.join("app.res"));
    std::fs::write(&icon, ico(&[16, 32, 48, 256])).unwrap();
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let text = format!(
        "1 ICON \"{}\"\n\
         1 VERSIONINFO FILEVERSION {numbers},0 PRODUCTVERSION {numbers},0\n\
         BEGIN\n BLOCK \"StringFileInfo\"\n BEGIN\n  BLOCK \"040904b0\"\n  BEGIN\n\
         VALUE \"FileDescription\", \"Port Gellhorn launcher\"\n\
         VALUE \"ProductName\", \"Port Gellhorn\"\n\
         VALUE \"FileVersion\", \"{version}\"\n\
         VALUE \"ProductVersion\", \"{version}\"\n\
         VALUE \"LegalCopyright\", \"GPL-3.0-or-later\"\n\
         END\n END\n BLOCK \"VarFileInfo\"\n BEGIN\n  VALUE \"Translation\", 0x409, 1200\n END\nEND\n",
        icon.display().to_string().replace('\\', "\\\\"),
        numbers = version.replace('.', ","),
    );
    std::fs::write(&rc, text).unwrap();
    let done = std::process::Command::new(resource_compiler()).arg("/nologo").arg("/fo").arg(&res).arg(&rc).status();
    assert!(done.is_ok_and(|s| s.success()), "rc.exe could not compile {}", rc.display());
    println!("cargo:rustc-link-arg-bins={}", res.display());
}

/// The newest `rc.exe` of the installed Windows SDKs.
fn resource_compiler() -> PathBuf {
    let kits =
        std::env::var_os("ProgramFiles(x86)").map(PathBuf::from).unwrap_or_default().join(r"Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|p: &PathBuf| Path::is_file(p))
        .collect();
    found.sort();
    found.pop().unwrap_or_else(|| "rc.exe".into())
}

/// An icon file holding the mark at each of `sizes`.
fn ico(sizes: &[usize]) -> Vec<u8> {
    let art = mark::mark();
    let mut head = vec![0, 0, 1, 0];
    head.extend((sizes.len() as u16).to_le_bytes());
    let mut body: Vec<u8> = Vec::new();
    for &size in sizes {
        // A bitmap header with twice the height (the colors, then the mask), then rows from the bottom up.
        let mut image: Vec<u8> = Vec::new();
        image.extend(40u32.to_le_bytes());
        image.extend((size as u32).to_le_bytes());
        image.extend((size as u32 * 2).to_le_bytes());
        image.extend([1, 0, 32, 0]);
        image.extend([0; 24]);
        for y in (0..size).rev() {
            for x in 0..size {
                let at = ((y * 32 / size) * 32 + x * 32 / size) * 4;
                image.extend([art[at + 2], art[at + 1], art[at], art[at + 3]]);
            }
        }
        image.resize(image.len() + size.div_ceil(32) * 4 * size, 0);
        // 256 is written as 0.
        head.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        head.extend((image.len() as u32).to_le_bytes());
        head.extend(((6 + 16 * sizes.len() + body.len()) as u32).to_le_bytes());
        body.extend(image);
    }
    head.extend(body);
    head
}
