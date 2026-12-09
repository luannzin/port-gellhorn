//! Backups of the game's own saves, which are plain folders. Nothing here runs while the game does, and nothing is
//! replaced without a copy of what was there.
//!
//! A backup is a folder `backups\<time>-<number>-<kind>` with `files` and, written last, `backup.txt`: a backup without
//! it was cut off and does not count.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::i18n::{t, tf};
use crate::net::hex;
use crate::settings::{self, Dirs, get};
use crate::win;

/// Automatic ones that are kept. Named ones all stay.
const KEEP: usize = 20;
/// The player's own settings: they stay out of zips and are never replaced by someone else's.
const OWN_SETTINGS: &str = "SettingsProfileSettings";
/// A save folder holds less than 1 MB; these are limits against a bad zip.
const MOST_BYTES: u64 = 256 << 20;
const MOST_FILES: usize = 5000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Automatic,
    Named,
    BeforeRestore,
    Imported,
}

const KINDS: [(Kind, &str); 4] = [
    (Kind::Automatic, "automatic"),
    (Kind::Named, "named"),
    (Kind::BeforeRestore, "before-restore"),
    (Kind::Imported, "imported"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    pub dir: PathBuf,
    pub kind: Kind,
    pub name: String,
    /// Year, month, day, hour, minute, second, as digits. The names of the folders begin with it.
    pub stamp: String,
    pub bytes: u64,
}

/// What a folder holds: path below it, size, SHA-256.
pub type List = BTreeMap<String, (u64, String)>;

fn saves(dirs: &Dirs) -> PathBuf {
    dirs.title_data().join("saves")
}

fn backups(dirs: &Dirs) -> PathBuf {
    dirs.own().join("backups")
}

fn beside(dirs: &Dirs, name: &str) -> PathBuf {
    dirs.title_data().join(name)
}

pub fn cannot(what: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| {
        let full = e.raw_os_error() == Some(112);
        if full {
            t("The disk is full. Nothing was changed.")
        } else {
            tf("Cannot copy {}: {}", &[&what.display().to_string(), &e.to_string()])
        }
    }
}

/// Every file below `dir`. A link is an error: the game makes none, nor does larp in its cache.
pub fn walk(dir: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    fn down(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            let kind = entry.file_type()?;
            if kind.is_dir() {
                down(&entry.path(), &format!("{name}/"), out)?;
            } else if kind.is_file() {
                out.push((name, entry.path()));
            } else {
                return Err(std::io::Error::other(format!("{name}: a link")));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    down(dir, "", &mut out)?;
    Ok(out)
}

fn list(dir: &Path) -> std::io::Result<List> {
    walk(dir)?
        .into_iter()
        .map(|(name, path)| Ok((name, (fs::metadata(&path)?.len(), crate::net::sha256(&path)?))))
        .collect()
}

/// Copies every file and reads it back.
fn copy(from: &Path, to: &Path) -> Result<List, String> {
    fs::create_dir_all(to).map_err(cannot(to))?;
    let mut out = List::new();
    for (name, path) in walk(from).map_err(cannot(from))? {
        let bytes = fs::read(&path).map_err(cannot(&path))?;
        let target = to.join(&name);
        fs::create_dir_all(target.parent().unwrap_or(to)).map_err(cannot(&target))?;
        let mut file = fs::File::create(&target).map_err(cannot(&target))?;
        file.write_all(&bytes).and_then(|()| file.sync_all()).map_err(cannot(&target))?;
        out.insert(name, (bytes.len() as u64, hex(&Sha256::digest(&bytes))));
    }
    if list(to).map_err(cannot(to))? != out {
        return Err(tf("The copy of {} is not the same. It does not count.", &[&from.display().to_string()]));
    }
    Ok(out)
}

/// True while any engine runs: the game writes over what is put there, and an open file breaks its saving.
pub fn busy() -> bool {
    // (The tests have saves of their own, and other tests run a larp.exe meanwhile.)
    !cfg!(test) && !win::running("larp.exe").is_empty()
}

fn idle() -> Result<(), String> {
    if busy() { Err(t("Close the game first.")) } else { Ok(()) }
}

/// Written once the saves of ReVIctory were looked at, so that saves the player clears in larp do not come back.
const CARRIED: &str = "carried-from-revictory.txt";

/// The first time larp runs here, the saves of ReVIctory come along as copies; ReVIctory's own stay where they are.
/// Only `saves` and `storage`: settings.ini and temp are ReVIctory's and mean something else to larp.
pub fn carry_over(dirs: &Dirs) -> Result<(), String> {
    let (from, to) = (dirs.old_title_data(), dirs.title_data());
    if to.join(CARRIED).exists() {
        return Ok(());
    }
    idle()?;
    for name in ["saves", "storage"] {
        let (old, new, part) = (from.join(name), to.join(name), to.join(format!("{name}.carry")));
        // What a copy that was cut off left. The one of ReVIctory is still whole.
        if part.exists() {
            fs::remove_dir_all(&part).map_err(cannot(&part))?;
        }
        // larp's own count when they hold a file, and anything that cannot be read counts as held.
        let held = new.exists() && walk(&new).map_or(true, |files| !files.is_empty());
        if walk(&old).map_or(true, |files| files.is_empty()) || held {
            continue;
        }
        copy(&old, &part)?;
        // An empty folder larp made would be in the way.
        if new.exists() {
            fs::remove_dir_all(&new).map_err(cannot(&new))?;
        }
        fs::rename(&part, &new).map_err(cannot(&new))?;
    }
    let text = settings::with("", "from", &from.display().to_string());
    settings::write(&to.join(CARRIED), &text).map_err(cannot(&to))
}

/// What is there now: bytes, and when it was last written.
pub fn now(dirs: &Dirs) -> Option<(u64, SystemTime)> {
    let files = walk(&saves(dirs)).ok()?;
    let about = |p: &PathBuf| fs::metadata(p).ok().and_then(|m| Some((m.len(), m.modified().ok()?)));
    let files: Vec<_> = files.iter().filter_map(|(_, p)| about(p)).collect();
    Some((files.iter().map(|f| f.0).sum(), files.iter().map(|f| f.1).max()?))
}

/// All whole backups, newest first.
pub fn all(dirs: &Dirs) -> Vec<Backup> {
    let mut out: Vec<Backup> =
        fs::read_dir(backups(dirs)).into_iter().flatten().flatten().filter_map(|e| read(&e.path())).collect();
    out.sort_by(|a, b| b.dir.file_name().cmp(&a.dir.file_name()));
    out
}

fn read(dir: &Path) -> Option<Backup> {
    let text = fs::read_to_string(dir.join("backup.txt")).ok()?;
    let kind = KINDS.iter().find(|(_, n)| get(&text, "kind") == Some(n))?.0;
    let stamp = dir.file_name()?.to_string_lossy().get(..15)?.to_owned();
    let name = get(&text, "name").unwrap_or_default().to_owned();
    let bytes = written(&text).values().map(|f| f.0).sum();
    Some(Backup { dir: dir.to_owned(), kind, name, stamp, bytes })
}

/// The list inside `backup.txt`: lines of hash, size and path.
pub fn written(text: &str) -> List {
    let line = |l: &str| {
        let mut parts = l.strip_prefix("file ")?.splitn(3, ' ');
        let (hash, size, name) = (parts.next()?, parts.next()?, parts.next()?);
        Some((name.to_owned(), (size.parse().ok()?, hash.to_owned())))
    };
    text.lines().filter_map(line).collect()
}

fn made_of(backup: &Backup) -> List {
    fs::read_to_string(backup.dir.join("backup.txt")).map(|t| written(&t)).unwrap_or_default()
}

fn new_dir(dirs: &Dirs, kind: Kind) -> PathBuf {
    let kind = KINDS.iter().find(|k| k.0 == kind).map_or("", |k| k.1);
    // A number of their own for those of one second, so that the names sort by age.
    let second = win::stamp() + "-";
    let there = fs::read_dir(backups(dirs)).into_iter().flatten().flatten();
    let number = |e: fs::DirEntry| e.file_name().to_string_lossy().strip_prefix(&second)?.get(..3)?.parse::<u32>().ok();
    let n = there.filter_map(number).max().map_or(0, |n| n + 1);
    backups(dirs).join(format!("{second}{n:03}-{kind}"))
}

/// Finishes a backup folder whose files are in place.
fn seal(dir: &Path, kind: Kind, name: &str, files: &List) -> Result<Backup, String> {
    let kind = KINDS.iter().find(|k| k.0 == kind).map_or("", |k| k.1);
    let mut text = settings::with(&settings::with("", "kind", kind), "name", name);
    for (name, (size, hash)) in files {
        text.push_str(&format!("file {hash} {size} {name}\n"));
    }
    settings::write(&dir.join("backup.txt"), &text).map_err(cannot(dir))?;
    read(dir).ok_or_else(|| t("The backup could not be read back."))
}

/// A copy of what is there now. None when there are no saves, or an automatic one would equal the newest backup.
pub fn back_up(dirs: &Dirs, kind: Kind, name: &str) -> Result<Option<Backup>, String> {
    idle()?;
    let from = saves(dirs);
    if walk(&from).map_or(true, |files| files.is_empty()) {
        return Ok(None);
    }
    if kind == Kind::Automatic
        && let Some(newest) = all(dirs).first()
        && made_of(newest) == list(&from).map_err(cannot(&from))?
    {
        return Ok(None);
    }
    let dir = new_dir(dirs, kind);
    let made = copy(&from, &dir.join("files")).and_then(|files| seal(&dir, kind, name, &files));
    if made.is_err() {
        let _ = fs::remove_dir_all(&dir);
    }
    let made = made?;
    for old in all(dirs).into_iter().filter(|b| b.kind == Kind::Automatic).skip(KEEP) {
        let _ = fs::remove_dir_all(old.dir);
    }
    Ok(Some(made))
}

/// The last restore's copy of what was there before it, when that can still be undone.
pub fn undo(dirs: &Dirs) -> Option<Backup> {
    all(dirs).into_iter().find(|b| b.kind == Kind::BeforeRestore)
}

/// Puts a backup where the game looks, after a copy of what is there now. The swap is two renames; `recover` finishes
/// or undoes one that was cut off.
pub fn restore(dirs: &Dirs, backup: &Backup) -> Result<(), String> {
    idle()?;
    let files = backup.dir.join("files");
    let want = made_of(backup);
    if want.is_empty() || list(&files).map_err(cannot(&files))? != want {
        return Err(t("This backup is damaged. The saves stay as they are."));
    }
    recover(dirs)?;
    back_up(dirs, Kind::BeforeRestore, "")?;
    let [saves, new, old] = [saves(dirs), beside(dirs, "saves.new"), beside(dirs, "saves.old")];
    copy(&files, &new)?;
    // A backup from a zip has no settings: the player's own stay.
    for (name, path) in walk(&saves).unwrap_or_default() {
        let kept = new.join(&name);
        if name.contains(OWN_SETTINGS) && !want.keys().any(|k| k.contains(OWN_SETTINGS)) {
            fs::create_dir_all(kept.parent().unwrap_or(&new)).map_err(cannot(&kept))?;
            fs::copy(&path, &kept).map_err(cannot(&kept))?;
        }
    }
    if saves.exists() {
        fs::rename(&saves, &old).map_err(cannot(&saves))?;
    }
    if let Err(e) = fs::rename(&new, &saves) {
        let _ = fs::rename(&old, &saves);
        return Err(cannot(&saves)(e));
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// After a swap that was cut off. Nothing is lost in any state: the folders are whole before the first rename.
pub fn recover(dirs: &Dirs) -> Result<(), String> {
    let [saves, new, old] = [saves(dirs), beside(dirs, "saves.new"), beside(dirs, "saves.old")];
    let failed = |e| cannot(&saves)(e);
    match (saves.exists(), new.exists(), old.exists()) {
        // Between the renames, or after the second.
        (false, true, true) => fs::rename(&new, &saves).map_err(failed)?,
        (false, false, true) => fs::rename(&old, &saves).map_err(failed)?,
        // Before the first rename: the copy may not be whole. (A swap cannot leave all three.)
        (_, true, false) | (true, true, true) => fs::remove_dir_all(&new).map_err(failed)?,
        _ => {}
    }
    if old.exists() {
        // What was there before the restore. It has a backup already; one more costs nothing.
        let dir = new_dir(dirs, Kind::BeforeRestore);
        fs::create_dir_all(&dir).map_err(cannot(&dir))?;
        fs::rename(&old, dir.join("files")).map_err(cannot(&old))?;
        let files = list(&dir.join("files")).map_err(cannot(&dir))?;
        seal(&dir, Kind::BeforeRestore, "", &files)?;
    }
    Ok(())
}

/// Moves a backup to `deleted`; `bring_back` undoes it.
pub fn delete(dirs: &Dirs, backup: &Backup) -> Result<PathBuf, String> {
    let to = dirs.own().join("deleted").join(backup.dir.file_name().unwrap_or_default());
    fs::create_dir_all(dirs.own().join("deleted")).map_err(cannot(&to))?;
    fs::rename(&backup.dir, &to).map_err(cannot(&backup.dir))?;
    Ok(to)
}

pub fn bring_back(dirs: &Dirs, deleted: &Path) -> Result<(), String> {
    let to = backups(dirs).join(deleted.file_name().unwrap_or_default());
    fs::rename(deleted, &to).map_err(cannot(deleted))
}

/// A backup as a zip, without the player's own settings.
pub fn export(backup: &Backup, to: &Path) -> Result<(), String> {
    let broken = |e: zip::result::ZipError| tf("Cannot write {}: {}", &[&to.display().to_string(), &e.to_string()]);
    let files = backup.dir.join("files");
    let part = to.with_extension("part");
    let mut zip = zip::ZipWriter::new(fs::File::create(&part).map_err(cannot(&part))?);
    for (name, path) in walk(&files).map_err(cannot(&files))? {
        if !name.contains(OWN_SETTINGS) {
            zip.start_file(format!("saves/{name}"), zip::write::SimpleFileOptions::default()).map_err(broken)?;
            zip.write_all(&fs::read(&path).map_err(cannot(&path))?).map_err(cannot(&part))?;
        }
    }
    zip.finish().map_err(broken)?;
    fs::rename(&part, to).map_err(cannot(to))
}

/// The path below `saves` that a name in a zip stands for. None for anything that is not a save of this game.
fn save_path(name: &str) -> Option<&str> {
    const PLAYER: &str = "0009000000000001/";
    const SPACE: &str = "00000000-0000-0000-0000-00007952987a/";
    let path = name.strip_prefix("saves/").unwrap_or(name);
    // player / space / container / version / file
    let rest = path.strip_prefix(PLAYER)?;
    let parts: Vec<&str> =
        rest.get(SPACE.len()..).filter(|_| rest[..SPACE.len()].eq_ignore_ascii_case(SPACE))?.split('/').collect();
    let [container, version, file] = parts[..] else { return None };
    let plain = |s: &str, more: &str| {
        !s.is_empty()
            && s.len() <= 128
            && !s.ends_with('.')
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || more.as_bytes().contains(&b))
    };
    let numbered = version.strip_prefix('v').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    (plain(container, "~_-.") && numbered && plain(file, "_-.") && !reserved(container) && !reserved(file))
        .then_some(path)
}

/// Names that mean a device on Windows, whatever follows the dot.
pub fn reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    let numbered =
        |p: &str| stem.strip_prefix(p).is_some_and(|n| n.len() == 1 && n != "0" && n.as_bytes()[0].is_ascii_digit());
    ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT")
}

/// A zip of saves becomes a backup. It is put in place like any other: with Restore.
pub fn import(dirs: &Dirs, from: &Path) -> Result<Backup, String> {
    let dir = new_dir(dirs, Kind::Imported);
    let name = from.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let made = unzip(from, &dir.join("files")).and_then(|files| seal(&dir, Kind::Imported, &name, &files));
    if made.is_err() {
        let _ = fs::remove_dir_all(&dir);
    }
    made
}

fn unzip(from: &Path, to: &Path) -> Result<List, String> {
    let broken = |e: &dyn std::fmt::Display| tf("This zip cannot be read: {}", &[&e.to_string()]);
    let bad = |name: &str| tf("{} does not belong in a save of this game. Nothing was taken from this zip.", &[name]);
    let mut zip = zip::ZipArchive::new(fs::File::open(from).map_err(|e| broken(&e))?).map_err(|e| broken(&e))?;
    if zip.len() > MOST_FILES {
        return Err(t("This zip has too many files in it. Nothing was taken from it."));
    }
    let mut left = MOST_BYTES;
    let mut out = List::new();
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| broken(&e))?;
        let name = entry.name().to_owned();
        if entry.is_symlink() {
            return Err(bad(&name));
        }
        if entry.is_dir() {
            continue;
        }
        let path = save_path(&name).ok_or_else(|| bad(&name))?;
        // Someone else's settings are left out and are no reason to refuse the rest.
        if path.contains(OWN_SETTINGS) {
            continue;
        }
        // The size it says may be a lie, so what is really read is counted.
        let mut bytes = Vec::new();
        entry.take(left + 1).read_to_end(&mut bytes).map_err(|e| broken(&e))?;
        left =
            left.checked_sub(bytes.len() as u64).ok_or_else(|| t("This zip is too big. Nothing was taken from it."))?;
        let target = to.join(path);
        fs::create_dir_all(target.parent().unwrap_or(to)).map_err(cannot(&target))?;
        // Two names that are one on Windows.
        if target.exists() {
            return Err(bad(&name));
        }
        fs::write(&target, &bytes).map_err(cannot(&target))?;
        out.insert(path.to_owned(), (bytes.len() as u64, hex(&Sha256::digest(&bytes))));
    }
    if out.is_empty() { Err(t("There are no saves of this game in this zip.")) } else { Ok(out) }
}

/// Other ports' saves on this PC, newest first, with when each was last written: every folder named after the game's
/// title id, as larp, ReVIctory and the ports made from them name the game's data, within three folders of where
/// ports are kept (AppData, the desktop, downloads and documents), apart from the one this launcher plays from (plain
/// larp's, `%LOCALAPPDATA%\larp`, is that one). Slow on a big disk: not on the window's thread.
pub fn other_ports(dirs: &Dirs) -> Vec<(PathBuf, SystemTime)> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let mut roots: Vec<PathBuf> = ["LOCALAPPDATA", "APPDATA"].into_iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
    roots.extend(home.iter().flat_map(|h| ["Desktop", "Downloads", "Documents"].map(|n| h.join(n))));
    let mut found: Vec<_> = roots
        .iter()
        .flat_map(|root| folders_named(root, settings::TITLE, 3))
        .filter(|dir| *dir != dirs.title_data())
        .filter_map(|dir| newest_saves(&dir).map(|(when, _)| (dir, when)))
        .collect();
    found.sort_by_key(|(_, when)| std::cmp::Reverse(*when));
    found
}

