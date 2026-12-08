//! A fake engine for the tests and the screenshots. It also plays git and cargo. What it should do wrong is in
//! `fake.txt` (`key=value` lines) in the folder it is started in, or in the folder of `LARP_DATA_DIR`.

use std::path::{Path, PathBuf};
use std::time::Duration;

fn told(key: &str) -> Option<String> {
    let data = std::env::var_os("LARP_DATA_DIR").map(PathBuf::from).unwrap_or_default();
    [PathBuf::from("fake.txt"), data.join("fake.txt")].iter().find_map(|file| {
        let text = std::fs::read_to_string(file).ok()?;
        text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=').map(str::to_owned))
    })
}

fn number(key: &str, otherwise: u64) -> u64 {
    told(key).and_then(|v| v.parse().ok()).unwrap_or(otherwise)
}

fn fail(text: &str, code: i32) -> ! {
    eprintln!("{text}");
    std::process::exit(code)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    let git = ["init", "cat-file", "fetch", "reset", "clean", "apply", "rev-parse"].into_iter().find(|a| has(a));
    if has("--version") {
        println!("larp 0.0.0-fake");
    } else if let Some(command) = git {
        if told("git-fails").is_some() {
            fail("hint: some words first\nfatal: the repository is gone\nerror: more words", 128);
        }
        if command == "rev-parse" {
            println!("{}", told("head").unwrap_or_default());
        }
    } else if has("build") {
        println!("   Compiling fake v0.0.0");
        if told("cargo-fails").is_some() {
            fail("error[E0001]: the first one\nerror: could not compile", 101);
        }
        let to = Path::new("target/release/larp.exe");
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), to).unwrap();
        // larp's build script compiles its replacement shaders beside the source, in folders of their own.
        let shaders = Path::new("target/shader-replace/heap-2097152");
        std::fs::create_dir_all(shaders).unwrap();
        std::fs::write(shaders.join("0123456789abcdef.pixel.dxil"), "fake").unwrap();
    } else if has("run") {
        // What it was given, for a test to look at.
        let data = PathBuf::from(std::env::var_os("LARP_DATA_DIR").expect("LARP_DATA_DIR"));
        let vars: String = std::env::vars().map(|(k, v)| format!("{k}={v}\n")).collect();
        std::fs::write(data.join("fake-run.txt"), format!("args={}\n{vars}", args.join(" "))).unwrap();
        println!("title          7952987A");
        // larp's line every five seconds, with what it drew.
        for draws in told("run-draws").unwrap_or_default().split(',').filter(|d| !d.is_empty()) {
            println!("INFO larp_gpu::host: 30.0 fps, 33.3 ms/frame (0.1 ms on the GPU), {draws} draws/frame; dropped");
        }
        std::thread::sleep(Duration::from_millis(number("run-ms", 10)));
        std::process::exit(number("run-ends", 0) as u32 as i32);
    }
}
