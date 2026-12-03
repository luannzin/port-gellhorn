//! A fake engine for the tests and the screenshots. It also plays git and cargo. What it should do wrong is in
//! `fake.txt` (`key=value` lines) in the folder it is started in, or in the folder of `VICTORY_DATA_DIR`.

use std::path::{Path, PathBuf};
use std::time::Duration;

fn told(key: &str) -> Option<String> {
    let data = std::env::var_os("VICTORY_DATA_DIR").map(PathBuf::from).unwrap_or_default();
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

/// Counts to `total` from where the last run stopped, and prints `line` for each step.
fn count(name: &str, total: u64, line: impl Fn(u64, u64)) {
    let data = PathBuf::from(std::env::var_os("VICTORY_DATA_DIR").expect("VICTORY_DATA_DIR"));
    let file = data.join(format!("fake-{name}.txt"));
    let mut done: u64 = std::fs::read_to_string(&file).ok().and_then(|t| t.parse().ok()).unwrap_or(0);
    while done < total {
        done = (done + total.div_ceil(100)).min(total);
        std::fs::write(&file, done.to_string()).expect("the data folder");
        line(done, total);
        if told("die-at").and_then(|v| v.parse().ok()) == Some(done) {
            std::process::abort();
        }
        std::thread::sleep(Duration::from_millis(number("step-ms", 1)));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    let git = ["init", "cat-file", "fetch", "reset", "clean", "apply", "rev-parse"].into_iter().find(|a| has(a));
    if has("--version") {
        println!("victory 0.0.0-fake");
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
        let to = Path::new("target/release/victory.exe");
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(std::env::current_exe().unwrap(), to).unwrap();
    } else if has("--check") {
        let total = number("pipelines", 83602);
        let missing = number("missing", 23);
        std::thread::sleep(Duration::from_millis(number("check-ms", 0)));
        println!(
            "CACHE_STATUS shaders_fresh={} shaders_any=1 shaders_count=25985 used_total={total} used_missing={missing} \
             known_total={total} known_missing={missing} fp=0",
            number("fresh", 1)
        );
    } else if has("shaders") {
        count("shaders", number("shaders", 25985), |d, t| println!("PROGRESS shaders {} {} {d} 1", d * 90 / t, 90));
    } else if has("warm") {
        count("warm", number("pipelines", 83602), |d, t| println!("PROGRESS warm {d} {t} 0 {d} 1"));
    } else if has("run") {
        // What it was given, for a test to look at.
        let data = PathBuf::from(std::env::var_os("VICTORY_DATA_DIR").expect("VICTORY_DATA_DIR"));
        let vars: String = std::env::vars().map(|(k, v)| format!("{k}={v}\n")).collect();
        std::fs::write(data.join("fake-run.txt"), format!("args={}\n{vars}", args.join(" "))).unwrap();
        std::thread::sleep(Duration::from_millis(number("run-ms", 10)));
        std::process::exit(number("run-ends", 0) as u32 as i32);
    }
}