/// What to call the port whose data folder is `dir`: the name of the first folder above it other than `data`.
pub fn port_name(dir: &Path) -> String {
    let name = dir.ancestors().skip(1).filter_map(Path::file_name).find(|n| !n.eq_ignore_ascii_case("data"));
    name.map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// The folders called `name` (in any case) at or below `dir`, at most `deep` down; none below them. The search stops
/// after 20,000 folders, so that a whole disk picked by mistake does not take minutes. A link is not followed.
fn folders_named(dir: &Path, name: &str, deep: usize) -> Vec<PathBuf> {
    let mut queue = std::collections::VecDeque::from([(dir.to_path_buf(), 0)]);
    let (mut seen, mut out) = (0, Vec::new());
    while let Some((at, depth)) = queue.pop_front()
        && seen < 20_000
    {
        seen += 1;
        for entry in fs::read_dir(&at).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|k| k.is_dir())) {
            if entry.file_name().eq_ignore_ascii_case(name) {
                out.push(entry.path());
            } else if depth < deep {
                queue.push_back((entry.path(), depth + 1));
            }
        }
    }
    out
}

/// The saves of this game below `dir`, as a backup named `name`: another port's folder, its data folder or its saves,
/// however deep the port keeps them, found by the game's own layout (`save_path`); where there are more, the newest.
/// The player's own settings come along: they are theirs, from this PC.
pub fn import_folder(dirs: &Dirs, dir: &Path, name: &str) -> Result<Backup, String> {
    let (_, root) = newest_saves(dir).ok_or_else(|| t("There are no saves of this game in this folder."))?;
    let mut files = walk(&root).map_err(cannot(&root))?;
    files.retain(|(name, _)| save_path(name).is_some());
    if files.len() > MOST_FILES {
        return Err(t("This folder has too many files in it. Nothing was taken from it."));
    }
    let backup = new_dir(dirs, Kind::Imported);
    let made = (|| {
        let mut out = List::new();
        let mut left = MOST_BYTES;
        for (name, path) in files {
            let bytes = fs::read(&path).map_err(cannot(&path))?;
            left = left.checked_sub(bytes.len() as u64).ok_or_else(|| t("These saves are too big. Nothing was taken."))?;
            let target = backup.join("files").join(&name);
            fs::create_dir_all(target.parent().unwrap_or(&backup)).map_err(cannot(&target))?;
            fs::write(&target, &bytes).map_err(cannot(&target))?;
            out.insert(name, (bytes.len() as u64, hex(&Sha256::digest(&bytes))));
        }
        seal(&backup, Kind::Imported, name, &out)
    })();
    if made.is_err() {
        let _ = fs::remove_dir_all(&backup);
    }
    made
}

