//! Settings. Both files are `key=value` lines. `overlay.txt` belongs to the menu in the game (F1) and to the launcher
//! together; `gellhorn.txt` beside it is the launcher's own. The preset is compiled in from presets\rx7600.txt.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Where everything is, from `%LOCALAPPDATA%` (or the folder after `--home`, for tests).
#[derive(Clone, Debug)]
pub struct Dirs {
    pub local: PathBuf,
}

impl Dirs {
    /// What the engine itself keeps: caches, saves, logs, `overlay.txt`.
    pub fn revictory(&self) -> PathBuf {
        self.local.join("revictory")
    }
    /// What the launcher keeps: the source, the engine, backups.
    pub fn own(&self) -> PathBuf {
        self.local.join("port-gellhorn")
    }
    pub fn source(&self) -> PathBuf {
        self.own().join("source")
    }
    pub fn engine(&self) -> PathBuf {
        self.own().join("engine")
    }
    pub fn victory(&self) -> PathBuf {
        self.engine().join("current").join("victory.exe")
    }
    pub fn logs(&self) -> PathBuf {
        self.revictory().join("logs")
    }
    pub fn own_file(&self) -> PathBuf {
        self.revictory().join("gellhorn.txt")
    }
    pub fn overlay_file(&self) -> PathBuf {
        self.revictory().join("overlay.txt")
    }
    pub fn title_data(&self) -> PathBuf {
        self.revictory().join("data").join("7952987A")
    }
}

/// A file that is there whole or not at all: written beside, flushed, renamed over.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".new");
    let fresh = path.with_file_name(name);
    let mut file = std::fs::File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&fresh, path)
}

pub fn get<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim()))
}

/// `text` with `key` set to `value`, every other line as it is.
pub fn with(text: &str, key: &str, value: &str) -> String {
    let kept = text.lines().filter(|l| l.split_once('=').is_none_or(|(k, _)| k.trim() != key));
    let mut out: String = kept.map(|l| format!("{l}\n")).collect();
    out.push_str(&format!("{key}={}\n", value.replace(['\r', '\n'], " ")));
    out
}

/// One of the two files, with what it held when it was last read.
pub struct File {
    path: PathBuf,
    pub text: String,
}

impl File {
    pub fn open(path: PathBuf) -> File {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        File { path, text }
    }

    pub fn reload(&mut self) {
        self.text = std::fs::read_to_string(&self.path).unwrap_or_default();
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        get(&self.text, key)
    }

    pub fn is(&self, key: &str, value: &str) -> bool {
        self.get(key) == Some(value)
    }

    /// Reads the file again first: the menu in the game may have changed another line.
    pub fn set(&mut self, key: &str, value: &str) -> std::io::Result<()> {
        self.reload();
        let text = with(&self.text, key, value);
        write(&self.path, &text)?;
        self.text = text;
        Ok(())
    }
}

/// One line of the preset.
#[derive(Debug, PartialEq)]
pub struct Var {
    pub name: &'static str,
    pub value: &'static str,
    /// The comment above it.
    why: String,
}

const PRESET: &str = include_str!("../../presets/rx7600.txt");
/// The processor the preset's thread counts were measured on.
const PRESET_THREADS: usize = 28;

pub fn preset() -> Vec<Var> {
    let mut out = Vec::new();
    let mut why = String::new();
    for line in PRESET.lines().map(str::trim) {
        if let Some(comment) = line.strip_prefix('#') {
            why.push_str(comment.trim());
        } else if let Some((name, value)) = line.split_once('=') {
            out.push(Var { name, value, why: std::mem::take(&mut why) });
        } else {
            why.clear();
        }
    }
    out
}

/// What F1 saves in `overlay.txt` under another name. The launcher keeps these there and, but for the frame cap,
/// never as variables: a variable would win over what the player chose in the game.
const SHARED: [(&str, &str); 4] = [
    ("VICTORY_FSR_4K", "fsr_profile"),
    ("VICTORY_FSR_VERSION", "fsr_version"),
    ("VICTORY_FSR_FRAMEGEN", "fsr_framegen"),
    ("VICTORY_FRAME_INTERVAL_MS", "frame_interval_ms"),
];

/// What the preset has for a key of `overlay.txt`.
pub fn shared_default(key: &str) -> Option<&'static str> {
    let name = SHARED.iter().find(|(_, k)| *k == key)?.0;
    preset().into_iter().find(|v| v.name == name).map(|v| v.value)
}

/// `overlay.txt` with the preset's value wherever nothing was chosen yet; all four for `reset`.
pub fn with_shared(text: &str, reset: bool) -> String {
    let mut out = text.to_owned();
    for (_, key) in SHARED {
        if (reset || get(&out, key).is_none())
            && let Some(value) = shared_default(key)
        {
            out = with(&out, key, value);
        }
    }
    out
}

