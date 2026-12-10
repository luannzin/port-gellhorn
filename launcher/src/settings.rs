//! Settings. `gellhorn.txt` holds the launcher's own choices as `key=value` lines. larp keeps its settings in
//! `settings.ini` beside the game's saves: its menu in the game (F10) and the launcher change that file together. The
//! preset is compiled in from presets\larp-rx7600.txt.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use crate::i18n::l;
use crate::pc::Pc;

/// Where everything is, from `%LOCALAPPDATA%` (or the folder after `--home`, for tests).
#[derive(Clone, Debug)]
pub struct Dirs {
    pub local: PathBuf,
}

/// The game's title id: the name of its folder in larp's data.
pub const TITLE: &str = "7952987A";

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

/// Whether settings.ini has a line for `key`, `default` too: something the player, F10 or the launcher wrote.
fn ini_has(text: &str, key: &str) -> bool {
    text.lines().filter_map(ini_entry).any(|(k, _)| k == key)
}

/// settings.ini with `key = value` in place of the key's last line, every comment kept, as larp's menu writes it. A key
/// the file does not have goes at the end of its section: [untested] for larp's untested ones, else [picture].
pub fn ini_with(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key} = {}", value.replace(['\r', '\n'], " "));
    let header = if LARP_KEYS[PICTURE..].contains(&key) { "[untested]" } else { "[picture]" };
    let mut lines: Vec<String> = text.trim_start_matches('\u{FEFF}').lines().map(str::to_owned).collect();
    if let Some(i) = lines.iter().rposition(|l| ini_entry(l).is_some_and(|(k, _)| k == key)) {
        lines[i] = line;
    } else if let Some(start) = lines.iter().position(|l| l.trim() == header) {
        let end =
            lines[start + 1..].iter().position(|l| l.trim().starts_with('[')).map_or(lines.len(), |n| start + 1 + n);
        let after = (start + 1..end).rev().find(|&i| ini_entry(&lines[i]).is_some()).unwrap_or(start);
        lines.insert(after + 1, line);
    } else {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push(header.to_owned());
        lines.push(line);
    }
    lines.join("\n") + "\n"
}

/// The keys of larp's options at the pinned commit (crates/larp-game/src/settings.rs, SETTINGS), in its order: the
/// first `PICTURE` on its page Picture, the others Untested. A key not among these larp ignores, with a warning in its
/// log. `the_preset_is_what_larp_reads` holds the list to larp's.
pub const LARP_KEYS: [&str; 104] = [
    "language",
    "resolution",
    "frame_rate",
    "upscaler",
    "upscaler_mode",
    "upscaler_sharpening",
    "hud_placement",
    "hud_scale",
    "exposure",
    "frame_generation",
    "frame_generator",
    "reflex",
    "antilag2",
    "texture_detail",
    "nvapi_cvv",
    "first_person",
    "scaling_mode",
    "taa",
    "motion_blur",
    "motion_blur_limit",
    "motion_blur_scale",
    "gamma",
    "sync_interval",
    "desired_fps",
    "directional_shadow_quality",
    "global_illumination_quality",
    "graphics_quality_preset",
    "lighting_quality",
    "local_shadow_quality",
    "mirror_quality",
    "particle_quality",
    "reflection_quality",
    "subsurface_scatter_quality",
    "tessellation",
    "texture_quality",
    "volumetrics_quality",
    "water_quality",
    "async_compute_enabled",
    "alpha_transmission",
    "bvh_quality",
    "damage_models_enabled",
    "decal_quality",
    "decoration_resolution_shift",
    "deepsurface_quality",
    "directional_screen_space_shadow_quality",
    "fur_display_quality",
    "grass_lod",
    "hair_gpu_memory_budget",
    "hair_simulation_quality",
    "lod_scale",
    "tex_lod_scale_global",
    "tex_lod_scale_mat_high",
    "tex_lod_scale_mat_med",
    "tex_lod_scale_mat_low",
    "tex_lod_scale_buildings",
    "tex_lod_scale_objects",
    "tex_lod_scale_hd",
    "tex_lod_scale_orphan_hd",
    "tex_lod_scale_lod",
    "tex_lod_scale_slod1",
    "tex_lod_scale_slod2",
    "tex_lod_scale_slod3",
    "tex_lod_scale_slod4",
    "small_cull_threshold",
    "max_tex_upgrades_per_frame",
    "texture_streaming_quality",
    "lens_flares_screen_res_div_exponent",
    "ped_max_texture_quality",
    "ped_prop_max_texture_quality",
    "pom_quality",
    "rt_directional_shadows",
    "rt_local_shadows",
    "rt_lod_light_shadows",
    "rt_dynamic_shadows",
    "shadow_alpha_shadow_quality",
    "shadow_alpha_tinted_shadows",
    "shadow_grass_shadows",
    "shadow_long_shadows",
    "shadow_particle_shadows",
    "shadow_soft_shadows",
    "sharpen_intensity",
    "ssro_sample_count",
    "transfer_queues_enabled",
    "tree_quality",
    "tree_tessellation_enabled",
    "imposter_quality",
    "vehicle_lod_bias",
    "vehicle_max_texture_quality",
    "vehicle_hd_count",
    "volumetrics_lighting_quality",
    "volumetrics_raymarch_resolution_unclamped",
    "water_lighting_quality",
    "water_reflection_res_x",
    "water_reflection_res_y",
    "water_reflection_ssr",
    "water_simulation_quality",
    "water_surface_wave_sim_quality",
    "water_tessellation_quality",
    "weapon_max_texture_quality",
    "world_height_shadow_quality",
    "map_msaa",
    "vrs_enabled",
    "timecycle_quality",
    "manual_mip_bias",
];