/// The folder at or below `dir` that holds this game's saves as the game lays them out (the player's folder in it), the
/// one written last, and when.
fn newest_saves(dir: &Path) -> Option<(SystemTime, PathBuf)> {
    let newest = |dir: &Path| {
        let files = walk(dir).unwrap_or_default();
        files.iter().filter_map(|(_, p)| fs::metadata(p).ok()?.modified().ok()).max()
    };
    folders_named(dir, "0009000000000001", 8)
        .into_iter()
        .filter_map(|player| Some((newest(&player)?, player.parent()?.to_owned())))
        .max_by_key(|(when, _)| *when)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::folder;

    const SPACE: &str = "0009000000000001/00000000-0000-0000-0000-00007952987a";

    fn game(dirs: &Dirs, text: &str, own: &str) {
        let space = saves(dirs).join(SPACE);
        let _ = fs::remove_dir_all(saves(dirs));
        for (path, text) in
            [("Player~333d/v17/0", text), ("SARC0015~f3ad/v1/0", "x"), ("SettingsProfileSettings~0b4e/v2/0", own)]
        {
            fs::create_dir_all(space.join(path).parent().unwrap()).unwrap();
            fs::write(space.join(path), text).unwrap();
        }
    }

    fn player(dirs: &Dirs) -> String {
        fs::read_to_string(saves(dirs).join(SPACE).join("Player~333d/v17/0")).unwrap()
    }

    fn own(dirs: &Dirs) -> String {
        fs::read_to_string(saves(dirs).join(SPACE).join("SettingsProfileSettings~0b4e/v2/0")).unwrap()
    }

    fn dirs(name: &str) -> Dirs {
        Dirs { local: folder(name) }
    }

    #[test]
    fn restore_and_undo() {
        let d = dirs("restore");
        assert_eq!(back_up(&d, Kind::Automatic, "").unwrap(), None);
        game(&d, "one", "mine");
        let one = back_up(&d, Kind::Named, "before the bank").unwrap().unwrap();
        assert_eq!((one.kind, one.name.as_str(), one.bytes), (Kind::Named, "before the bank", 8));
        // An automatic one that would be the same as the newest is not made.
        assert_eq!(back_up(&d, Kind::Automatic, "").unwrap(), None);
        game(&d, "two", "mine");
        assert!(back_up(&d, Kind::Automatic, "").unwrap().is_some());
        game(&d, "three", "mine");
        restore(&d, &one).unwrap();
        assert_eq!(player(&d), "one");
        restore(&d, &undo(&d).unwrap()).unwrap();
        assert_eq!(player(&d), "three");
        // Deleting can be undone too.
        let before = all(&d).len();
        let gone = delete(&d, &one).unwrap();
        assert_eq!(all(&d).len(), before - 1);
        bring_back(&d, &gone).unwrap();
        assert_eq!(all(&d).len(), before);
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn the_saves_of_revictory_come_along_once_as_copies() {
        let d = dirs("carry");
        let old = d.old_title_data();
        for (path, text) in [("saves/a/0", "save"), ("storage/b", "kept"), ("settings.ini", "theirs"), ("temp/c", "x")]
        {
            fs::create_dir_all(old.join(path).parent().unwrap()).unwrap();
            fs::write(old.join(path), text).unwrap();
        }
        // larp made an empty storage already, and a copy was cut off once.
        fs::create_dir_all(d.title_data().join("storage")).unwrap();
        fs::create_dir_all(d.title_data().join("saves.carry")).unwrap();
        fs::write(d.title_data().join("saves.carry/half"), "x").unwrap();
        carry_over(&d).unwrap();
        let read = |p: &str| fs::read_to_string(d.title_data().join(p)).ok();
        assert_eq!((read("saves/a/0"), read("storage/b")), (Some("save".into()), Some("kept".into())));
        assert_eq!((read("settings.ini"), read("temp/c"), read("saves.carry/half")), (None, None, None));
        // ReVIctory's stay as they were.
        assert_eq!(fs::read_to_string(old.join("saves/a/0")).unwrap(), "save");
        // Saves the player clears in larp do not come back.
        fs::remove_dir_all(d.title_data().join("saves")).unwrap();
        carry_over(&d).unwrap();
        assert_eq!(read("saves/a/0"), None);
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn larps_own_saves_are_never_replaced() {
        let d = dirs("carry-not");
        for (dir, text) in [(d.old_title_data(), "revictory"), (d.title_data(), "larp")] {
            fs::create_dir_all(dir.join("saves")).unwrap();
            fs::write(dir.join("saves/0"), text).unwrap();
        }
        carry_over(&d).unwrap();
        assert_eq!(fs::read_to_string(d.title_data().join("saves/0")).unwrap(), "larp");
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn another_ports_saves_come_in_from_its_top_folder() {
        let (d, port) = (dirs("bring"), dirs("other-port"));
        game(&d, "ours", "mine");
        game(&port, "theirs", "their own");
        fs::write(port.title_data().join("settings.ini"), "not a save").unwrap();
        let got = import_folder(&d, &port.local, "larp").unwrap();
        assert_eq!((got.kind, got.name.as_str(), got.bytes), (Kind::Imported, "larp", 16));
        restore(&d, &got).unwrap();
        assert_eq!((player(&d), own(&d)), ("theirs".to_owned(), "their own".to_owned()));
        restore(&d, &undo(&d).unwrap()).unwrap();
        assert_eq!(player(&d), "ours");
        assert!(import_folder(&d, &folder("no-saves"), "x").is_err());
        assert_eq!(port_name(&port.title_data()), "larp");
        for dir in [d.local, port.local, folder("no-saves")] {
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_damaged_or_unfinished_backup_never_replaces_the_saves() {
        let d = dirs("damaged");
        game(&d, "one", "mine");
        let one = back_up(&d, Kind::Named, "").unwrap().unwrap();
        game(&d, "two", "mine");
        fs::write(one.dir.join("files").join(SPACE).join("Player~333d/v17/0"), "broken").unwrap();
        assert!(restore(&d, &one).is_err());
        assert_eq!(player(&d), "two");
        fs::remove_file(one.dir.join("backup.txt")).unwrap();
        assert!(all(&d).is_empty());
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn every_place_a_swap_can_be_cut_off() {
        // What is there, and what must be there afterwards.
        for (there, then) in [
            (vec!["saves", "saves.new"], "saves"),
            (vec!["saves.new", "saves.old"], "saves.new"),
            (vec!["saves.old"], "saves.old"),
            (vec!["saves", "saves.old"], "saves"),
            (vec!["saves", "saves.new", "saves.old"], "saves"),
            (vec!["saves"], "saves"),
        ] {
            let d = dirs("cut");
            for name in &there {
                fs::create_dir_all(beside(&d, name)).unwrap();
                fs::write(beside(&d, name).join("is"), name).unwrap();
            }
            recover(&d).unwrap();
            assert_eq!(fs::read_to_string(saves(&d).join("is")).unwrap(), then, "{there:?}");
            assert!(!beside(&d, "saves.new").exists() && !beside(&d, "saves.old").exists(), "{there:?}");
            // The one that was replaced is still somewhere.
            if there.contains(&"saves.old") && then != "saves.old" {
                assert_eq!(all(&d).len(), 1, "{there:?}");
            }
            fs::remove_dir_all(d.local).unwrap();
        }
    }

    #[test]
    fn only_the_last_automatic_ones_stay() {
        let d = dirs("many");
        game(&d, "named", "mine");
        back_up(&d, Kind::Named, "keep me").unwrap().unwrap();
        for n in 0..KEEP + 3 {
            game(&d, &format!("{n}"), "mine");
            back_up(&d, Kind::Automatic, "").unwrap().unwrap();
        }
        let left = all(&d);
        assert_eq!(left.iter().filter(|b| b.kind == Kind::Automatic).count(), KEEP);
        assert_eq!(left.last().unwrap().name, "keep me");
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn a_zip_of_a_friend_brings_the_save_and_not_the_settings() {
        let d = dirs("zip");
        game(&d, "theirs", "their settings");
        let backup = back_up(&d, Kind::Named, "").unwrap().unwrap();
        let file = d.local.join("friend.zip");
        export(&backup, &file).unwrap();
        game(&d, "mine", "my settings");
        let got = import(&d, &file).unwrap();
        assert_eq!((got.kind, got.name.as_str()), (Kind::Imported, "friend"));
        assert_eq!(player(&d), "mine");
        restore(&d, &got).unwrap();
        assert_eq!((player(&d).as_str(), own(&d).as_str()), ("theirs", "my settings"));
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn bad_zips_leave_nothing_behind() {
        let d = dirs("bad-zip");
        let file = d.local.join("bad.zip");
        let good = format!("{SPACE}/Player~333d/v17/0");
        let refused = |names: &[&str], bytes: &[u8]| {
            let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
            for name in names {
                zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                zip.write_all(bytes).unwrap();
            }
            zip.finish().unwrap();
            let refused = import(&d, &file).is_err();
            assert!(!refused || fs::read_dir(backups(&d)).is_ok_and(|mut b| b.next().is_none()));
            refused
        };
        assert!(refused(&[&good, "../../evil.dll"], b"x"));
        assert!(refused(&[&good, &format!("{SPACE}/../../evil/v1/0")], b"x"));
        assert!(refused(&[&good, "C:/evil.dll"], b"x"));
        assert!(refused(&[&good, &format!("{SPACE}/Player~333d/v17/0:stream")], b"x"));
        assert!(refused(&[&good, &format!("{SPACE}/Player~333d\\..\\..\\x/v17/0")], b"x"));
        assert!(refused(&[&good, &format!("{SPACE}/CON/v17/0")], b"x"));
        assert!(refused(&[&good, &format!("{SPACE}/Player~333d/v17/lpt1.txt")], b"x"));
        assert!(refused(&[&good, "readme.txt"], b"x"));
        assert!(refused(&[&good, &good.replace("Player", "PLAYER")], b"x"));
        assert!(refused(&[], b""));
        // A hole of zeros packs into almost nothing.
        assert!(refused(&[&good], &vec![0; MOST_BYTES as usize + 1]));
        fs::write(&file, "not a zip").unwrap();
        assert!(import(&d, &file).is_err());
        assert!(!refused(&[&good], b"x"));
        fs::remove_dir_all(d.local).unwrap();
    }

    #[test]
    fn a_link_in_a_zip_is_refused() {
        let d = dirs("link-zip");
        let file = d.local.join("link.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
        let name = format!("{SPACE}/Player~333d/v17/0");
        zip.add_symlink(name, "C:/Windows", zip::write::SimpleFileOptions::default()).unwrap();
        zip.finish().unwrap();
        assert!(import(&d, &file).is_err());
        fs::remove_dir_all(d.local).unwrap();
    }
}