/// The `VICTORY_*` variables of a run: the preset, the launcher's choices, and the frame cap out of `overlay.txt`
/// (the game's own limiter only takes it at the start).
pub fn variables(own: &str, overlay: &str, measured_card: bool, threads: usize) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for var in preset() {
        if SHARED.iter().any(|(name, _)| *name == var.name) || (!measured_card && var.why.starts_with("This card only"))
        {
            continue;
        }
        let mut value = var.value.to_owned();
        if var.why.starts_with("Threads")
            && threads < PRESET_THREADS
            && let Ok(n) = value.parse::<usize>()
        {
            // Not measured: the same share of the processor as on the measured PC.
            value = (n * threads / PRESET_THREADS).max(2).to_string();
        }
        out.insert(var.name.to_owned(), value);
    }
    let mut put = |name: &str, value: &str| out.insert(name.to_owned(), value.to_owned());
    if let Some(cap) = get(overlay, "frame_interval_ms").filter(|v| v.parse::<f64>().is_ok()) {
        put("VICTORY_FRAME_INTERVAL_MS", cap);
    } else if let Some(cap) = shared_default("frame_interval_ms") {
        put("VICTORY_FRAME_INTERVAL_MS", cap);
    }
    if get(own, "full_screen") == Some("1") {
        put("VICTORY_BORDERLESS", "1");
    }
    if get(own, "skip_intro") == Some("1") {
        put("VICTORY_SKIP_BINK", "intro");
    }
    // On unless it was switched off. The engine takes the other three only with the first: click to look, raw mouse
    // and the wheel; W and S in the driver's seat; keys in the game's hints.
    if get(own, "keyboard_mouse") != Some("0") {
        put("VICTORY_KBM_GTA", "1");
        put("VICTORY_KBM_MOUSE", "1");
        put("VICTORY_KBM_DRIVE", "1");
        put("VICTORY_PROMPTS", "keyboard");
    }
    // Its larger picture needs that room. Measured: 1.1 frames a second with it, 10.2 to 11.1 without.
    if console(own) == "series-x" {
        out.remove("VICTORY_CARD_WINDOWS_MB");
    } else {
        // The Series S's own output, never what settings.xml holds. With the upscaler off the game's own FidelityFX
        // has tables for 1920x1080 only and divides by zero at another size (0xC0000094 at +0x28f03e8, run
        // play-20261201-200101 at 1280x720). A larger size, as a Series X writes there, does not start.
        out.insert("VICTORY_OUTPUT".to_owned(), "1920x1080".to_owned());
    }
    out
}

