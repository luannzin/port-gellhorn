//! A report of a problem: one zip on the player's disk, which the player sends or not. No names, no paths, no dumps.

use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::i18n::tf;
use crate::pc::Pc;
use crate::settings::{self, Dirs, File};
use crate::{engine, nvidia, play, win};

/// What is taken from the start of a long log: the PC, the card, the settings.
const HEAD: u64 = 64 << 10;
/// What is taken from the end of a log.
const TAIL: u64 = 512 << 10;
/// The game's logs in a report, newest first: a PC can have had runs that ended in different ways.
const LOGS: usize = 3;

/// Names of this PC that must not be in a report.
fn private() -> Vec<String> {
    let var = |name: &str| std::env::var(name).ok();
    let mut out: Vec<String> = ["USERNAME", "COMPUTERNAME", "USERDOMAIN"].iter().filter_map(|n| var(n)).collect();
    // The folder of the profile may have another name than the user.
    let profile = var("USERPROFILE").unwrap_or_default();
    out.extend(Path::new(&profile).file_name().map(|n| n.to_string_lossy().into_owned()));
    out.retain(|w| w.chars().count() > 2);
    out.sort_by_key(|w| std::cmp::Reverse(w.len()));
    out.dedup();
    out
}

/// `text` without paths and without `words`.
fn scrub(text: &str, words: &[String]) -> String {
    let mut out: String = text.lines().map(|l| no_paths(l) + "\n").collect();
    for word in words {
        out = replace_ignoring_case(&out, word, "<private>");
    }
    out
}

/// A path begins with a drive letter or `\\` and ends at a character that no path can have (a space can be in one). Of
/// it stays only the last part, and that only when it looks like a file: a folder may be named after a person.
fn no_paths(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let slash = |c: char| c == '\\' || c == '/';
    let at = |i: usize| chars.get(i).copied().unwrap_or(' ');
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let after_letter = i > 0 && chars[i - 1].is_ascii_alphanumeric();
        let drive = at(i).is_ascii_alphabetic() && at(i + 1) == ':' && slash(at(i + 2)) && !after_letter;
        let share = at(i) == '\\' && at(i + 1) == '\\' && !after_letter;
        if !drive && !share {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let ends = |&e: &usize| matches!(chars[e], '"' | '<' | '>' | '|' | '*' | '?' | ':' | '\t');
        let mut end = (i + 3..chars.len()).find(ends).unwrap_or(chars.len());
        // The next path's drive letter.
        if at(end) == ':' && slash(at(end + 1)) && end > i + 3 {
            end -= 1;
        }
        let path: String = chars[i..end].iter().collect();
        let name = path.rsplit(slash).next().unwrap_or_default();
        out.push_str("<path>");
        if looks_like_a_file(name) {
            out.push('\\');
            out.push_str(name);
        }
        i = end;
    }
    out
}

/// A name with an ending of up to four letters: `play.log`, or `play.log, and more words`.
fn looks_like_a_file(name: &str) -> bool {
    let ending = |s: &str| s.chars().take_while(char::is_ascii_alphanumeric).count();
    name.split('.').skip(1).any(|s| (1..=4).contains(&ending(s)) && s.starts_with(|c: char| c.is_ascii_alphabetic()))
}

fn replace_ignoring_case(text: &str, word: &str, with: &str) -> String {
    let (low, want) = (text.to_lowercase(), word.to_lowercase());
    // Lower case can have another length (Turkish İ). Then the places do not fit, and every line with it goes.
    if low.len() != text.len() {
        return text
            .lines()
            .map(|l| if l.to_lowercase().contains(&want) { format!("{with}\n") } else { format!("{l}\n") })
            .collect();
    }
    let mut out = String::new();
    let mut from = 0;
    for (at, _) in low.match_indices(&want) {
        out.push_str(&text[from..at]);
        out.push_str(with);
        from = at + want.len();
    }
    out + &text[from..]
}

