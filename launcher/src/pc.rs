//! What this PC is, and whether the game can run on it. Only reads.

use std::path::Path;

use crate::i18n::{l, t, tenth, tf};
use crate::settings::Dirs;
use crate::win;

const GB: f64 = 1024.0 * 1024.0 * 1024.0;
/// Measured: what the game has in use of a 16 GB PC.
pub const FREE_RAM_GB: f64 = 12.5;
const PAGE_FILE_GB: f64 = 32.0;
/// Measured: 1.2 GB of build, 3.9 GB of caches, and room for the source and the libraries.
pub const DISK_GB: f64 = 10.0;
/// For the ready-made engine: 0.13 GB an engine, three of them while one is put in place, and up to 2.5 GB that the
/// first start of a new translator writes (the old translations go before it, `cache::tidy`).
pub const GET_GB: f64 = 3.0;

/// What getting the engine takes of the disk: building it, or getting it ready-made.
pub fn needed_gb(build: bool) -> f64 {
    if build { DISK_GB } else { GET_GB }
}

pub fn gb(bytes: u64) -> f64 {
    bytes as f64 / GB
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pc {
    pub windows: u32,
    pub card: String,
    pub card_bytes: u64,
    pub driver: String,
    pub cpu: String,
    pub threads: usize,
    pub avx2: bool,
    pub ram: u64,
    pub page_file: u64,
    pub disk_free: u64,
    pub elevated: bool,
    /// The main monitor's width and height in pixels.
    pub screen: (u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Good,
    /// The game may run badly.
    Doubt,
    /// The game cannot run.
    Bad,
}

pub struct Row {
    pub name: &'static str,
    pub value: String,
    pub state: State,
    /// What to do about it, or where a limit comes from.
    pub note: String,
}

pub fn look(dirs: &Dirs) -> Pc {
    let memory = win::memory();
    // Each display adapter has a numbered key. The one with the most memory is the card.
    let card = (0..16)
        .filter_map(|n| {
            let key =
                format!(r"SYSTEM\CurrentControlSet\Control\Class\{{4d36e968-e325-11ce-bfc1-08002be10318}}\{n:04}");
            let name = win::registry_text(&key, "DriverDesc")?;
            let bytes = win::registry_number(&key, "HardwareInformation.qwMemorySize").unwrap_or(0);
            Some((bytes, name, win::registry_text(&key, "DriverVersion").unwrap_or_default()))
        })
        .max_by_key(|c| c.0)
        .unwrap_or_default();
    let windows = win::registry_text(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber");
    Pc {
        windows: windows.and_then(|b| b.parse().ok()).unwrap_or(0),
        card: card.1,
        card_bytes: card.0,
        driver: card.2,
        cpu: win::registry_text(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
            .unwrap_or_default(),
        threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
        avx2: std::arch::is_x86_feature_detected!("avx2"),
        ram: memory.total,
        page_file: memory.page_file,
        disk_free: win::disk_free(&dirs.local),
        elevated: win::elevated(),
        screen: win::screen(),
    }
}

impl Pc {
    /// The card every number here was measured on: the desktop RX 7600 alone, not the laptop parts (7600S, 7600M,
    /// 7600M XT, with less power and a narrower link) nor the 16 GB 7600 XT.
    pub fn measured(&self) -> bool {
        self.card.split_once("RX 7600").is_some_and(|(_, rest)| rest.trim().is_empty())
    }

    /// An AMD card, whose device larp can lose as the world shows (RESEARCH.md, section 13).
    pub fn amd(&self) -> bool {
        self.card.contains("AMD") || self.card.contains("Radeon")
    }

    pub fn rows(&self) -> Vec<Row> {
        let row = |name, value: String, state, note: String| Row { name, value, state, note };
        let or = |good: bool, state| if good { State::Good } else { state };
        let size = |bytes: u64| format!("{} GB", tenth(gb(bytes)));
        let none = String::new;
        let unless = |good: bool, note: String| if good { none() } else { note };
        let mut out = Vec::new();

        let windows = self.windows >= 19045;
        out.push(row(
            l("Windows"),
            format!("{} ({})", if self.windows >= 22000 { 11 } else { 10 }, self.windows),
            or(windows, State::Doubt),
            unless(windows, t("Needs Windows 10 22H2 or newer.")),
        ));
        out.push(row(
            l("Started"),
            if self.elevated { t("as administrator") } else { t("normally") },
            or(!self.elevated, State::Bad),
            unless(
                !self.elevated,
                t("Close it and start it normally. As administrator, the card's driver would not find what it prepared before."),
            ),
        ));
        let vram = gb(self.card_bytes) >= 7.5;
        out.push(row(
            l("Card"),
            format!("{}, {}", self.card, size(self.card_bytes)),
            or(vram, State::Doubt),
            match (vram, self.measured()) {
                (false, _) => t("8 GB or more is what it was made for. With less, it starts with the Minimum or Low profile, which nobody has tested yet."),
                (true, true) => t("This is the card it was tested on. Every number here comes from it."),
                (true, false) => t("Nobody tested this card yet. It starts with the safe settings."),
            },
        ));
        out.push(row(l("Driver"), self.driver.clone(), State::Good, none()));
        out.push(row(
            l("Processor"),
            format!("{}, {}", self.cpu, tf("{} threads", &[&self.threads.to_string()])),
            or(self.avx2, State::Bad),
            unless(self.avx2, t("It lacks AVX2, instructions that the game uses.")),
        ));
        let ram = gb(self.ram) >= 15.0;
        out.push(row(
            l("Memory"),
            size(self.ram),
            or(ram, State::Doubt),
            unless(ram, t("16 GB is the least it was tested with. With 8 GB it starts with the Minimum profile, and the page file must hold 32 GB or more.")),
        ));
        // Windows counts a few MB less than was set. With 32 GB of memory the page file matters less.
        let page_file = gb(self.page_file) >= PAGE_FILE_GB - 0.1 || gb(self.ram) >= 31.0;
        out.push(row(
            l("Page file"),
            size(self.page_file),
            or(page_file, State::Doubt),
            unless(
                page_file,
                t("It was tested with 32 GB beside 16 GB of memory. You can change it in Windows: About, Advanced system settings, Performance, Advanced."),
            ),
        ));
        // The ready-made engine where there is one.
        let need = needed_gb(!crate::update::on());
        let disk = gb(self.disk_free) >= need;
        out.push(row(
            l("Free disk"),
            size(self.disk_free),
            or(disk, State::Doubt),
            unless(disk, tf("{} GB are needed to get ready.", &[&format!("{need:.0}")])),
        ));
        out
    }

    /// Nothing on it stops the game.
    pub fn able(&self) -> bool {
        self.rows().iter().all(|r| r.state != State::Bad)
    }
}

/// The free memory, and the programs that use the most when there is too little of it.
pub struct Free {
    pub gb: f64,
    pub biggest: Vec<(String, u64)>,
}

pub fn free() -> Free {
    let gb = gb(win::memory().free);
    let mut biggest = if gb < FREE_RAM_GB { win::biggest(4) } else { Vec::new() };
    // Closing a small one helps nobody.
    biggest.retain(|(_, bytes)| *bytes > 256 << 20);
    Free { gb, biggest }
}

/// What is wrong with the player's own game file, if anything. Reads its folder, never writes there.
pub fn game_problem(exe: &Path) -> Option<String> {
    const VERSION: &str = "1.0.2.1";
    let name = exe.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if !name.eq_ignore_ascii_case("game_scarlett_master.exe") {
        return Some(tf("{} is not the game's program.", &[&name]));
    }
    if let Err(e) = std::fs::File::open(exe) {
        return Some(tf("Cannot read {}: {}", &[&name, &e.to_string()]));
    }
    let folder = exe.parent().unwrap_or(exe);
    let config = match std::fs::read(folder.join("MicrosoftGame.Config")) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => return Some(tf("Cannot read {}: {}", &["MicrosoftGame.Config", &e.to_string()])),
    };
    let version = identity_version(&config).unwrap_or("?");
    (version != VERSION).then(|| tf("This is version {}. Only {} works.", &[version, VERSION]))
}

/// `Version` of the `<Identity …>` element.
fn identity_version(config: &str) -> Option<&str> {
    let identity = config.split_once("<Identity")?.1.split('>').next()?;
    identity.split_once(" Version=\"")?.1.split('"').next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::folder;

    fn pc() -> Pc {
        Pc {
            windows: 19045,
            card: "AMD Radeon RX 7600".into(),
            card_bytes: 8_573_157_376,
            threads: 28,
            avx2: true,
            ram: 16 << 30,
            page_file: 32 << 30,
            disk_free: 100 << 30,
            ..Pc::default()
        }
    }

    #[test]
    fn the_owners_pc_is_good_and_others_hear_why_not() {
        assert!(pc().rows().iter().all(|r| r.state == State::Good));
        assert!(pc().measured() && pc().able());
        let admin = Pc { elevated: true, ..pc() };
        assert!(!admin.able());
        let old = Pc { avx2: false, ..pc() };
        assert!(!old.able());
        let small = Pc { ram: 8 << 30, page_file: 4 << 30, card: "Radeon RX 7600 XT".into(), ..pc() };
        assert!(small.able() && !small.measured());
        for laptop in ["AMD Radeon RX 7600S", "AMD Radeon RX 7600M", "AMD Radeon RX 7600M XT"] {
            assert!(!Pc { card: laptop.into(), ..pc() }.measured(), "{laptop}");
        }
        assert_eq!(small.rows().iter().filter(|r| r.state == State::Doubt).count(), 2);
        // Every doubt says what it is about.
        assert!(small.rows().iter().all(|r| r.state == State::Good || !r.note.is_empty()));
    }

    #[test]
    fn the_game_folder() {
        let dir = folder("game");
        let exe = dir.join("game_scarlett_master.exe");
        assert!(game_problem(&dir.join("other.exe")).is_some());
        assert!(game_problem(&exe).is_some());
        std::fs::write(&exe, "").unwrap();
        assert!(game_problem(&exe).is_some());
        let config = |v: &str| {
            format!(
                "\u{feff}<?xml version=\"1.0\"?>\n<Game configVersion=\"1\">\n<Identity Name=\"x\" Publisher=\"y\" Version=\"{v}\" />"
            )
        };
        std::fs::write(dir.join("MicrosoftGame.Config"), config("1.0.2.1")).unwrap();
        assert_eq!(game_problem(&exe), None);
        std::fs::write(dir.join("MicrosoftGame.Config"), config("1.0.3.0")).unwrap();
        assert!(game_problem(&exe).unwrap().contains("1.0.3.0"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
