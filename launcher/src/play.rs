//! Shaders, pipelines and the game itself, through `victory.exe`.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::i18n::{l, t};
use crate::pc::Pc;
use crate::saves::{self, Kind};
use crate::settings::{self, Dirs, File, get};
use crate::win;
use crate::work::{Job, clean};

/// Logs of the game that are kept.
const KEEP_LOGS: usize = 10;

fn victory(dirs: &Dirs, own: &File, pc: &Pc) -> Command {
    let exe = dirs.victory();
    let mut out = clean(&exe, dirs);
    out.current_dir(exe.parent().unwrap_or(&exe));
    let overlay = File::open(dirs.overlay_file());
    out.envs(settings::variables(&own.text, &overlay.text, pc.measured(), pc.threads));
    if let Some(folder) = own.get("game").and_then(|g| Path::new(g).parent()) {
        out.env("VICTORY_GAME_DIR", folder);
    }
    out.env("VICTORY_CACHE_DIR", dirs.revictory().join("cache"));
    out.env("VICTORY_DATA_DIR", dirs.revictory().join("data"));
    out.env("VICTORY_FIDELITYFX_DIR", exe.with_file_name("fidelityfx"));
    out
}

/// What is ready, from `warm --check`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cache {
    pub shaders_fresh: bool,
    pub used_total: u64,
    pub used_missing: u64,
}

fn parse_check(line: &str) -> Option<Cache> {
    let text = line.strip_prefix("CACHE_STATUS ")?.replace(' ', "\n");
    let number = |key: &str| get(&text, key)?.parse().ok();
    Some(Cache {
        shaders_fresh: number("shaders_fresh")? == 1,
        used_total: number("used_total")?,
        used_missing: number("used_missing")?,
    })
}

/// Asks the engine. It loads the list of pipelines, so this takes a second or more.
pub fn check(dirs: &Dirs, own: &File, pc: &Pc) -> Option<Cache> {
    let mut cmd = victory(dirs, own, pc);
    cmd.args(["warm", "--check"]).stdin(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().ok()?;
    String::from_utf8_lossy(&out.stdout).lines().find_map(parse_check)
}

/// `PROGRESS shaders <files> <of files> <shaders> <seconds>` or `PROGRESS warm <done> <total> …`.
fn parse_progress(line: &str) -> Option<(u64, u64)> {
    let mut words = line.strip_prefix("PROGRESS ")?.split_whitespace().skip(1);
    Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
}

fn with_progress(cmd: Command, dirs: &Dirs, job: &Job) -> Result<(), String> {
    job.run(cmd, &crate::engine::log(dirs), |line| {
        if let Some((done, total)) = parse_progress(line) {
            job.progress(done, total);
        }
    })
}

/// The game's shaders, translated. The engine goes on where it stopped.
pub fn shaders(dirs: &Dirs, own: &File, pc: &Pc, job: &Job) -> Result<(), String> {
    job.title("Translate shaders");
    let mut cmd = victory(dirs, own, pc);
    cmd.args(["shaders", "--progress"]);
    with_progress(cmd, dirs, job)
}

/// The pipelines that earlier runs recorded, made ahead. `used`: only those this PC has used.
pub fn warm(dirs: &Dirs, own: &File, pc: &Pc, used: bool, job: &Job) -> Result<(), String> {
    job.title("Warm up the card");
    let mut cmd = victory(dirs, own, pc);
    cmd.arg("warm");
    if used {
        cmd.arg("--used");
    }
    cmd.arg("--progress");
    with_progress(cmd, dirs, job)
}

/// Starts this program again as the small one that waits for the game. The window then closes.
pub fn start_waiting(dirs: &Dirs) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    cmd.arg("--wait").arg("--home").arg(&dirs.local);
    cmd.spawn().map(drop).map_err(|e| e.to_string())
}

/// Our own logs, newest first. (Those of the scripts are called play-… and are left alone.)
pub fn logs(dirs: &Dirs) -> Vec<PathBuf> {
    let ours = |p: &PathBuf| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("gellhorn-") && name.ends_with(".log")
    };
    let mut out: Vec<PathBuf> =
        fs::read_dir(dirs.logs()).into_iter().flatten().flatten().map(|e| e.path()).filter(ours).collect();
    out.sort();
    out.reverse();
    out
}