/// The start and the end of a file: all of it when it is short.
fn ends(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let mut bytes = Vec::new();
    if size > HEAD + TAIL {
        (&mut file).take(HEAD).read_to_end(&mut bytes).ok()?;
        bytes.extend_from_slice(b"\n[...]\n");
        file.seek(SeekFrom::Start(size - TAIL)).ok()?;
    }
    file.read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// What the launcher knows, as text.
fn facts(dirs: &Dirs, own: &File, pc: &Pc) -> String {
    let heap = match nvidia::has(pc).then(|| nvidia::heap(dirs)) {
        None => String::new(),
        Some(None) => "NVIDIA shader heap: unknown\n".to_owned(),
        Some(Some(h)) => format!("NVIDIA shader heap: {} MiB{}\n", h.mb, if h.ours { ", larp's profile" } else { "" }),
    };
    let mut out = format!(
        "Port Gellhorn launcher {}\nEngine: {:?}, from {}, {}\nWindows {}\nCard: {}, {} MB, driver {}\n{heap}Processor: \
         {}, {} threads\nMemory: {} MB, free {} MB\nPage file: {} MB\nFree disk: {} MB\nMonitor: {}x{}\nLast exit: {}\n\n\
         Settings\n",
        env!("CARGO_PKG_VERSION"),
        engine::status(dirs),
        engine::said(dirs, "from"),
        engine::said(dirs, "made"),
        pc.windows,
        pc.card,
        pc.card_bytes >> 20,
        pc.driver,
        pc.cpu,
        pc.threads,
        pc.ram >> 20,
        win::memory().free >> 20,
        pc.page_file >> 20,
        pc.disk_free >> 20,
        pc.screen.0,
        pc.screen.1,
        own.get("last_exit").unwrap_or("none"),
    );
    let profile = settings::profile(&own.text, pc);
    out.push_str(&format!("profile {}\n", profile.key));
    for (name, value) in settings::variables(&settings::sized(&own.text, pc), profile) {
        out.push_str(&format!("{name}={value}\n"));
    }
    let menu = fs::read_to_string(dirs.menu_file()).unwrap_or_default();
    out.push_str(&settings::arguments(&own.text, &menu, profile).join(" "));
    for (name, path) in [("settings.ini", dirs.larp_settings()), ("menu_style.ini", dirs.menu_file())] {
        out.push_str(&format!("\n\n{name}\n"));
        out.push_str(&fs::read_to_string(path).unwrap_or_default());
    }
    out
}

/// Writes the zip and says where it is.
pub fn make(dirs: &Dirs, own: &File, pc: &Pc) -> Result<PathBuf, String> {
    let words = private();
    let folder = dirs.own().join("reports");
    let path = folder.join(format!("report-{}.zip", win::stamp()));
    let cannot = |e: &dyn std::fmt::Display| tf("Cannot write {}: {}", &[&path.display().to_string(), &e.to_string()]);
    fs::create_dir_all(&folder).map_err(|e| cannot(&e))?;
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).map_err(|e| cannot(&e))?);
    let mut parts = vec![("report.txt".to_owned(), Some(facts(dirs, own, pc)))];
    // Under their own names: the time each run started, to set beside the times in crashes.log.
    for log in play::logs(dirs).into_iter().take(LOGS) {
        parts.push((log.file_name().unwrap_or_default().to_string_lossy().into_owned(), ends(&log)));
    }
    // What larp writes when the game stops with a fault: addresses and codes, no memory.
    parts.push(("crashes.log".to_owned(), ends(&dirs.title_data().join("crashes.log"))));
    parts.push(("build.log".to_owned(), ends(&engine::log(dirs))));
    for (name, text) in parts {
        if let Some(text) = text {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| cannot(&e))?;
            zip.write_all(scrub(&text, &words).as_bytes()).map_err(|e| cannot(&e))?;
        }
    }
    zip.finish().map_err(|e| cannot(&e))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::folder;

    #[test]
    fn paths_and_names_are_gone() {
        // The longer one first, as `private` sorts them.
        let words = vec!["MARIA-PC".to_owned(), "Maria".to_owned()];
        for (line, want) in [
            (r#"open "C:\Users\Maria\My Games\game.exe": denied"#, r#"open "<path>\game.exe": denied"#),
            (r"log D:/secret place/play.log, next", r"log <path>\play.log, next"),
            (r"share \\server\people\maria\x.txt", r"share <path>\x.txt"),
            (r"verbatim \\?\C:\Users\Maria\x.txt", r"verbatim <path><path>\x.txt"),
            (r"from C:\Users\Maria\a.txt to D:\secret\b.txt: no", r"from <path>\a.txt to <path>\b.txt: no"),
            (r"in C:\Games (a secret one)\sub\play.log", r"in <path>\play.log"),
            (r"the folder E:\secret of v1.0", "the folder <path>"),
            (r#"debug "C:\\Users\\Maria\\x.rs""#, r#"debug "<path>\x.rs""#),
            (r"hello maria on maria-pc", "hello <private> on <private>"),
            ("frame_rate = 30", "frame_rate = 30"),
            ("https://nuget.org/x", "https://nuget.org/x"),
            ("12:30:01 a ratio of 1:2", "12:30:01 a ratio of 1:2"),
        ] {
            let got = scrub(line, &words);
            assert_eq!(got.trim_end(), want);
        }
    }

    #[test]
    fn a_report_has_no_names_and_no_dumps() {
        let dirs = Dirs { local: folder("report") };
        let user = std::env::var("USERNAME").unwrap();
        let game = r"C:\Games of Somebody\game_scarlett_master.exe";
        let mut own = File::open(dirs.own_file());
        own.set("game", game).unwrap();
        fs::create_dir_all(dirs.logs()).unwrap();
        fs::create_dir_all(dirs.title_data().join("dumps")).unwrap();
        fs::write(dirs.title_data().join(r"dumps\x.dmp"), "dump").unwrap();
        for stamp in ["20261202-120000", "20261202-130000", "20261202-140000"] {
            fs::write(dirs.logs().join(format!("gellhorn-{stamp}.log")), format!("user {user}\ngame {game}\n"))
                .unwrap();
        }
        // The newest is long: its start and its end come along.
        let long = format!("card here\n{}the end\n", "a line in the middle\n".repeat(40_000));
        fs::write(dirs.logs().join("gellhorn-20261202-150000.log"), long).unwrap();
        let path = make(&dirs, &own, &Pc::default()).unwrap();
        let mut zip = zip::ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
        let names: Vec<String> = (0..zip.len()).map(|i| zip.by_index(i).unwrap().name().to_owned()).collect();
        let logs = ["gellhorn-20261202-150000.log", "gellhorn-20261202-140000.log", "gellhorn-20261202-130000.log"];
        assert_eq!(names, [&["report.txt"][..], &logs].concat());
        let mut newest = String::new();
        zip.by_name(logs[0]).unwrap().read_to_string(&mut newest).unwrap();
        assert!(newest.starts_with("card here\n") && newest.contains("\n[...]\n") && newest.ends_with("the end\n"));
        assert!(newest.len() < 600 << 10);
        for i in 0..zip.len() {
            let mut text = String::new();
            zip.by_index(i).unwrap().read_to_string(&mut text).unwrap();
            let low = text.to_lowercase();
            assert!(
                !low.contains(&user.to_lowercase()) && !low.contains("somebody") && !text.contains(r"C:\"),
                "{text}"
            );
        }
        fs::remove_dir_all(dirs.local).unwrap();
    }
}