/// How many of `LARP_KEYS` are on larp's page Picture.
const PICTURE: usize = 23;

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

/// The preset's lines for the profile: a line marked "This card only" only with the RX 7600's.
fn for_card(profile: &Profile) -> impl Iterator<Item = Var> {
    let this_card = profile.this_card;
    preset().into_iter().filter(move |v| this_card || !v.why.starts_with("This card only"))
}

/// A quality profile: what settings.ini starts with (its column of `TABLE`; F10 changes each while playing), and
/// whether the preset's lines for the RX 7600 alone apply.
pub struct Profile {
    pub key: &'static str,
    pub name: &'static str,
    this_card: bool,
}

impl Profile {
    /// Its value for a key of `TABLE`: one of larp's for the key, or `default`, the title's own.
    pub fn value(&self, key: &str) -> Option<&'static str> {
        let column = PROFILES.iter().position(|p| p.key == self.key)?;
        TABLE.iter().find(|(k, _)| *k == key).map(|(_, values)| values[column])
    }

    /// The picture's size FSR draws at.
    fn mode(&self) -> &'static str {
        self.value("upscaler_mode").unwrap_or("performance")
    }
}

/// From the least the game can show to the most, in the order of `TABLE`'s columns.
pub const PROFILES: [Profile; 7] = [
    Profile { key: "potato", name: l("Potato: extreme, no grass, near detail only, blurry"), this_card: false },
    Profile { key: "minimum", name: l("Minimum: 4 GB cards, 8 GB of memory"), this_card: false },
    Profile { key: "low", name: l("Low: 6 GB cards"), this_card: false },
    Profile { key: "rx7600", name: l("RX 7600, as measured"), this_card: true },
    Profile { key: "standard", name: l("Standard: 8 GB cards"), this_card: false },
    Profile { key: "high", name: l("High: 12 GB cards"), this_card: false },
    Profile { key: "ultra", name: l("Ultra: 16 GB cards and 32 GB of memory"), this_card: false },
];

/// What each profile writes into larp's settings.ini: a key, and its value for each of `PROFILES` in their order. A
/// profile chosen writes them all, with FSR; at a start, a key without a line gets the profile's value. `default` is
/// the title's own value, on Series S (larp's log, 2026-12-08): lod_scale 1, small_cull_threshold 1, grass_lod 0.8,
/// manual_mip_bias -1.5, water reflection 512x256, ssro_sample_count 2, motion blur and particle shadows on,
/// decoration_resolution_shift 1, lens flares at a quarter of the screen, no vehicle in high detail, particles medium,
/// decals high, global illumination and lighting medium, people's textures ultra. Each value is one that larp offers for
/// its key (`the_preset_is_what_larp_reads`). Measured in the city on the RX 7600 and the Xeon (RESEARCH.md, section 13,
/// "From Potato to Ultra"): Potato 29.9 fps, Minimum 27.0, the RX 7600's 26.4, 0.6.2's profile 23.1. The frame follows
/// how many objects are drawn, so Low and the RX 7600's cut the world's detail as Minimum does.
#[rustfmt::skip]
pub const TABLE: &[(&str, [&str; 7])] = &[
    // The key, then potato, minimum, low, rx7600, standard, high, ultra.
    ("upscaler_mode", ["potato", "ultra performance", "performance", "performance", "performance", "quality", "ultra quality"]),
    ("texture_detail", ["3 levels down", "2 levels down", "1 level down", "1 level down", "full", "full", "full"]),
    ("lod_scale",                           ["0",      "0.25",    "0.25",    "0.25",    "0.5",     "default", "1.5"]),
    ("small_cull_threshold",                ["8",      "4",       "4",       "4",       "default", "default", "0.5"]),
    ("grass_lod",                           ["0",      "0.25",    "0.25",    "0.25",    "default", "1",       "1.5"]),
    ("manual_mip_bias",                     ["4",      "0",       "-0.5",    "default", "default", "default", "default"]),
    ("water_reflection_res_x",              ["128",    "256",     "256",     "default", "default", "1024",    "1024"]),
    ("water_reflection_res_y",              ["64",     "128",     "128",     "default", "default", "512",     "512"]),
    ("motion_blur",                         ["off",    "off",     "off",     "off",     "default", "default", "default"]),
    ("ssro_sample_count",                   ["1",      "1",       "default", "default", "default", "default", "4"]),
    ("lens_flares_screen_res_div_exponent", ["4",      "3",       "3",       "3",       "default", "default", "default"]),
    ("shadow_particle_shadows",             ["off",    "off",     "off",     "off",     "default", "default", "default"]),
    ("decoration_resolution_shift",         ["3",      "2",       "2",       "2",       "default", "default", "0"]),
    ("particle_quality",                    ["low",    "low",     "low",     "low",     "default", "default", "default"]),
    ("decal_quality",                       ["low",    "low",     "low",     "low",     "default", "default", "default"]),
    ("global_illumination_quality",         ["low",    "low",     "default", "default", "default", "default", "default"]),
    ("ped_max_texture_quality",             ["low",    "medium",  "default", "default", "default", "default", "default"]),
    ("ped_prop_max_texture_quality",        ["low",    "medium",  "default", "default", "default", "default", "default"]),
    ("vehicle_max_texture_quality",         ["low",    "default", "default", "default", "default", "default", "default"]),
    ("vehicle_hd_count",                    ["default", "default", "default", "default", "default", "1",      "2"]),
    ("alpha_transmission",                  ["low",    "default", "default", "default", "default", "default", "default"]),
    ("deepsurface_quality",                 ["low",    "default", "default", "default", "default", "default", "default"]),
    ("pom_quality",                         ["low",    "default", "default", "default", "default", "default", "default"]),
    ("fur_display_quality",                 ["low",    "default", "default", "default", "default", "default", "default"]),
    ("subsurface_scatter_quality",          ["low",    "default", "default", "default", "default", "default", "default"]),
    ("water_simulation_quality",            ["low",    "default", "default", "default", "default", "default", "default"]),
    ("water_surface_wave_sim_quality",      ["low",    "default", "default", "default", "default", "default", "default"]),
    ("lighting_quality",                    ["low",    "default", "default", "default", "default", "default", "default"]),
    ("damage_models_enabled",               ["off",    "default", "default", "default", "default", "default", "default"]),
];