/// What `--wait` does: a backup, the game, a backup. Returns the game's exit code.
pub fn run_game(dirs: &Dirs) -> Result<u32, String> {
    let mut own = File::open(dirs.own_file());
    let pc = crate::pc::look(dirs);
    let game = own.get("game").ok_or_else(|| t("Pick the game folder first."))?.to_owned();
    if saves::busy() {
        return Err(t("The game is running already."));
    }
    // No game runs, so the file the menu in the game shares with us is ours for now.
    let overlay = File::open(dirs.overlay_file());
    let shared = settings::with_shared(&overlay.text, false);
    if shared != overlay.text {
        settings::write(&dirs.overlay_file(), &shared).map_err(|e| e.to_string())?;
    }
    saves::recover(dirs)?;
    // A backup that cannot be made is no reason not to play; the page says it.
    let before = saves::back_up(dirs, Kind::Automatic, "").err();
    fs::create_dir_all(dirs.logs()).map_err(|e| e.to_string())?;
    for old in logs(dirs).into_iter().skip(KEEP_LOGS - 1) {
        let _ = fs::remove_file(old);
    }
    let log = dirs.logs().join(format!("gellhorn-{}.log", win::stamp()));
    let output = fs::File::create(dirs.logs().join("gellhorn-output.txt")).map_err(|e| e.to_string())?;
    let errors = output.try_clone().map_err(|e| e.to_string())?;
    let mut cmd = victory(dirs, &own, &pc);
    cmd.arg("run").arg(&game).args(["--execute", "--console", settings::console(&own.text)]);
    cmd.env("VICTORY_LOG_FILE", &log).stdin(Stdio::null()).stdout(output).stderr(errors);
    let mut child = cmd.creation_flags(CREATE_NO_WINDOW).spawn().map_err(|e| e.to_string())?;
    // Ended together with this process, so that no game stays behind that nobody waits for.
    let group = win::Group::new();
    group.add(&child);
    let code = child.wait().map_err(|e| e.to_string())?.code().unwrap_or(-1) as u32;
    let after = saves::back_up(dirs, Kind::Automatic, "").err();
    let failed = before.or(after).unwrap_or_default();
    for (key, value) in [("last_exit", format!("0x{code:08X}").as_str()), ("last_backup", &failed), ("played", "1")] {
        own.set(key, value).map_err(|e| e.to_string())?;
    }
    Ok(code)
}

