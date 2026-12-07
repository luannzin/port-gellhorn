//! Settings. `gellhorn.txt` holds the launcher's own choices as `key=value` lines. larp keeps its settings in
//! `settings.ini` beside the game's saves: its menu in the game (F10) and the launcher change that file together. The
//! preset is compiled in from presets\larp-rx7600.txt.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Where everything is, from `%LOCALAPPDATA%` (or the folder after `--home`, for tests).
#[derive(Clone, Debug)]
pub struct Dirs {
    pub local: PathBuf,
}

/// The game's title id: the name of its folder in larp's data.
const TITLE: &str = "7952987A";

impl Dirs {
    /// The launcher's settings and logs. ReVIctory, the engine before larp, kept its saves here too.
    pub fn revictory(&self) -> PathBuf {
        self.local.join("revictory")
    }
    /// What larp keeps: caches, saves and its settings.
    pub fn larp(&self) -> PathBuf {
        self.local.join("larp")
    }
    /// larp's own place for its shader cache.
    pub fn default_cache(&self) -> PathBuf {
        self.larp().join("cache")
    }
    /// The shader cache in use: the folder `cache_dir` of the launcher's settings (`own`), or larp's own place.
    pub fn cache(&self, own: &str) -> PathBuf {
        get(own, "cache_dir").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| self.default_cache())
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
    pub fn exe(&self) -> PathBuf {
        self.engine().join("current").join("larp.exe")
    }
    pub fn logs(&self) -> PathBuf {
        self.revictory().join("logs")
    }
    pub fn own_file(&self) -> PathBuf {
        self.revictory().join("gellhorn.txt")
    }
    pub fn title_data(&self) -> PathBuf {
        self.larp().join("data").join(TITLE)
    }
    /// Where ReVIctory kept the game's saves. They are copied over once and never moved (`saves::carry_over`).
    pub fn old_title_data(&self) -> PathBuf {
        self.revictory().join("data").join(TITLE)
    }
    pub fn larp_settings(&self) -> PathBuf {
        self.title_data().join("settings.ini")
    }
    /// The file of larp's menu for the start: console, display mode, prompts, budgets.
    pub fn menu_file(&self) -> PathBuf {
        self.title_data().join("menu_style.ini")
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

/// A `key = value` line of settings.ini, as larp reads it: no comment, section or blank, the value without what
/// follows `;` or `#`.
fn ini_entry(line: &str) -> Option<(&str, &str)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with([';', '#', '[']) {
        return None;
    }
    let (key, value) = t.split_once('=')?;
    Some((key.trim(), value.split([';', '#']).next().unwrap_or("").trim()))
}

/// A value of settings.ini: the last line of its key, as larp takes it. None for `default`, the game's own value.
pub fn ini_get<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let value = text.lines().filter_map(ini_entry).rfind(|(k, _)| *k == key).map(|(_, v)| v);
    value.filter(|v| !v.is_empty() && *v != "default")
}

/// settings.ini with `key = value` in place of the key's last line, every comment kept, as larp's menu writes it. A key
/// the file does not have goes at the end of [picture], where larp keeps the four of `SHARED`.
pub fn ini_with(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key} = {}", value.replace(['\r', '\n'], " "));
    let mut lines: Vec<String> = text.trim_start_matches('\u{FEFF}').lines().map(str::to_owned).collect();
    if let Some(i) = lines.iter().rposition(|l| ini_entry(l).is_some_and(|(k, _)| k == key)) {
        lines[i] = line;
    } else if let Some(start) = lines.iter().position(|l| l.trim() == "[picture]") {
        let end =
            lines[start + 1..].iter().position(|l| l.trim().starts_with('[')).map_or(lines.len(), |n| start + 1 + n);
        let after = (start + 1..end).rev().find(|&i| ini_entry(&lines[i]).is_some()).unwrap_or(start);
        lines.insert(after + 1, line);
    } else {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push("[picture]".to_owned());
        lines.push(line);
    }
    lines.join("\n") + "\n"
}

/// A settings file, with what it held when it was last read.
pub struct File {
    path: PathBuf,
    pub text: String,
    /// larp's settings.ini, and not one of `key=value` lines.
    ini: bool,
}

impl File {
    pub fn open(path: PathBuf) -> File {
        File::read(path, false)
    }

    /// larp's settings.ini.
    pub fn ini(path: PathBuf) -> File {
        File::read(path, true)
    }

    fn read(path: PathBuf, ini: bool) -> File {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        File { path, text, ini }
    }