/// The profile for this PC, by the card's memory and the PC's. A card whose size Windows does not say is taken for
/// an 8 GB one. Potato is the player's choice only.
pub fn auto(pc: &Pc) -> &'static Profile {
    let (card, ram) = (crate::pc::gb(pc.card_bytes), crate::pc::gb(pc.ram));
    let known = card > 0.0;
    // Minimum, Low, RX 7600, Ultra, High, Standard.
    &PROFILES[if ram < 11.5 || known && card < 5.5 {
        1
    } else if known && card < 7.5 {
        2
    } else if pc.measured() {
        3
    } else if card >= 15.5 && ram >= 31.0 {
        6
    } else if card >= 11.5 {
        5
    } else {
        4
    }]
}

/// The profile chosen in the launcher (`profile`), or the one for this PC.
pub fn profile(own: &str, pc: &Pc) -> &'static Profile {
    get(own, "profile").and_then(|k| PROFILES.iter().find(|p| p.key == k)).unwrap_or_else(|| auto(pc))
}

/// Whether ray tracing runs: unless turned off (`ray_tracing=off`). Off, larp drops the programs that trace, and the
/// light they leave unwritten shows wrong (RESEARCH.md, section 13): a way past a lost device, not a lower setting.
pub fn ray_tracing(own: &str) -> bool {
    get(own, "ray_tracing") != Some("off")
}

/// What the launcher changes by itself after an AMD card was lost as the world showed (`play::run_game`), so that the
/// player has nothing to do: first the frames that trace there are held back longer (`rt_hold`), the next time ray
/// tracing is off. The key it sets and its value, or None when ray tracing is off already.
pub fn after_lost_card(own: &str) -> Option<(&'static str, &'static str)> {
    if !ray_tracing(own) {
        None
    } else if get(own, "rt_hold") != Some("1") {
        Some(("rt_hold", "1"))
    } else {
        Some(("ray_tracing", "off"))
    }
}

/// What the launcher changes by itself after the game crashed while playing (`play::run_game`): first the copies and
/// command-list resets on the recording threads, not on workers of their own, and 256 MB of kept mip levels, not 512
/// (`steady=1`; a player's RX 7600S laptop crashed at random without them, 2026-12-09); the next time D3D12's
/// device-removed data too, about 3.6 ms a frame (`steady=2`). None after that.
pub fn after_crash(own: &str) -> Option<(&'static str, &'static str)> {
    match get(own, "steady") {
        None | Some("0") => Some(("steady", "1")),
        Some("1") => Some(("steady", "2")),
        _ => None,
    }
}

/// The player's own variables (`extra`: `NAME=value` apart by spaces), set last, so that they win over the preset.
/// Only `LARP_` names with a value, and none of those that F10 keeps in settings.ini or that set the output's size (a
/// known crash). The launcher's folders are set after these (`play::larp`).
pub fn extra(own: &str) -> impl Iterator<Item = (&str, &str)> {
    const NOT: [&str; 3] = ["LARP_RESOLUTION", "LARP_NATIVE_OUTPUT", "LARP_NATIVE_SIZE"];
    let name = |n: &str| n.starts_with("LARP_") && n.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    get(own, "extra").unwrap_or_default().split_whitespace().filter_map(|w| w.split_once('=')).filter(move |(n, v)| {
        name(n) && !v.is_empty() && !NOT.contains(n) && !SHARED.iter().any(|(shared, _)| shared == n)
    })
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

/// What settings.ini starts with for a key the launcher fills: the profile's (`TABLE`), the preset's others.
pub fn usual(key: &str, profile: &Profile) -> Option<&'static str> {
    profile.value(key).or_else(|| shared_default(key))
}

/// settings.ini with the usual value wherever nothing was chosen yet; all for `reset`. F10's four and texture detail
/// count as not chosen at `default` too, the other keys of `TABLE` only without a line, so that a `default` the player
/// or F10 wrote stays. Then `safe`.
pub fn with_shared(text: &str, reset: bool, console: &str, profile: &Profile) -> String {
    let f10 = |key: &str| key == "texture_detail" || SHARED.iter().any(|(_, k)| *k == key);
    let world = TABLE.iter().map(|(key, _)| *key).filter(|key| !f10(key));
    let mut out = text.to_owned();
    for key in SHARED.iter().map(|(_, key)| *key).chain(["texture_detail"]).chain(world) {
        let chosen = if f10(key) { ini_get(&out, key).is_some() } else { ini_has(&out, key) };
        if (reset || !chosen)
            && let Some(value) = usual(key, profile)
        {
            out = ini_with(&out, key, value);
        }
    }
    safe(&out, console, profile)
}