/// What an exit code of the game means (from ReVIctory's play.ps1).
pub fn meaning(code: &str) -> &'static str {
    match code {
        "0x00000000" => l("The game ended normally."),
        "0xC0000409" => l("It stopped itself, most often because memory ran out."),
        "0xC00000FD" => l("It ran out of stack, a small part of memory."),
        "0xC0000005" => l("It touched memory that is not its own."),
        "0xC000013A" => l("It was closed from a console."),
        "0x887A0005" => l("The card's driver lost the card."),
        "0x00000001" | "0xFFFFFFFF" => l("It was ended from outside, or stopped with an error."),
        _ => l("Nobody here knows this code yet."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::folder;
    use crate::work;

    #[test]
    fn lines_of_the_engine() {
        let line = "CACHE_STATUS shaders_fresh=1 shaders_any=1 shaders_count=25985 used_total=83602 used_missing=23 \
                    known_total=9 known_missing=8 fp=abc";
        assert_eq!(parse_check(line), Some(Cache { shaders_fresh: true, used_total: 83602, used_missing: 23 }));
        assert_eq!(parse_check("CACHE_STATUS shaders_fresh=1"), None);
        assert_eq!(parse_progress("PROGRESS warm 5 10 0 5 1"), Some((5, 10)));
        assert_eq!(parse_progress("PROGRESS shaders 5 90 1400 12"), Some((5, 90)));
        assert_eq!(parse_progress("something else"), None);
    }

    /// A home with a fake engine and a fake game in it.
    fn home(name: &str) -> (Dirs, File, Pc) {
        let dirs = Dirs { local: folder(name) };
        let fake = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join(r"examples\fake_victory.exe");
        for dir in [dirs.victory().with_file_name(""), dirs.revictory().join("data"), dirs.local.join("game")] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::copy(fake, dirs.victory()).unwrap();
        let mut own = File::open(dirs.own_file());
        own.set("game", &dirs.local.join(r"game\game_scarlett_master.exe").to_string_lossy()).unwrap();
        (dirs, own, Pc { card: "Radeon RX 7600".into(), threads: 28, ..Pc::default() })
    }

    fn tell(dirs: &Dirs, text: &str) {
        fs::write(dirs.revictory().join(r"data\fake.txt"), text).unwrap();
    }

    #[test]
    fn shaders_go_on_where_they_stopped() {
        let (dirs, own, pc) = home("shaders");
        let (_, job) = work::job(|| ());
        tell(&dirs, "shaders=1000\ndie-at=300\n");
        assert!(shaders(&dirs, &own, &pc, &job).is_err());
        tell(&dirs, "shaders=1000\n");
        let (work, job) = work::job(|| ());
        shaders(&dirs, &own, &pc, &job).unwrap();
        assert_eq!(work.state().done, 90);
        let counted = fs::read_to_string(dirs.revictory().join(r"data\fake-shaders.txt")).unwrap();
        assert_eq!(counted, "1000");
        assert_eq!(check(&dirs, &own, &pc).unwrap().used_missing, 23);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    /// The real shaders, with the engine that `a_real_build` left in the folder REAL and the player's own copy of the
    /// game, the file in GAME: `cargo test -- --ignored --nocapture the_real_shaders`.
    #[test]
    #[ignore = "needs a built engine and the game, and takes minutes"]
    fn the_real_shaders() {
        let var = |name| PathBuf::from(std::env::var_os(name).unwrap());
        let dirs = Dirs { local: var("REAL") };
        let mut own = File::open(dirs.own_file());
        own.set("game", &var("GAME").to_string_lossy()).unwrap();
        let pc = crate::pc::look(&dirs);
        let (work, job) = work::job(|| ());
        shaders(&dirs, &own, &pc, &job).unwrap();
        let (state, cache) = (work.state(), check(&dirs, &own, &pc).unwrap());
        eprintln!("{} of {}, {} s, {cache:?}", state.done, state.total, state.seconds());
        assert!(cache.shaders_fresh);
    }

    #[test]
    fn a_warm_can_be_stopped() {
        let (dirs, own, pc) = home("warm");
        tell(&dirs, "step-ms=50\n");
        let d = dirs.clone();
        let work = work::start(|| (), move |job| warm(&d, &own, &pc, true, job));
        while work.state().done == 0 {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        work.stop();
        while work.state().ended.is_none() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(work.stopped() && work.state().ended.unwrap().is_err());
        assert!(work.state().done < work.state().total);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn the_game_gets_a_short_environment() {
        let (dirs, mut own, _) = home("run");
        own.set("skip_intro", "1").unwrap();
        tell(&dirs, "run-ends=3221225477\n");
        unsafe { std::env::set_var("PORT_GELLHORN_SECRET", "not for the game") };
        assert_eq!(run_game(&dirs).unwrap(), 0xC000_0005);
        let got = fs::read_to_string(dirs.revictory().join(r"data\fake-run.txt")).unwrap();
        assert!(!got.contains("SECRET") && !got.contains("CARGO"), "{got}");
        assert!(get(&got, "args").unwrap().ends_with("game_scarlett_master.exe --execute --console series-s"));
        assert_eq!(get(&got, "VICTORY_SKIP_BINK"), Some("intro"));
        assert_eq!(get(&got, "VICTORY_FRAME_INTERVAL_MS"), Some("33.333"));
        // The menu in the game can change these, so they are in its file and not in the environment.
        assert_eq!(get(&got, "VICTORY_FSR_FRAMEGEN"), None);
        let overlay = File::open(dirs.overlay_file());
        assert!(overlay.is("fsr_framegen", "1") && overlay.is("fsr_profile", "quality"));
        let own = File::open(dirs.own_file());
        assert!(own.is("last_exit", "0xC0000005") && own.is("played", "1") && own.is("last_backup", ""));
        assert_ne!(meaning("0xC0000005"), meaning("0x12345678"));
        fs::remove_dir_all(dirs.local).unwrap();
    }
}