    pub fn reload(&mut self) {
        self.text = std::fs::read_to_string(&self.path).unwrap_or_default();
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        if self.ini { ini_get(&self.text, key) } else { get(&self.text, key) }
    }

    pub fn is(&self, key: &str, value: &str) -> bool {
        self.get(key) == Some(value)
    }

    pub fn set(&mut self, key: &str, value: &str) -> std::io::Result<()> {
        let ini = self.ini;
        self.change(|text| if ini { ini_with(text, key, value) } else { with(text, key, value) })
    }

    /// Reads the file again first: the menu in the game may have changed another line.
    pub fn change(&mut self, change: impl FnOnce(&str) -> String) -> std::io::Result<()> {
        self.reload();
        let text = change(&self.text);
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

const PRESET: &str = include_str!("../../presets/larp-rx7600.txt");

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

/// The preset's lines for this card: a line marked "This card only" is left out on another.
fn for_card(measured_card: bool) -> impl Iterator<Item = Var> {
    preset().into_iter().filter(move |v| measured_card || !v.why.starts_with("This card only"))
}

/// What F10 saves in settings.ini, with the name of its variable. The launcher keeps these there and never as
/// variables: a variable would win over what the player chose in the game.
const SHARED: [(&str, &str); 4] = [
    ("LARP_UPSCALER", "upscaler"),
    ("LARP_UPSCALER_SCALE", "upscaler_mode"),
    ("LARP_FRAME_GENERATION", "frame_generation"),
    ("LARP_FRAME_RATE", "frame_rate"),
];

/// What the preset has for a key of settings.ini.
pub fn shared_default(key: &str) -> Option<&'static str> {
    let name = SHARED.iter().find(|(_, k)| *k == key)?.0;
    preset().into_iter().find(|v| v.name == name).map(|v| v.value)
}

/// settings.ini with the preset's value wherever nothing was chosen yet; all four for `reset`. On Series S a render
/// scale of 1 is never left in it: that console does not boot with one (+0x2219650, larp's
/// troubleshooting-and-crashes.md).
pub fn with_shared(text: &str, reset: bool, console: &str) -> String {
    let mut out = text.to_owned();
    for (_, key) in SHARED {
        if (reset || ini_get(&out, key).is_none())
            && let Some(value) = shared_default(key)
        {
            out = ini_with(&out, key, value);
        }
    }
    let whole = |m: &str| m.eq_ignore_ascii_case("native") || m.parse::<f64>().is_ok_and(|s| s >= 1.0);
    if console == "series-s"
        && ini_get(&out, "upscaler_mode").is_some_and(whole)
        && let Some(level) = shared_default("upscaler_mode")
    {
        out = ini_with(&out, "upscaler_mode", level);
    }
    out
}

/// The launcher's one Upscaler row, out of larp's two keys: `off`, or the level FSR draws at. What F10 chose beyond
/// those (another upscaler) is shown as it is.
pub fn upscaler(text: &str) -> &str {
    let value = |key| ini_get(text, key).or_else(|| shared_default(key)).unwrap_or_default();
    if value("upscaler") == "fsr" { value("upscaler_mode") } else { value("upscaler") }
}

/// settings.ini with the Upscaler row's choice: off, or FSR at a level.
pub fn with_upscaler(text: &str, choice: &str) -> String {
    if choice == "off" {
        ini_with(text, "upscaler", "off")
    } else {
        ini_with(&ini_with(text, "upscaler", "fsr"), "upscaler_mode", choice)
    }
}

/// The `LARP_*` variables of a run: the preset and the launcher's choices.
pub fn variables(own: &str, measured_card: bool) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = for_card(measured_card)
        .filter(|v| !v.name.starts_with("--") && !SHARED.iter().any(|(name, _)| *name == v.name))
        .map(|v| (v.name.to_owned(), v.value.to_owned()))
        .collect();
    let mut put = |name: &str, value: &str| out.insert(name.to_owned(), value.to_owned());
    if get(own, "full_screen") == Some("1") {
        put("LARP_DISPLAY_MODE", "borderless");
    }
    if get(own, "skip_intro") == Some("1") {
        put("LARP_SKIP_INTRO", "1");
    }
    // On unless it was switched off: the mouse looks from the first click, the game's hints show keys, and W and S
    // drive. Off is larp's own way: keyboard and mouse until a gamepad is used.
    if get(own, "keyboard_mouse") != Some("0") {
        put("LARP_CONTROLS", "mnk");
        put("LARP_KEYBOARD_DRIVING", "1");
    }
    if let Some(version) = get(own, "fsr_version").filter(|v| ["3", "4"].contains(v)) {
        put("LARP_FSR_VERSION", version);
    }
    // The Series S's own output, whatever settings.ini holds. larp's notes name other sizes for Series X only (another
    // one stops at +0x247af2d), and every run here was at this one.
    if console(own) == "series-s" {
        put("LARP_RESOLUTION", "1920x1080");
    }
    out
}

