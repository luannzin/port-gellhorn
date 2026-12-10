//! The game itself, through `larp.exe`.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::i18n::{l, t};
use crate::pc::Pc;
use crate::saves::{self, Kind};
use crate::settings::{self, Dirs, File};
use crate::win;
use crate::work::clean;

/// Logs of the game that are kept.
const KEEP_LOGS: usize = 10;
/// The exit code with which the game asks to be started again (F10's "start again"; larp's own way would end with
/// the group the game runs in, [`win::Group`]).
const RESTART: u32 = 82;

fn larp(dirs: &Dirs, own: &File, pc: &Pc) -> Command {
    let exe = dirs.exe();
    let mut out = clean(&exe, dirs);
    out.current_dir(exe.parent().unwrap_or(&exe));
    out.envs(settings::variables(&settings::sized(&own.text, pc), settings::profile(&own.text, pc)));
    if let Some(folder) = own.get("game").and_then(|g| Path::new(g).parent()) {
        out.env("LARP_GAME_DIR", folder);
    }
    // larp's own places, named so that a test's home is used too. fsr\ and shader-replace\ are found beside larp.exe.
    out.env("LARP_CACHE_DIR", dirs.cache(&own.text));
    out.env("LARP_DATA_DIR", dirs.larp().join("data"));
    // A log without the colours of a terminal.
    out.env("NO_COLOR", "1");
    out.env("GELLHORN_RESTART_EXIT", RESTART.to_string());
    out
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
    crate::cache::tidy(dirs, &mut own, &pc.driver);
    // The saves of ReVIctory come along as copies, before larp makes empty ones.
    saves::carry_over(dirs)?;
    // No game runs, so the file the menu in the game shares with us is ours for now.
    let larp_settings = File::ini(dirs.larp_settings());
    let profile = settings::profile(&own.text, &pc);
    let mut shared = settings::with_shared(&larp_settings.text, false, settings::console(&own.text), profile);
    // Once: the old cap of 30 goes (`settings::lift_30`).
    if !own.is("lifted_30", "1") {
        shared = settings::lift_30(&shared);
        own.set("lifted_30", "1").map_err(|e| e.to_string())?;
    }
    if shared != larp_settings.text {
        settings::write(&dirs.larp_settings(), &shared).map_err(|e| e.to_string())?;
    }
    saves::recover(dirs)?;
    // A backup that cannot be made is no reason not to play; the page says it.
    let before = saves::back_up(dirs, Kind::Automatic, "").err();
    fs::create_dir_all(dirs.logs()).map_err(|e| e.to_string())?;
    // F10's "start again" ends the game with RESTART; it starts again here, with what F10 chose since.
    let (code, log) = loop {
        for old in logs(dirs).into_iter().skip(KEEP_LOGS - 1) {
            let _ = fs::remove_file(old);
        }
        // larp writes no log file of its own: what it prints is the log.
        let log = dirs.logs().join(format!("gellhorn-{}.log", win::stamp()));
        let output = fs::File::create(&log).map_err(|e| e.to_string())?;
        let errors = output.try_clone().map_err(|e| e.to_string())?;
        let menu = fs::read_to_string(dirs.menu_file()).unwrap_or_default();
        let mut cmd = larp(dirs, &own, &pc);
        cmd.arg("run").arg(&game).arg("--execute").args(settings::arguments(&own.text, &menu, profile));
        cmd.stdin(Stdio::null()).stdout(output).stderr(errors);
        let mut child = cmd.creation_flags(CREATE_NO_WINDOW).spawn().map_err(|e| e.to_string())?;
        // Ended together with this process, so that no game stays behind that nobody waits for.
        let group = win::Group::new();
        group.add(&child);
        let code = child.wait().map_err(|e| e.to_string())?.code().unwrap_or(-1) as u32;
        if code != RESTART {
            break (code, log);
        }
    };
    let after = saves::back_up(dirs, Kind::Automatic, "").err();
    let failed = before.or(after).unwrap_or_default();
    let change = change_after(code, &pc, &log, &own.text);
    for (key, value) in change.into_iter().chain([
        ("last_exit", format!("0x{code:08X}").as_str()),
        ("last_backup", &failed),
        ("last_change", change.map_or("", |(key, _)| key)),
        ("played", "1"),
    ]) {
        own.set(key, value).map_err(|e| e.to_string())?;
    }
    Ok(code)
}

/// What the launcher changes by itself after a run, for the next start: after an AMD card was lost as the world had
/// only just shown (RESEARCH.md, section 13), what `settings::after_lost_card` says; after any other crash, or a lost
/// card once ray tracing is off already, what `settings::after_crash` says. A run ended normally or from outside
/// changes nothing.
fn change_after(code: u32, pc: &Pc, log: &Path, own: &str) -> Option<(&'static str, &'static str)> {
    let lost = matches!(code, 0x887A_0005 | 0x887A_0006);
    let at_world = lost && pc.amd() && world_just_shown(&fs::read_to_string(log).unwrap_or_default());
    let crashed = lost || matches!(code, 0xC000_0005 | 0xC000_0409 | 0xC000_00FD);
    at_world.then(|| settings::after_lost_card(own)).flatten().or_else(|| crashed.then(|| settings::after_crash(own)).flatten())
}

/// Whether the world had only just shown when the log ends: one of larp's last two counts of draws (a line every five
/// seconds) is under a thousand, a menu's or a loading screen's. Every lost device of RESEARCH.md, section 13, was so.
fn world_just_shown(log: &str) -> bool {
    let draws =
        log.lines().rev().filter_map(|l| l.split_once(" draws/frame")?.0.rsplit(' ').next()?.parse::<u32>().ok());
    draws.take(2).any(|n| n < 1000)
}