/// settings.ini with the cap of 30 frames a second, which the launcher wrote until 0.8.6, lifted to the preset's 60.
/// `play::run_game` does it once (`lifted_30` in the launcher's file), so a 30 the player chooses after that stays.
pub fn lift_30(text: &str) -> String {
    if ini_get(text, "frame_rate") == Some("30") { ini_with(text, "frame_rate", "60") } else { text.to_owned() }
}

/// settings.ini without a render scale of 1 on Series S, the profile's in its place: that console does not boot with
/// one (+0x2219650, larp's troubleshooting-and-crashes.md).
fn safe(text: &str, console: &str, profile: &Profile) -> String {
    if console == "series-s" && ini_get(text, "upscaler_mode").is_some_and(whole) {
        ini_with(text, "upscaler_mode", profile.mode())
    } else {
        text.to_owned()
    }
}

/// Keys an imported file does not set: the output's size, which the console and screen rows own (another one stops
/// Series S at its first frame), and larp's own keys that `larp run` reads (the shader cache's folder is the launcher's;
/// every pipeline kept needs 64 GB of memory).
const NOT_IMPORTED: [&str; 3] = ["resolution", "pipeline_cache_dir", "keep_graphics_pipelines"];

/// The most bytes an imported settings file may have: larp's own is about 30 KiB.
pub const IMPORT_MOST: u64 = 256 << 10;

/// larp's settings.ini `text` with what another settings file (`file`, from F10 or another player) sets: each entry
/// with a key of larp's options and a value, every other line of `text` kept, then `safe`. Also the keys taken and the
/// keys left out, each once.
pub fn import<'a>(text: &str, file: &'a str, console: &str, profile: &Profile) -> (String, Vec<&'a str>, Vec<&'a str>) {
    let (mut out, mut taken, mut left) = (text.to_owned(), Vec::new(), Vec::new());
    for (key, value) in file.trim_start_matches('\u{FEFF}').lines().filter_map(ini_entry) {
        let ours = LARP_KEYS.contains(&key) && !NOT_IMPORTED.contains(&key) && !value.is_empty();
        let list = if ours { &mut taken } else { &mut left };
        if !list.contains(&key) {
            list.push(key);
        }
        if ours {
            out = ini_with(&out, key, value);
        }
    }
    left.retain(|key| !taken.contains(key));
    (safe(&out, console, profile), taken, left)
}

/// A render scale of 1: `native`, or a number of 1 and more.
fn whole(mode: &str) -> bool {
    mode.eq_ignore_ascii_case("native") || mode.parse::<f64>().is_ok_and(|s| s >= 1.0)
}

/// settings.ini with a profile just chosen: FSR, and every key of `TABLE` at the profile's value, `default` too.
pub fn with_profile(text: &str, profile: &Profile) -> String {
    let fsr = ini_with(text, "upscaler", "fsr");
    TABLE.iter().fold(fsr, |out, (key, _)| ini_with(&out, key, profile.value(key).unwrap_or("default")))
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
pub fn variables(own: &str, profile: &Profile) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = for_card(profile)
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
    // The picture's size on Series S (`sized`), whatever settings.ini holds: another one stops at +0x247af2d.
    if console(own) == "series-s" {
        put("LARP_RESOLUTION", chosen_size(own).unwrap_or(SIZES[0]));
    }
    if !ray_tracing(own) {
        put("LARP_RAY_TRACING", "off");
    }
    // Ten seconds where larp's own hold on AMD is two (`after_lost_card`).
    if get(own, "rt_hold") == Some("1") {
        put("LARP_RT_HOLD_FRAMES", "300");
    }
    // After a crash while playing (`after_crash`).
    if let Some(steady) = get(own, "steady").filter(|s| ["1", "2"].contains(s)) {
        put("LARP_OPT_ASYNC_COPY", "0");
        put("LARP_OPT_ASYNC_RESET", "0");
        put("LARP_KEPT_MIPS_MB", "256");
        if steady == "2" {
            put("LARP_D3D12_DRED", "1");
        }
    }
    for (name, value) in extra(own) {
        put(name, value);
    }
    out
}

/// The arguments after `larp run <game> --execute`: the console, and the preset's budgets where larp's menu (its
/// `menu` file) chose none, as larp itself takes a chosen one only when the command line has none.
pub fn arguments(own: &str, menu: &str, profile: &Profile) -> Vec<String> {
    let mut out = vec!["--console".to_owned(), console(own).to_owned()];
    for v in for_card(profile) {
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

/// The picture's sizes on Series S: the console's own, and 2560x1440, whose UI memory larp's patch sizes as well
/// (RESEARCH.md, "Sixty shown at 1440p from the 1080p profile's render size": three minutes of the city, no error).
pub const SIZES: [&str; 2] = ["1920x1080", "2560x1440"];

fn chosen_size(own: &str) -> Option<&'static str> {
    SIZES.into_iter().find(|s| get(own, "size") == Some(*s))
}

/// The picture's size on Series S: the one chosen (`size`), else 2560x1440 where the main monitor has as many pixels
/// and the profile is the RX 7600's or one above it, else the console's own.
pub fn size(own: &str, pc: &Pc) -> &'static str {
    let big = pc.screen.0 >= 2560 && pc.screen.1 >= 1440;
    let strong = PROFILES[3..].iter().any(|p| p.key == profile(own, pc).key);
    chosen_size(own).unwrap_or(SIZES[usize::from(big && strong)])
}