/// The arguments after `larp run <game> --execute`: the console, and the preset's budgets where larp's menu (its
/// `menu` file) chose none, as larp itself takes a chosen one only when the command line has none.
pub fn arguments(own: &str, menu: &str, measured_card: bool) -> Vec<String> {
    let mut out = vec!["--console".to_owned(), console(own).to_owned()];
    for v in for_card(measured_card) {
        let Some(name) = v.name.strip_prefix("--") else { continue };
        if get(menu, &name.replace('-', "_")).is_none_or(str::is_empty) {
            out.push(format!("{}={}", v.name, v.value));
        }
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
        let path = dir.join("settings.ini");
        let larp = |upscaler| {
            format!(
                "; larp's words\n[picture]\nupscaler = {upscaler} ; mine\nresolution = default\n\n[untested]\ntaa = on\n"
            )
        };
        std::fs::write(&path, larp("fsr")).unwrap();
        let mut file = File::ini(path.clone());
        // The menu in the game saves meanwhile.
        std::fs::write(&path, larp("off")).unwrap();
        file.set("frame_rate", "40").unwrap();
        file.set("taa", "off").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let want = "; larp's words\n[picture]\nupscaler = off\nresolution = default\nframe_rate = 40\n\n[untested]\ntaa = off\n";
        assert_eq!(text, want.replace("upscaler = off", "upscaler = off ; mine"));
        assert!(file.is("upscaler", "off"));
        assert_eq!(file.get("resolution"), None, "default is the game's own");
        // Nothing half-written stays behind, and a value cannot add a line of its own.
        assert!(!dir.join("settings.ini.new").exists());
        file.set("name", "a\nupscaler = dlss").unwrap();
        assert!(file.is("upscaler", "off"));
        // A file without [picture] gets one, and the launcher's own file keeps its way.
        assert_eq!(ini_with("", "frame_rate", "30"), "[picture]\nframe_rate = 30\n");
        assert_eq!(with("a=1\nb=2\n", "a", "3"), "b=2\na=3\n");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_the_game_menu_chose_wins() {
        // Nothing chosen yet: the preset's values.
        fn read<'a>(text: &'a str, keys: [&str; 4]) -> [Option<&'a str>; 4] {
            keys.map(|k| ini_get(text, k))
        }
        let fresh = with_shared("[picture]\ntaa = on\n", false, "series-s");
        let all = ["upscaler", "upscaler_mode", "frame_rate", "taa"];
        assert_eq!(read(&fresh, all), [Some("fsr"), Some("performance"), Some("30"), Some("on")]);
        // Chosen: kept, and no variable that would win over it. `default` is no choice.
        let menu = with_shared("upscaler = off\nframe_rate = 40\nframe_generation = default\n", false, "series-s");
        let keys = ["upscaler", "frame_rate", "frame_generation", "upscaler_mode"];
        assert_eq!(read(&menu, keys), [Some("off"), Some("40"), Some("off"), Some("performance")]);
        let env = variables("", true);
        for (name, _) in SHARED {
            assert!(!env.contains_key(name), "{name}");
        }
        assert_eq!(ini_get(&with_shared(&menu, true, "series-s"), "upscaler"), Some("fsr"));
        // The launcher's one Upscaler row.
        assert_eq!(upscaler(&menu), "off");
        let middle = with_upscaler(&menu, "balanced");
        assert_eq!((upscaler(&middle), ini_get(&middle, "upscaler")), ("balanced", Some("fsr")));
        assert_eq!(upscaler(&with_upscaler(&middle, "off")), "off");
        assert_eq!(upscaler("upscaler = dlss\n"), "dlss");
    }

    #[test]
    fn another_pc_starts_safe() {
        let here = variables("", true);
        let wanted = [("LARP_CONTROLS", "mnk"), ("LARP_KEYBOARD_DRIVING", "1"), ("LARP_NO_MODS", "1")];
        for (name, value) in wanted {
            assert_eq!(here[name], value, "{name}");
        }
        assert!(!here.contains_key("LARP_DISPLAY_MODE") && !here.contains_key("LARP_SKIP_INTRO"));
        let there = variables("keyboard_mouse=0\nfull_screen=1\nskip_intro=1\nfsr_version=4\n", false);
        let chosen = [("LARP_DISPLAY_MODE", "borderless"), ("LARP_SKIP_INTRO", "1"), ("LARP_FSR_VERSION", "4")];
        for (name, value) in chosen {
            assert_eq!(there[name], value, "{name}");
        }
        assert!(!there.contains_key("LARP_CONTROLS") && !there.contains_key("LARP_KEYBOARD_DRIVING"));
        // A version larp does not know stays out, and the preset's goes.
        assert_eq!(variables("fsr_version=5\n", false)["LARP_FSR_VERSION"], "3");
        // The card's budget only on the card it is for, and none where larp's menu chose one.
        assert_eq!(arguments("", "", true), ["--console", "series-s", "--stream-budget=2500"]);
        assert_eq!(arguments("console=series-x\n", "", false), ["--console", "series-x"]);
        assert_eq!(arguments("", "stream_budget=3000\n", true), ["--console", "series-s"]);
        assert_eq!(arguments("", "stream_budget=\n", true), ["--console", "series-s", "--stream-budget=2500"]);
    }

    /// The starts known to crash (larp's troubleshooting-and-crashes.md), none of which a choice here may make, nor
    /// anything larp's menu left in settings.ini: on Series S, a render scale of 1 (+0x2219650 during the boot screens)
    /// and another output size (+0x247af2d at the first frame). Variables that would win over the output size are never
    /// set, and a player's own do not reach larp (`work::clean`).
    #[test]
    fn no_choice_starts_a_known_crash() {
        let menus = ["", "upscaler_mode = native\n", "upscaler_mode = 1\n", "upscaler = off\nupscaler_mode = native\n"];
        for console in ["series-s", "series-x", "something else"] {
            let own = format!("console={console}\n");
            let series_s = console != "series-x";
            let env = variables(&own, true);
            let output = env.get("LARP_RESOLUTION").map(String::as_str);
            assert_eq!(output, series_s.then_some("1920x1080"), "{console}");
            for name in ["LARP_NATIVE_OUTPUT", "LARP_NATIVE_SIZE"] {
                assert!(!env.contains_key(name), "{console}: {name}");
            }
            assert_eq!(arguments(&own, "", true)[..2], ["--console", if series_s { "series-s" } else { "series-x" }]);
            for menu in menus.map(|m| format!("{m}resolution = 2560x1440\n")) {
                for choice in ["off", "performance", "balanced", "quality"] {
                    let ini = with_shared(&with_upscaler(&menu, choice), false, super::console(&own));
                    let mode = ini_get(&ini, "upscaler_mode").unwrap_or_default();
                    let whole = mode == "native" || mode == "1";
                    assert!(!(series_s && whole), "{console}, {menu:?}, {choice}: {mode}");
                }
            }
        }
    }

    /// Every variable and key the launcher sets is one that larp reads at the pinned commit, or one our patch adds: one
    /// renamed there would be dropped without a word. Needs a checkout of larp (PORT_GELLHORN_LARP, or a `larp` folder
    /// above this one): skipped without one.
    #[test]
    fn the_preset_is_what_larp_reads() {
        assert!(preset().iter().all(|v| !v.why.is_empty()), "every line has its reason");
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let named = std::env::var_os("PORT_GELLHORN_LARP").map(PathBuf::from);
        let near = here.ancestors().map(|a| a.join("larp"));
        let Some(larp) = named.into_iter().chain(near).find(|l| l.join(".git").exists()) else {
            eprintln!("skipped: no checkout of larp");
            return;
        };
        let own = "full_screen=1\nskip_intro=1\nfsr_version=4\n";
        let mut words: Vec<String> = variables(own, true).into_keys().map(|n| format!("\"{n}\"")).collect();
        words.extend(SHARED.iter().flat_map(|(name, key)| [format!("\"{name}\""), format!("\"{key}\"")]));
        for argument in arguments(own, "", true) {
            if let Some(name) = argument.strip_prefix("--") {
                let name = name.split('=').next().unwrap_or_default().replace('-', "_");
                words.push(format!("{name}: Option"));
                words.push(format!("\"{name}\""));
            }
        }
        let patch = include_str!("../../patches/larp-rx7600.patch");
        let patched = |word: &str| patch.lines().any(|l| l.starts_with('+') && l.contains(word));
        for word in words.into_iter().filter(|w| !patched(w)) {
            let found = std::process::Command::new("git")
                .arg("-C")
                .arg(&larp)
                .args(["grep", "-q", "-F", &word, crate::engine::COMMIT, "--", "*.rs"])
                .status()
                .unwrap();
            assert!(found.success(), "larp at {} does not read {word}", crate::engine::COMMIT);
        }
    }
}