/// The console the game sees.
pub fn console(own: &str) -> &'static str {
    if get(own, "console") == Some("series-x") { "series-x" } else { "series-s" }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// An empty folder of a test's own.
    pub fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("port-gellhorn-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_change_keeps_every_other_line() {
        let dir = folder("settings");
        let path = dir.join("overlay.txt");
        std::fs::write(&path, "cheats=1\nfsr_profile = balanced\nnote without a value\n").unwrap();
        let mut file = File::open(path.clone());
        // The menu in the game saves meanwhile.
        std::fs::write(&path, "cheats=0\nfsr_profile=performance\nnote without a value\n").unwrap();
        file.set("fsr_framegen", "1").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "cheats=0\nfsr_profile=performance\nnote without a value\nfsr_framegen=1\n");
        assert!(file.is("fsr_profile", "performance"));
        // Nothing half-written stays behind, and a value cannot add a line of its own.
        assert!(!dir.join("overlay.txt.new").exists());
        file.set("name", "a\nfsr_profile=off").unwrap();
        assert!(file.is("fsr_profile", "performance"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_the_game_menu_chose_wins() {
        // Nothing chosen yet: the preset's values.
        let fresh = with_shared("cheats=1\n", false);
        assert_eq!(get(&fresh, "fsr_profile"), Some("quality"));
        assert_eq!(get(&fresh, "fsr_framegen"), Some("1"));
        assert_eq!(get(&fresh, "cheats"), Some("1"));
        // Chosen: kept, and no variable that would win over it.
        let menu = with_shared("fsr_profile=off\nframe_interval_ms=25.000\n", false);
        assert_eq!(get(&menu, "fsr_profile"), Some("off"));
        let env = variables("", &menu, true, 28);
        for name in ["VICTORY_FSR_4K", "VICTORY_FSR_VERSION", "VICTORY_FSR_FRAMEGEN"] {
            assert!(!env.contains_key(name), "{name}");
        }
        assert_eq!(env["VICTORY_FRAME_INTERVAL_MS"], "25.000");
        assert_eq!(get(&with_shared(&menu, true), "fsr_profile"), Some("quality"));
        // A cap that is not a number is not passed on.
        assert_eq!(variables("", "frame_interval_ms=fast\n", true, 28)["VICTORY_FRAME_INTERVAL_MS"], "33.333");
    }

    #[test]
    fn another_pc_starts_safe() {
        let here = variables("", "", true, 28);
        assert_eq!((here["VICTORY_THIN_THREADS"].as_str(), here["VICTORY_INPLACE"].as_str()), ("20", "2"));
        // Keyboard and mouse, on unless switched off.
        let kbm = [
            ("VICTORY_KBM_GTA", "1"),
            ("VICTORY_KBM_MOUSE", "1"),
            ("VICTORY_KBM_DRIVE", "1"),
            ("VICTORY_PROMPTS", "keyboard"),
        ];
        for (name, value) in kbm {
            assert_eq!(here[name], value, "{name}");
        }
        // The game keeps the console's own levels: nothing asks it for others, not even an old file's "lower".
        assert!(!variables("quality=lower\n", "", true, 28).contains_key("VICTORY_TITLE_QUALITY"));
        let there = variables("keyboard_mouse=0\nfull_screen=1\nquality=console\n", "", false, 12);
        assert_eq!(there["VICTORY_THIN_THREADS"], "8");
        assert_eq!(there["VICTORY_BORDERLESS"], "1");
        let off = ["VICTORY_INPLACE", "VICTORY_CARD_ROOM_FOR_WINDOWS", "VICTORY_TITLE_QUALITY"];
        for name in off.into_iter().chain(kbm.map(|(name, _)| name)) {
            assert!(!there.contains_key(name), "{name}");
        }
        assert!(here.contains_key("VICTORY_CARD_WINDOWS_MB"));
        assert!(!variables("console=series-x\n", "", true, 28).contains_key("VICTORY_CARD_WINDOWS_MB"));
        // More threads than measured: the measured counts.
        assert_eq!(variables("", "", true, 64)["VICTORY_THIN_THREADS"], "20");
    }

    /// The starts known to crash, none of which a choice here may make: on Series S, an output other than 1920x1080
    /// with the upscaler off (0xC0000094 at +0x28f03e8) or a larger one (it does not start), and a render scale of
    /// the game's own FidelityFX (0.5: the same divide; 1.0: out of memory at boot, +0x2219650). FSR version and
    /// frame generation are read by the engine from overlay.txt and add no variable.
    #[test]
    fn no_choice_starts_a_known_crash() {
        for console in ["series-s", "series-x", "something else"] {
            for upscaler in ["off", "performance", "balanced", "quality"] {
                let env = variables(&format!("console={console}\n"), &format!("fsr_profile={upscaler}\n"), true, 28);
                let output = env.get("VICTORY_OUTPUT").map(String::as_str);
                assert_eq!(output, (console != "series-x").then_some("1920x1080"), "{console}, {upscaler}");
                for name in ["VICTORY_FFX_SCALE", "VICTORY_RENDER_SCALE", "VICTORY_UPSCALER"] {
                    assert!(!env.contains_key(name), "{console}, {upscaler}: {name}");
                }
            }
        }
    }

    /// Runs the patch's script with a fake engine that prints what it was given, and compares. It runs ReVIctory's own
    /// play.ps1 in its turn, as it is at the pinned commit: skipped where no `base` has that commit.
    #[test]
    fn the_preset_is_what_the_scripts_set() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let base = here.ancestors().map(|a| a.join("base")).find(|b| b.join(".git").exists());
        let play = format!("{}:scripts/play.ps1", crate::engine::COMMIT);
        let git = |base| std::process::Command::new("git").arg("-C").arg(base).args(["show", &play]).output().ok();
        let Some(play) = base.and_then(git).filter(|out| out.status.success()) else {
            eprintln!("skipped: no base with {play}");
            return;
        };
        let dir = folder("preset");
        std::fs::write(dir.join("play.ps1"), play.stdout).unwrap();
        let patch = crate::engine::patch();
        let (_, script) = patch.split_once("\n+++ b/scripts/play-rx7600.ps1\n").unwrap();
        let script = script.split("\ndiff --git").next().unwrap();
        let script: Vec<&str> = script.lines().filter_map(|l| l.strip_prefix('+')).collect();
        std::fs::write(dir.join("play-rx7600.ps1"), script.join("\r\n")).unwrap();
        let (fake, game) = (dir.join("victory.cmd"), dir.join("game.exe"));
        std::fs::write(&fake, "@set VICTORY_\r\n").unwrap();
        std::fs::write(&game, "").unwrap();
        let out = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(dir.join("play-rx7600.ps1"))
            .arg("-Victory")
            .arg(&fake)
            .arg("-Exe")
            .arg(&game)
            .args(["-Fsr4K", "quality", "-FrameGen"])
            // No overlay.txt of this PC's player, and no variables of this window.
            .env("LOCALAPPDATA", &dir)
            .env_remove("VICTORY_FIDELITYFX_DIR")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        // (The folder of AMD's files, and whether the card is NVIDIA's, are facts of this PC and not settings.)
        let set: BTreeMap<&str, &str> = text
            .lines()
            .filter(|l| l.starts_with("VICTORY_"))
            .filter_map(|l| l.trim_end().split_once('='))
            .filter(|(k, _)| !["VICTORY_FIDELITYFX_DIR", "VICTORY_NVIDIA"].contains(k))
            .collect();
        let ours: BTreeMap<&str, &str> = preset().into_iter().map(|v| (v.name, v.value)).collect();
        assert!(!set.is_empty(), "the script printed nothing: {text}{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(ours, set);
        assert!(preset().iter().all(|v| !v.why.is_empty()), "every line has its reason");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