/// The launcher's settings with the picture's size in them, chosen or not, for `variables`.
pub fn sized(own: &str, pc: &Pc) -> String {
    with(own, "size", size(own, pc))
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
        // A file without [picture] gets one, an untested key goes into [untested], and the launcher's own file keeps
        // its way.
        assert_eq!(ini_with("", "frame_rate", "30"), "[picture]\nframe_rate = 30\n");
        assert_eq!(ini_with("[picture]\na = 1\n", "lod_scale", "1"), "[picture]\na = 1\n\n[untested]\nlod_scale = 1\n");
        assert_eq!(with("a=1\nb=2\n", "a", "3"), "b=2\na=3\n");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_the_game_menu_chose_wins() {
        // Nothing chosen yet: the preset's values.
        fn read<'a>(text: &'a str, keys: [&str; 4]) -> [Option<&'a str>; 4] {
            keys.map(|k| ini_get(text, k))
        }
        let fresh = with_shared("[picture]\ntaa = on\n", false, "series-s", CARD);
        let all = ["upscaler", "upscaler_mode", "frame_rate", "taa"];
        assert_eq!(read(&fresh, all), [Some("fsr"), Some("performance"), Some("60"), Some("on")]);
        assert_eq!(ini_get(&fresh, "texture_detail"), Some("1 level down"), "the profile's");
        // Chosen: kept, and no variable that would win over it. `default` is no choice.
        let menu = with_shared("upscaler = off\nframe_rate = 40\nframe_generation = default\n", false, "series-s", CARD);
        let keys = ["upscaler", "frame_rate", "frame_generation", "upscaler_mode"];
        assert_eq!(read(&menu, keys), [Some("off"), Some("40"), Some("off"), Some("performance")]);
        assert_eq!(ini_get(&lift_30("[picture]\nframe_rate = 30\n"), "frame_rate"), Some("60"));
        assert_eq!(lift_30(&menu), menu, "a cap other than 30 stays");
        let env = variables("extra=LARP_UPSCALER=off LARP_TEXTURE_DETAIL=2\n", CARD);
        for (name, _) in SHARED {
            assert!(!env.contains_key(name), "{name}");
        }
        assert_eq!(env["LARP_TEXTURE_DETAIL"], "2", "as typed");
        assert_eq!(ini_get(&with_shared(&menu, true, "series-s", CARD), "upscaler"), Some("fsr"));
        // A profile chosen sets FSR at its size and its texture detail, over what F10 chose.
        let high = with_profile(&menu, &PROFILES[5]);
        assert_eq!(read(&high, keys), [Some("fsr"), Some("40"), Some("off"), Some("quality")]);
        assert_eq!(ini_get(&high, "texture_detail"), Some("full"));
        // And every key of the table, `default` too, over what was there.
        let potato = with_profile("[untested]\nlod_scale = 2\ngrass_lod = 4 ; mine\n", &PROFILES[0]);
        fn line<'a>(text: &'a str, key: &str) -> Option<&'a str> {
            text.lines().filter_map(ini_entry).rfind(|(k, _)| *k == key).map(|(_, v)| v)
        }
        for (key, values) in TABLE {
            assert_eq!(line(&high, key), Some(values[5]), "{key}");
            assert_eq!(line(&potato, key), Some(values[0]), "{key}");
        }
        // The launcher's one Upscaler row.
        assert_eq!(upscaler(&menu), "off");
        let middle = with_upscaler(&menu, "balanced");
        assert_eq!((upscaler(&middle), ini_get(&middle, "upscaler")), ("balanced", Some("fsr")));
        assert_eq!(upscaler(&with_upscaler(&middle, "off")), "off");
        assert_eq!(upscaler("upscaler = dlss\n"), "dlss");
    }

    #[test]
    fn another_pc_starts_safe() {
        let here = variables("", CARD);
        let wanted = [("LARP_CONTROLS", "mnk"), ("LARP_KEYBOARD_DRIVING", "1"), ("LARP_NO_MODS", "1")];
        for (name, value) in wanted {
            assert_eq!(here[name], value, "{name}");
        }
        assert!(!here.contains_key("LARP_DISPLAY_MODE") && !here.contains_key("LARP_SKIP_INTRO"));
        let there = variables("keyboard_mouse=0\nfull_screen=1\nskip_intro=1\nfsr_version=4\n", OTHER);
        let chosen = [("LARP_DISPLAY_MODE", "borderless"), ("LARP_SKIP_INTRO", "1"), ("LARP_FSR_VERSION", "4")];
        for (name, value) in chosen {
            assert_eq!(there[name], value, "{name}");
        }
        assert!(!there.contains_key("LARP_CONTROLS") && !there.contains_key("LARP_KEYBOARD_DRIVING"));
        // A version larp does not know stays out, and the preset's goes.
        assert_eq!(variables("fsr_version=5\n", OTHER)["LARP_FSR_VERSION"], "3");
        // The card's budget only on the card it is for, and none where larp's menu chose one.
        assert_eq!(arguments("", "", CARD), ["--console", "series-s", "--stream-budget=2500"]);
        assert_eq!(arguments("console=series-x\n", "", OTHER), ["--console", "series-x"]);
        assert_eq!(arguments("", "stream_budget=3000\n", CARD), ["--console", "series-s"]);
        assert_eq!(arguments("", "stream_budget=\n", CARD), ["--console", "series-s", "--stream-budget=2500"]);
    }

    const CARD: &Profile = &PROFILES[3];
    const OTHER: &Profile = &PROFILES[4];

    /// Updating from 0.6.2: the keys of the world's detail have no line yet, so the profile's go in at the start. A
    /// line the player or F10 wrote stays, `default` too; the recommended settings write the profile's every value.
    #[test]
    fn a_start_fills_what_has_no_line_and_keeps_the_rest() {
        let old = "[picture]\nupscaler = fsr\n\n[untested]\nlod_scale = default\ngrass_lod = 2\n";
        let played = with_shared(old, false, "series-s", CARD);
        assert!(played.contains("\nlod_scale = default\n") && ini_get(&played, "grass_lod") == Some("2"), "{played}");
        assert_eq!(ini_get(&played, "small_cull_threshold"), Some("4"), "the profile's");
        for (key, _) in TABLE {
            assert!(ini_has(&played, key), "{key}");
        }
        // In larp's sections, where its menu writes them, and nothing more at the next start.
        let untested = played.find("[untested]").unwrap();
        assert!(played.find("small_cull_threshold").unwrap() > untested);
        assert!(played.find("texture_detail").unwrap() < untested);
        assert_eq!(with_shared(&played, false, "series-s", CARD), played);
        let recommended = with_shared(&played, true, "series-s", CARD);
        let read = |key| ini_get(&recommended, key);
        assert_eq!((read("lod_scale"), read("grass_lod"), read("manual_mip_bias")), (Some("0.25"), Some("0.25"), None));
    }

    /// Another player's settings.ini: larp's options with a value go in, every other line of ours stays; the output's
    /// size, larp's own keys, unknown keys and empty values stay out; Series S never gets a render scale of 1.
    #[test]
    fn an_import_takes_larps_options_and_nothing_dangerous() {
        let ours = "; mine\n[picture]\nupscaler = fsr\nframe_rate = 30\n\n[untested]\nlod_scale = 0.35\n";
        let theirs = "\u{FEFF}[picture]\nresolution = 2560x1440\nupscaler_mode = native ; theirs\nframe_rate = 60\n\
                      gamma = \n[layer]\npipeline_cache_dir = D:\\x\n[untested]\nlod_scale = 0.25\nlod_scale = 0.5\n\
                      grass_lod = 0\nsomething = 1\n";
        let (text, taken, left) = import(ours, theirs, "series-s", CARD);
        assert_eq!(taken, ["upscaler_mode", "frame_rate", "lod_scale", "grass_lod"]);
        assert_eq!(left, ["resolution", "gamma", "pipeline_cache_dir", "something"]);
        assert!(text.starts_with("; mine\n[picture]\nupscaler = fsr\n"), "{text}");
        let read = |key| ini_get(&text, key);
        assert_eq!((read("frame_rate"), read("lod_scale"), read("grass_lod")), (Some("60"), Some("0.5"), Some("0")));
        assert_eq!(read("upscaler_mode"), Some("performance"), "no render scale of 1 on Series S");
        assert_eq!((read("resolution"), read("pipeline_cache_dir"), read("something")), (None, None, None));
        // On Series X the native size stays, as the player chose.
        assert_eq!(ini_get(&import(ours, theirs, "series-x", CARD).0, "upscaler_mode"), Some("native"));
    }

    #[test]
    fn each_pc_gets_its_profile_and_the_player_has_the_last_word() {
        let pc = |card_gb: u64, ram_gb: u64, card: &str| Pc {
            card: card.into(),
            card_bytes: card_gb << 30,
            ram: ram_gb << 30,
            ..Pc::default()
        };
        let auto = |p: Pc| auto(&p).key;
        assert_eq!(auto(pc(8, 16, "AMD Radeon RX 7600")), "rx7600");
        assert_eq!(auto(pc(8, 8, "AMD Radeon RX 7600")), "minimum", "8 GB of memory");
        assert_eq!(auto(pc(4, 16, "AMD Radeon RX 6500 XT")), "minimum");
        assert_eq!(auto(pc(6, 16, "AMD Radeon RX 5600 XT")), "low");
        assert_eq!(auto(pc(8, 16, "AMD Radeon RX 6600 XT")), "standard");
        assert_eq!(auto(pc(0, 32, "Some card")), "standard", "a size Windows does not say");
        assert_eq!(auto(pc(12, 32, "AMD Radeon RX 7700 XT")), "high");
        assert_eq!(auto(pc(16, 16, "AMD Radeon RX 9070 XT")), "high", "16 GB of memory");
        assert_eq!(auto(pc(16, 32, "AMD Radeon RX 9070 XT")), "ultra");
        assert_eq!(auto(pc(24, 64, "NVIDIA GeForce RTX 4090")), "ultra");
        assert_eq!(profile("profile=high\n", &pc(4, 8, "")).key, "high");
        assert_eq!(profile("profile=potato\n", &pc(24, 64, "")).key, "potato", "only when chosen");
        assert_eq!(profile("profile=auto\n", &pc(4, 8, "")).key, "minimum");
        // Ray tracing: on with every profile, off only when turned off.
        let min = &PROFILES[1];
        assert!(!variables("", min).contains_key("LARP_RAY_TRACING"));
        assert_eq!(variables("ray_tracing=off\n", CARD)["LARP_RAY_TRACING"], "off");
        // After a card lost as the world showed: a longer hold, then off, then nothing more to change.
        assert_eq!(after_lost_card(""), Some(("rt_hold", "1")));
        assert_eq!(after_lost_card("rt_hold=1\n"), Some(("ray_tracing", "off")));
        assert_eq!(after_lost_card("rt_hold=1\nray_tracing=off\n"), None);
        assert_eq!([after_crash(""), after_crash("steady=1\n"), after_crash("steady=2\n")], [
            Some(("steady", "1")),
            Some(("steady", "2")),
            None
        ]);
        let steady = variables("steady=2\n", CARD);
        assert_eq!((steady["LARP_OPT_ASYNC_COPY"].as_str(), steady["LARP_D3D12_DRED"].as_str()), ("0", "1"));
        assert_eq!(variables("steady=0\n", CARD)["LARP_OPT_ASYNC_COPY"], "1", "undone, the preset's");
        assert_eq!(variables("rt_hold=1\n", min)["LARP_RT_HOLD_FRAMES"], "300");
        assert!(!variables("", min).contains_key("LARP_RT_HOLD_FRAMES"));
        // The card's own lines only with its profile.
        assert_eq!(variables("", CARD)["LARP_KEPT_MIPS_MB"], "512");
        assert!(!variables("", min).contains_key("LARP_KEPT_MIPS_MB"));
        assert_eq!(arguments("profile=rx7600\n", "", min), ["--console", "series-s"]);
        // The player's own variables: LARP_ names with a value win; the others, and the dangerous ones, do not.
        let own = "extra=LARP_KEPT_MIPS_MB=256 LARP_X= larp_y=1 PATH=C:\\ LARP_RESOLUTION=2560x1440 LARP_RT_HOLD_FRAMES=300\n";
        let env = variables(own, CARD);
        assert_eq!((env["LARP_KEPT_MIPS_MB"].as_str(), env["LARP_RT_HOLD_FRAMES"].as_str()), ("256", "300"));
        assert_eq!(env["LARP_RESOLUTION"], "1920x1080");
        assert!(!env.contains_key("LARP_X") && !env.contains_key("PATH") && !env.contains_key("larp_y"));
    }

    /// On Series S, the picture is the main monitor's 2560x1440 from the RX 7600's profile up, unless the player chose.
    #[test]
    fn the_picture_is_the_monitors_from_the_rx_7600s_profile_up() {
        let pc = |w, h| Pc {
            card: "AMD Radeon RX 7600".into(),
            card_bytes: 8 << 30,
            ram: 16 << 30,
            screen: (w, h),
            ..Default::default()
        };
        assert_eq!(size("", &pc(2560, 1440)), "2560x1440");
        assert_eq!(size("", &pc(3840, 2160)), "2560x1440");
        assert_eq!(size("", &pc(1920, 1080)), "1920x1080");
        assert_eq!(size("", &pc(0, 0)), "1920x1080", "a monitor Windows did not say");
        assert_eq!(size("profile=low\n", &pc(2560, 1440)), "1920x1080");
        assert_eq!(size("size=1920x1080\n", &pc(2560, 1440)), "1920x1080");
        assert_eq!(size("size=\n", &pc(2560, 1440)), "2560x1440", "reset");
        assert_eq!(size("size=3840x2160\n", &pc(1920, 1080)), "1920x1080");
        let output = |own: &str| variables(&sized(own, &pc(2560, 1440)), CARD).get("LARP_RESOLUTION").cloned();
        assert_eq!(output("").as_deref(), Some("2560x1440"));
        assert_eq!(output("size=1920x1080\n").as_deref(), Some("1920x1080"));
        assert_eq!(output("console=series-x\n"), None);
        assert_eq!(variables("size=2560x1440 \n", CARD)["LARP_RESOLUTION"], "2560x1440");
    }

    /// The starts known to crash (larp's troubleshooting-and-crashes.md), none of which a choice here may make, nor
    /// anything larp's menu left in settings.ini: on Series S, a render scale of 1 (+0x2219650 during the boot screens)
    /// and an output size other than 1920x1080 or 2560x1440 (+0x247af2d at the first frame). Variables that would win
    /// over the output size are never set, and a player's own do not reach larp (`work::clean`).
    #[test]
    fn no_choice_starts_a_known_crash() {
        let menus = ["", "upscaler_mode = native\n", "upscaler_mode = 1\n", "upscaler = off\nupscaler_mode = native\n"];
        for console in ["series-s", "series-x", "something else"] {
            let own = format!("console={console}\n");
            let series_s = console != "series-x";
            let own = format!("{own}extra=LARP_NATIVE_OUTPUT=2560x1440 LARP_NATIVE_SIZE=1 LARP_UPSCALER_SCALE=native\n");
            let env = variables(&own, CARD);
            let output = env.get("LARP_RESOLUTION").map(String::as_str);
            assert_eq!(output, series_s.then_some("1920x1080"), "{console}");
            for name in ["LARP_NATIVE_OUTPUT", "LARP_NATIVE_SIZE", "LARP_UPSCALER_SCALE"] {
                assert!(!env.contains_key(name), "{console}: {name}");
            }
            assert_eq!(arguments(&own, "", CARD)[..2], ["--console", if series_s { "series-s" } else { "series-x" }]);
            for menu in menus.map(|m| format!("{m}resolution = 2560x1440\n")) {
                for choice in ["off", "performance", "balanced", "quality"] {
                    for profile in &PROFILES {
                        let ini = with_shared(&with_upscaler(&menu, choice), false, super::console(&own), profile);
                        let chosen = with_shared(&with_profile(&menu, profile), false, super::console(&own), profile);
                        for ini in [ini, chosen] {
                            let mode = ini_get(&ini, "upscaler_mode").unwrap_or_default();
                            let whole = mode == "native" || mode == "1";
                            assert!(!(series_s && whole), "{console}, {menu:?}, {choice}: {mode}");
                        }
                    }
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
        let own = "full_screen=1\nskip_intro=1\nfsr_version=4\nray_tracing=off\nrt_hold=1\n";
        let mut words: Vec<String> = variables(own, CARD).into_keys().map(|n| format!("\"{n}\"")).collect();
        words.extend(SHARED.iter().flat_map(|(name, key)| [format!("\"{name}\""), format!("\"{key}\"")]));
        words.push("\"texture_detail\"".to_owned());
        for argument in arguments(own, "", CARD) {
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
        // larp's options as its settings.rs at the pinned commit and the patch's lines for it have them: the same keys
        // as the launcher's list, and each value of the profiles' table one that larp offers for its key.
        let file = "crates/larp-game/src/settings.rs";
        let show = format!("{}:{file}", crate::engine::COMMIT);
        let old = std::process::Command::new("git").arg("-C").arg(&larp).args(["show", &show]).output().unwrap();
        let old = String::from_utf8(old.stdout).unwrap();
        let options = options(&old, patch, file);
        assert_eq!(options.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), LARP_KEYS);
        assert_eq!(old.lines().filter(|l| l.trim_start().starts_with("key: \"")).count(), PICTURE, "on Picture");
        let mut missing = Vec::new();
        for (key, values) in TABLE {
            let (_, text) = options.iter().find(|(k, _)| k == key).unwrap_or_else(|| panic!("larp has no {key}"));
            for value in values.iter().filter(|v| **v != "default") {
                let choice = format!("c(\"{value}\"");
                let named = |name: &str| {
                    let all = format!("const {name}:");
                    text.contains(name) && old.lines().any(|l| l.starts_with(&all) && l.contains(&choice))
                };
                let found = text.contains(&choice) || named("QUALITY") || named("SWITCH");
                let said = format!("{key} = {value}");
                if !found && !missing.contains(&said) {
                    missing.push(said);
                }
            }
        }
        assert!(missing.is_empty(), "larp at {} offers none of: {}", crate::engine::COMMIT, missing.join(", "));
    }

    #[test]
    fn a_choice_the_patch_adds_counts_for_its_own_option() {
        // A file of eight lines, and a patch that adds a choice on a line of its own under its option's key, changes
        // another option's line and adds an option.
        let old = "const QUALITY: &[Choice] = &[c(\"low\", 0.0)];\nSetting {\n    key: \"upscaler_mode\",\n\
                   choices: &[\nc(\"native\", 1.0),\n],\n},\nuntested(\"lod_scale\", &[c(\"1\", 1.0)]),\n";
        let patch = "diff --git a/other.rs b/other.rs\n@@ -1,1 +1,1 @@\n+    key: \"elsewhere\",\n\
                     diff --git a/f.rs b/f.rs\n--- a/f.rs\n+++ b/f.rs\n\
                     @@ -5,3 +5,4 @@ x\n c(\"native\", 1.0),\n+c(\"potato\", 0.25),\n ],\n },\n\
                     @@ -8,1 +9,2 @@\n-untested(\"lod_scale\", &[c(\"1\", 1.0)]),\n\
                     +untested(\"lod_scale\", &[c(\"0\", 0.0), c(\"1\", 1.0)]),\n+untested(\"new_key\", &[c(\"2\", 2.0)]),\n";
        let got = options(old, patch, "f.rs");
        let keys: Vec<&str> = got.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["upscaler_mode", "lod_scale", "new_key"]);
        assert!(got[0].1.contains("c(\"potato\"") && !got[0].1.contains("c(\"0\""), "{}", got[0].1);
        assert!(got[1].1.contains("c(\"0\"") && got[2].1.contains("c(\"2\""));
    }

    /// The key a line of larp-game's settings.rs starts an option with: `key: "…"` or `untested("…"`.
    fn key_of(line: &str) -> Option<&str> {
        let line = line.trim_start();
        line.strip_prefix("key: \"").or_else(|| line.strip_prefix("untested(\""))?.split('"').next()
    }

    /// larp's options, each key with its lines, from `file` as it was (`old`) and the lines the patch adds to it. A line
    /// added goes to the option it starts, or else to the one above it.
    fn options(old: &str, patch: &str, file: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        // For each line of `old`, the option it is in.
        let mut owner = Vec::new();
        for line in old.lines() {
            if let Some(key) = key_of(line) {
                out.push((key.to_owned(), String::new()));
            }
            if let Some((_, text)) = out.last_mut() {
                text.push_str(line);
                text.push('\n');
            }
            owner.push(out.len().checked_sub(1));
        }
        let part = patch.split("diff --git ").find(|p| p.starts_with(&format!("a/{file} "))).unwrap_or_default();
        // The next line of `old`, from 0, as the hunks (`@@ -line,count …`) go through it.
        let mut next = 0;
        for line in part.lines().skip_while(|l| !l.starts_with("@@")) {
            if let Some(range) = line.strip_prefix("@@ -") {
                let from = range.split([',', ' ']).next().and_then(|n| n.parse::<usize>().ok());
                next = from.unwrap_or(1).saturating_sub(1);
            } else if let Some(added) = line.strip_prefix('+') {
                let to = match key_of(added) {
                    Some(key) => out.iter().position(|(k, _)| k == key).or_else(|| {
                        out.push((key.to_owned(), String::new()));
                        Some(out.len() - 1)
                    }),
                    None => next.checked_sub(1).and_then(|i| owner.get(i).copied().flatten()),
                };
                if let Some(i) = to {
                    out[i].1.push_str(added);
                    out[i].1.push('\n');
                }
            } else {
                // A line kept or gone.
                next += 1;
            }
        }
        out
    }
}