/// What an exit code of the game means (from ReVIctory's play.ps1 and larp's troubleshooting-and-crashes.md).
pub fn meaning(code: &str) -> &'static str {
    match code {
        "0x00000000" => l("The game ended normally."),
        "0xC0000409" => l("It stopped itself, most often because memory ran out."),
        "0xC00000FD" => l("It ran out of stack, a small part of memory."),
        "0xC0000005" => l("It touched memory that is not its own."),
        "0xC000013A" => l("It was closed from a console."),
        "0x887A0005" | "0x887A0006" => l("The card's driver lost the card."),
        "0x00000001" | "0xFFFFFFFF" => l("It was ended from outside, or stopped with an error."),
        _ => l("Nobody here knows this code yet."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::get;
    use crate::settings::tests::folder;

    /// A home with a fake engine and a fake game in it.
    fn home(name: &str) -> (Dirs, File) {
        let dirs = Dirs { local: folder(name) };
        let fake = std::env::current_exe().unwrap().ancestors().nth(2).unwrap().join(r"examples\fake_larp.exe");
        for dir in [dirs.exe().with_file_name(""), dirs.larp().join("data"), dirs.local.join("game")] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::copy(fake, dirs.exe()).unwrap();
        let mut own = File::open(dirs.own_file());
        own.set("game", &dirs.local.join(r"game\game_scarlett_master.exe").to_string_lossy()).unwrap();
        (dirs, own)
    }

    fn tell(dirs: &Dirs, text: &str) {
        fs::write(dirs.larp().join(r"data\fake.txt"), text).unwrap();
    }

    #[test]
    fn the_game_gets_a_short_environment() {
        let (dirs, mut own) = home("run");
        own.set("skip_intro", "1").unwrap();
        let cache = dirs.local.join(r"other disk\cache");
        own.set("cache_dir", &cache.to_string_lossy()).unwrap();
        tell(&dirs, "run-ends=3221225477\n");
        unsafe { std::env::set_var("PORT_GELLHORN_SECRET", "not for the game") };
        assert_eq!(run_game(&dirs).unwrap(), 0xC000_0005);
        let got = fs::read_to_string(dirs.larp().join(r"data\fake-run.txt")).unwrap();
        assert!(!got.contains("SECRET") && !got.contains("CARGO"), "{got}");
        // (And this PC's budget, on the card the preset is for.)
        assert!(get(&got, "args").unwrap().contains("game_scarlett_master.exe --execute --console series-s"), "{got}");
        assert_eq!(get(&got, "LARP_SKIP_INTRO"), Some("1"));
        // The picture's size for this PC's monitor.
        assert_eq!(get(&got, "LARP_RESOLUTION"), Some(settings::size(&own.text, &crate::pc::look(&dirs))));
        // The shader cache where the player put it.
        assert_eq!(get(&got, "LARP_CACHE_DIR"), cache.to_str());
        // The menu in the game can change these, so they are in its file and not in the environment.
        assert_eq!(get(&got, "LARP_FRAME_RATE"), None);
        let larp = File::ini(dirs.larp_settings());
        assert!(larp.is("frame_rate", "60") && larp.is("upscaler", "fsr") && larp.is("upscaler_mode", "performance"));
        // What larp printed is the log.
        let log = fs::read_to_string(&logs(&dirs)[0]).unwrap();
        assert!(log.contains("title          7952987A"), "{log}");
        let own = File::open(dirs.own_file());
        assert!(own.is("last_exit", "0xC0000005") && own.is("played", "1") && own.is("last_backup", ""));
        assert_ne!(meaning("0xC0000005"), meaning("0x12345678"));
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_card_lost_as_the_world_shows_is_answered_without_the_player() {
        let (dirs, _) = home("lost");
        // Menus, the world's first line, and the card lost.
        tell(&dirs, "run-draws=11,8,1764\nrun-ends=2289696773\n");
        assert_eq!(run_game(&dirs).unwrap(), 0x887A_0005);
        // On whatever card this PC has: a test runner has none of AMD's.
        let amd = crate::pc::look(&dirs).amd();
        let own = File::open(dirs.own_file());
        assert_eq!(own.get("last_change"), Some(if amd { "rt_hold" } else { "steady" }));
        assert_eq!(own.is("rt_hold", "1"), amd);
        let log = &logs(&dirs)[0];
        let radeon = Pc { card: "AMD Radeon RX 7600".into(), ..Pc::default() };
        let other = Pc { card: "NVIDIA GeForce RTX 3060".into(), ..Pc::default() };
        assert_eq!(change_after(0x887A_0006, &radeon, log, ""), Some(("rt_hold", "1")));
        assert_eq!(change_after(0x887A_0005, &radeon, log, "rt_hold=1\n"), Some(("ray_tracing", "off")));
        // Any other crash, and a lost card once ray tracing is off: the steadier engine (`settings::after_crash`).
        assert_eq!(change_after(0x887A_0005, &other, log, ""), Some(("steady", "1")));
        assert_eq!(change_after(0xC000_0005, &radeon, log, "steady=1\n"), Some(("steady", "2")));
        assert_eq!(change_after(0x887A_0005, &radeon, log, "rt_hold=1\nray_tracing=off\n"), Some(("steady", "1")));
        assert_eq!(change_after(0, &radeon, log, ""), None);
        assert_eq!(change_after(0xC000_013A, &radeon, log, ""), None);
        // Lost after a while in the world: something else, and nothing changes.
        assert!(world_just_shown("a, 8 draws/frame;\nb, 1764 draws/frame;\n"));
        assert!(!world_just_shown("a, 8 draws/frame;\nb, 1764 draws/frame;\nc, 2100 draws/frame;\n"));
        assert!(!world_just_shown(""));
        fs::remove_dir_all(dirs.local).unwrap();
    }
}
