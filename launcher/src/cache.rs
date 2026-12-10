//! larp's shader cache: the shaders it translated, the pipelines the card's driver made of them, and lists of both. The
//! first start makes it, about 2.5 GB in 125,000 files, and is long because of that. The player may keep it in another
//! folder (`cache_dir` in gellhorn.txt), move it there, or use one that another install made: larp makes again what was
//! made for another card or driver, and its translations are good for any card.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf, Prefix};

use crate::i18n::{l, t, tenth, tf};
use crate::pc;
use crate::saves::{self, cannot};
use crate::settings::{Dirs, File, get};
use crate::win;
use crate::work::Job;

/// Under this much free space a folder is still taken, with a word about it.
pub const LOW_GB: f64 = 5.0;
/// A copy onto another disk is made in this folder first, so that one that was cut off never looks like a cache.
const STAGING: &str = ".port-gellhorn-copy";
/// What larp makes in its cache folder (`cache_subdir` in larp's run.rs), and all that a move takes along.
const NAMES: [&str; 4] = ["dstorage", "images", "pipelines", "shaders"];

/// What a folder holds that the player picked for the cache.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum There {
    /// A cache of larp's, which is used as it is.
    Cache,
    /// Nothing, or what a copy that was cut off left.
    Empty,
}

/// A cache of larp's: translated shaders or pipelines in it.
pub fn holds(dir: &Path) -> bool {
    ["shaders", "pipelines"].iter().any(|name| fs::read_dir(dir.join(name)).is_ok_and(|mut d| d.next().is_some()))
}

/// The bytes of every file below `dir`.
pub fn size(dir: &Path) -> u64 {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .map(|e| {
            if e.file_type().is_ok_and(|k| k.is_dir()) { size(&e.path()) } else { e.metadata().map_or(0, |m| m.len()) }
        })
        .sum()
}

fn ours(name: &OsStr) -> bool {
    NAMES.iter().any(|n| name.eq_ignore_ascii_case(n))
}

/// Whether a move leaves the cache in use where it is. A folder that the player chose may be another install's cache
/// too, so its cache is copied and stays; only larp's own place is emptied.
pub fn kept(dirs: &Dirs, own: &str) -> bool {
    key(&dirs.cache(own)) != key(&dirs.default_cache())
}

/// A path as Windows compares it: links and `..` resolved as far as its folders are there, all in one case.
fn key(path: &Path) -> PathBuf {
    let there = path.ancestors().find(|a| a.exists()).unwrap_or(path);
    let rest = path.strip_prefix(there).unwrap_or(Path::new(""));
    let full = fs::canonicalize(there).map_or_else(|_| path.to_owned(), |c| c.join(rest));
    PathBuf::from(full.to_string_lossy().to_lowercase())
}

/// Whether the cache may go into `to`, and what is there. A refusal says why.
pub fn look(dirs: &Dirs, own: &str, to: &Path) -> Result<There, String> {
    let disk = matches!(to.components().next(),
        Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)));
    if !disk || win::remote(to) {
        return Err(t("Pick a folder on a disk of this PC, not on a network."));
    }
    if !to.is_absolute() || to.parent().is_none() {
        return Err(t("Pick a folder, not a whole disk."));
    }
    let (here, now) = (key(to), key(&dirs.cache(own)));
    let inside = |dir: &Path| here.starts_with(key(dir));
    if here == now {
        return Err(t("This is the folder in use already."));
    }
    if here.starts_with(&now) {
        return Err(t("This folder is inside the cache in use."));
    }
    if get(own, "game").and_then(|g| Path::new(g).parent()).is_some_and(inside) {
        return Err(t("This folder is inside the game's folder, which is only read."));
    }
    // The engine and its source there are replaced and cleaned.
    if inside(&dirs.own()) {
        return Err(t("This folder is inside the launcher's own folder, which it replaces and cleans."));
    }
    // Backups and restores copy and delete what is there.
    if inside(&dirs.larp().join("data")) {
        return Err(t("This folder is inside the game's saves, which backups copy and delete."));
    }
    // Written and deleted again, as larp will.
    let probe = to.join(".port-gellhorn-probe");
    let written = fs::create_dir_all(to).and_then(|()| fs::write(&probe, "")).and_then(|()| fs::remove_file(&probe));
    let unwritten = |e: std::io::Error| tf("This folder cannot be written: {}", &[&e.to_string()]);
    written.map_err(unwritten)?;
    let names: Vec<OsString> =
        fs::read_dir(to).map_err(unwritten)?.flatten().map(|e| e.file_name()).filter(|n| *n != STAGING).collect();
    match (holds(to), names.iter().all(|n| ours(n))) {
        (true, true) => Ok(There::Cache),
        // The player's own files beside a cache would be taken for larp's.
        (true, false) => {
            Err(t("This folder has a cache and other files beside it. Pick the folder with only the cache."))
        }
        (false, _) if names.is_empty() => Ok(There::Empty),
        (false, _) => Err(t("This folder has other files in it. Pick an empty one, or make a new one.")),
    }
}

/// Makes `to` the cache in use. larp's own place is no choice at all.
pub fn choose(dirs: &Dirs, own: &mut File, to: &Path) -> Result<(), String> {
    let value = if key(to) == key(&dirs.default_cache()) { String::new() } else { to.to_string_lossy().into_owned() };
    own.set("cache_dir", &value).map_err(|e| e.to_string())
}

/// Moves the cache in use into `to`, which `look` finds empty, and uses it there. Only larp's own folders go along. From
/// larp's own place each is renamed on one disk; onto another every file is copied, and only then the old ones are
/// deleted. From a folder the player chose every file is copied and the old ones stay (see `kept`). What goes wrong
/// before the end leaves the old cache where it was, and in use. `busy`: whether the game runs.
pub fn move_to(dirs: &Dirs, to: &Path, job: &Job, busy: impl Fn() -> bool) -> Result<(), String> {
    let mut own = File::open(dirs.own_file());
    let (from, keep) = (dirs.cache(&own.text), kept(dirs, &own.text));
    job.title(if keep { l("Copy the shader cache") } else { l("Move the shader cache") });
    if busy() {
        return Err(t("Close the game first."));
    }
    if look(dirs, &own.text, to)? == There::Cache {
        return Err(t("There is a cache in that folder already. Nothing was moved."));
    }
    let names = present(&from);
    let mut renamed = 0;
    // A kept cache is only copied.
    for name in names.iter().take_while(|_| !keep) {
        match fs::rename(from.join(name), to.join(name)) {
            Ok(()) => renamed += 1,
            // Another disk.
            Err(e) if renamed == 0 && (e.kind() == ErrorKind::CrossesDevices || e.raw_os_error() == Some(17)) => break,
            Err(e) => {
                put_back(&from, to, &names[..renamed]);
                return Err(cannot(&from)(e));
            }
        }
    }
    let copied = renamed < names.len();
    if copied {
        copy(&from, to, &names, job)?;
    }
    // The game may have started while the files were copied, with the old cache.
    let chosen = if busy() { Err(t("Close the game first.")) } else { choose(dirs, &mut own, to) };
    if let Err(e) = chosen {
        if copied {
            clear(to, &names)
        } else {
            put_back(&from, to, &names)
        }
        return Err(e);
    }
    if keep {
        return Ok(());
    }
    if copied {
        let left: Vec<_> = names.iter().filter_map(|name| remove(&from.join(name)).err()).collect();
        if let Some(e) = left.first() {
            return Err(tf(
                "The cache is moved and in use. The old folder could not be emptied: {}",
                &[&e.to_string()],
            ));
        }
    }
    // Empty now, unless something else is there. larp makes again a folder it needs.
    let _ = fs::remove_dir(&from);
    Ok(())
}

/// Copies every file below `names` in `from` into `to`: into a folder of its own there first, then each of `names`
/// renamed into place. Stopped or failed, it leaves nothing in `to`. `from` stays as it is.
pub fn copy(from: &Path, to: &Path, names: &[OsString], job: &Job) -> Result<(), String> {
    let done = fill(from, to, names, &to.join(STAGING), job);
    if done.is_err() {
        clear(to, names);
    }
    done
}

fn fill(from: &Path, to: &Path, names: &[OsString], part: &Path, job: &Job) -> Result<(), String> {
    // What a copy that was cut off left.
    if part.exists() {
        fs::remove_dir_all(part).map_err(cannot(part))?;
    }
    fs::create_dir_all(part).map_err(cannot(part))?;
    let mut files = Vec::new();
    for name in names {
        let dir = from.join(name);
        let found = saves::walk(&dir).map_err(cannot(&dir))?;
        files.extend(found.into_iter().map(|(file, path)| (format!("{}/{file}", name.to_string_lossy()), path)));
    }
    let sizes: Vec<u64> = files
        .iter()
        .map(|(_, path)| fs::metadata(path).map(|m| m.len()).map_err(cannot(path)))
        .collect::<Result<_, _>>()?;
    let (total, free) = (sizes.iter().sum::<u64>(), win::disk_free(to));
    if free < total {
        let gb = |n| tenth(pc::gb(n));
        return Err(tf(
            "The cache takes {} GB and only {} GB are free there. Nothing was changed.",
            &[&gb(total), &gb(free)],
        ));
    }
    let mut done = 0;
    for ((name, path), size) in files.iter().zip(sizes) {
        job.stopped()?;
        let target = part.join(name);
        fs::create_dir_all(target.parent().unwrap_or(part)).map_err(cannot(&target))?;
        fs::copy(path, &target).map_err(cannot(path))?;
        done += size;
        job.progress(done, total);
    }
    for entry in fs::read_dir(part).map_err(cannot(part))?.flatten() {
        fs::rename(entry.path(), to.join(entry.file_name())).map_err(cannot(to))?;
    }
    fs::remove_dir(part).map_err(cannot(part))
}

/// larp's folders in the cache `dir`.
fn present(dir: &Path) -> Vec<OsString> {
    NAMES.iter().map(OsString::from).filter(|name| dir.join(name).exists()).collect()
}

/// Takes out of `to` what a copy of `names` put there.
fn clear(to: &Path, names: &[OsString]) {
    for path in names.iter().map(|name| to.join(name)).chain([to.join(STAGING)]) {
        let _ = remove(&path);
    }
}

fn put_back(from: &Path, to: &Path, names: &[OsString]) {
    for name in names {
        let _ = fs::rename(to.join(name), from.join(name));
    }
}

fn remove(path: &Path) -> std::io::Result<()> {
    if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }
}

/// Sheds what larp never reads again from the cache in use, before a start: the translations made before those of
/// the engine's translator (`translations_since` in its engine.txt), once for each such time, and the pipelines made
/// for the card under another driver, once the driver in use (`driver`, as Windows names its version) has a folder of
/// its own there. Each costs nothing to make again, and both only grow: a translator's ~1 to 2.5 GB, a driver's ~0.5.
/// Returns the bytes freed.
pub fn tidy(dirs: &Dirs, own: &mut File, driver: &str) -> u64 {
    let cache = dirs.cache(&own.text);
    let mut freed = 0;
    let since = crate::engine::said(dirs, "translations_since");
    if let Ok(seconds) = since.parse::<u64>()
        && get(&own.text, "tidied") != Some(&since)
    {
        let before = std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
        freed += shed(&cache.join("shaders"), before);
        let _ = own.set("tidied", &since);
    }
    // larp's folder for a driver: blobs-windows-v1-<adapter>-<driver, 16 hex digits>-<mode>.
    let parts: Vec<u64> = driver.split('.').filter_map(|p| p.parse().ok()).collect();
    if let [a, b, c, d] = parts[..] {
        let mine = format!("{:016x}", a << 48 | b << 32 | c << 16 | d);
        let of = |name: &str| name.strip_prefix("blobs-windows-v1-")?.split('-').nth(1).map(str::to_owned);
        let blobs: Vec<(PathBuf, String)> = fs::read_dir(cache.join("pipelines"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Some((e.path(), of(&e.file_name().to_string_lossy())?)))
            .collect();
        if blobs.iter().any(|(_, driver)| *driver == mine) {
            for (dir, _) in blobs.iter().filter(|(_, driver)| *driver != mine) {
                let bytes = size(dir);
                if fs::remove_dir_all(dir).is_ok() {
                    freed += bytes;
                }
            }
        }
    }
    freed
}

/// Deletes the files below `dir` written before `before`. Returns their bytes.
fn shed(dir: &Path, before: std::time::SystemTime) -> u64 {
    let mut freed = 0;
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            freed += shed(&entry.path(), before);
        } else if meta.modified().is_ok_and(|m| m < before) && fs::remove_file(entry.path()).is_ok() {
            freed += meta.len();
        }
    }
    freed
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;
    use crate::settings::tests::folder;
    use crate::work;

    /// A home with a cache of larp's in its own place.
    fn home(name: &str) -> (Dirs, PathBuf) {
        let dirs = Dirs { local: folder(name) };
        let cache = dirs.default_cache();
        for (path, text) in [
            (r"shaders\ab\cdef.dxil", "shader"),
            (r"pipelines\created-pipelines.bin", "list"),
            (r"pipelines\blobs-windows-v1-card-driver-plain\0123", "blob"),
            (r"images\0", "image"),
        ] {
            fs::create_dir_all(cache.join(path).parent().unwrap()).unwrap();
            fs::write(cache.join(path), text).unwrap();
        }
        (dirs, cache)
    }

    /// Every file below `dir` with what it holds.
    fn files(dir: &Path) -> Vec<(String, String)> {
        let all = saves::walk(dir).unwrap_or_default();
        all.into_iter().map(|(name, path)| (name, fs::read_to_string(path).unwrap())).collect()
    }

    fn empty(dir: &Path) -> bool {
        fs::read_dir(dir).map_or(true, |mut d| d.next().is_none())
    }

    fn job() -> Job {
        work::job(|| ()).1
    }

    fn idle() -> bool {
        false
    }

    /// The game starts after the first look.
    fn starts() -> impl Fn() -> bool {
        let looks = std::cell::Cell::new(0);
        move || {
            looks.set(looks.get() + 1);
            looks.get() > 1
        }
    }

    /// Old translations go once for each translator's start, pipelines only for another driver than the one in use and
    /// only once that one has its own folder.
    #[test]
    fn tidy_sheds_old_translations_and_other_drivers() {
        let (dirs, cache) = home("tidy");
        let now = std::time::SystemTime::now();
        let since = now.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() - 60;
        let engine = dirs.engine().join("current");
        fs::create_dir_all(&engine).unwrap();
        fs::write(engine.join("engine.txt"), format!("translations_since={since}\n")).unwrap();
        let old = cache.join(r"shaders\ab\cdef.dxil");
        let past = now - std::time::Duration::from_secs(3600);
        fs::File::options().write(true).open(&old).unwrap().set_modified(past).unwrap();
        fs::write(cache.join(r"shaders\ab\new.dxil"), "new").unwrap();
        let blobs = |driver: &str| cache.join(format!(r"pipelines\blobs-windows-v1-card-{driver}-plain"));
        fs::create_dir_all(blobs("001f00007d0007d0")).unwrap();
        let mut own = File::open(dirs.own_file());
        // No folder of the driver in use yet: the other drivers' stay.
        tidy(&dirs, &mut own, "32.0.32029.2010");
        assert!(!old.exists() && cache.join(r"shaders\ab\new.dxil").exists());
        assert!(blobs("001f00007d0007d0").exists());
        fs::create_dir_all(blobs("002000007d1d07da")).unwrap();
        // Once for this time: what is older now stays.
        fs::write(&old, "shader").unwrap();
        fs::File::options().write(true).open(&old).unwrap().set_modified(past).unwrap();
        tidy(&dirs, &mut own, "32.0.32029.2010");
        assert!(old.exists() && blobs("002000007d1d07da").exists());
        assert!(
            !blobs("001f00007d0007d0").exists()
                && !cache.join(r"pipelines\blobs-windows-v1-card-driver-plain").exists()
        );
        assert!(cache.join(r"pipelines\created-pipelines.bin").exists());
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn the_folder_in_use() {
        let dirs = Dirs { local: PathBuf::from(r"C:\home") };
        for own in ["", "cache_dir=\n", "cache_dir=somewhere\\relative\n"] {
            assert_eq!(dirs.cache(own), dirs.default_cache(), "{own}");
        }
        assert_eq!(dirs.cache("cache_dir=D:\\cache\n"), Path::new(r"D:\cache"));
        // larp's own place is kept as no choice, so that it follows the home.
        let (dirs, cache) = home("choose");
        let mut own = File::open(dirs.own_file());
        choose(&dirs, &mut own, &dirs.local.join("d")).unwrap();
        assert_eq!(dirs.cache(&own.text), dirs.local.join("d"));
        choose(&dirs, &mut own, &cache).unwrap();
        assert_eq!((own.get("cache_dir"), dirs.cache(&own.text)), (Some(""), cache));
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_cache_that_is_there_is_found_and_bad_folders_are_refused() {
        let (dirs, cache) = home("look");
        let game = dirs.local.join("game");
        fs::create_dir_all(&game).unwrap();
        let own = format!("game={}\n", game.join("game_scarlett_master.exe").display());
        // Another install's cache, an empty folder, one that is not there yet, and what a cut-off copy left.
        let other = dirs.local.join(r"other\cache");
        for name in [r"pipelines\blobs-windows-v1-other-card-plain", "DStorage", "images", STAGING] {
            fs::create_dir_all(other.join(name)).unwrap();
        }
        // A cache with the player's own files beside it.
        let mixed = dirs.local.join("mixed");
        fs::create_dir_all(mixed.join(r"shaders\ab")).unwrap();
        fs::write(mixed.join(r"shaders\ab\cdef.dxil"), "shader").unwrap();
        fs::write(mixed.join("notes.txt"), "mine").unwrap();
        fs::create_dir_all(dirs.local.join("empty")).unwrap();
        fs::create_dir_all(dirs.local.join("cut").join(STAGING).join("shaders")).unwrap();
        assert_eq!(look(&dirs, &own, &other), Ok(There::Cache));
        for name in ["empty", r"new\cache", "cut"] {
            assert_eq!(look(&dirs, &own, &dirs.local.join(name)), Ok(There::Empty), "{name}");
        }
        assert!(dirs.local.join(r"new\cache").is_dir());
        // A file there would move along with the cache.
        fs::write(dirs.local.join(r"empty\notes.txt"), "mine").unwrap();
        let a_file = dirs.local.join("a file");
        fs::write(&a_file, "").unwrap();
        let in_use = PathBuf::from(cache.to_string_lossy().to_uppercase());
        for (to, why) in [
            (PathBuf::from(r"\\server\share\cache"), "Pick a folder on a disk of this PC, not on a network."),
            (PathBuf::from(r"C:\"), "Pick a folder, not a whole disk."),
            (cache.clone(), "This is the folder in use already."),
            (in_use.join("shaders"), "This folder is inside the cache in use."),
            (game.join("cache"), "This folder is inside the game's folder, which is only read."),
            (
                dirs.engine().join("cache"),
                "This folder is inside the launcher's own folder, which it replaces and cleans.",
            ),
            (
                dirs.source().join("cache"),
                "This folder is inside the launcher's own folder, which it replaces and cleans.",
            ),
            (dirs.larp().join(r"data\cache"), "This folder is inside the game's saves, which backups copy and delete."),
            (dirs.local.join("empty"), "This folder has other files in it. Pick an empty one, or make a new one."),
            (dirs.local.clone(), "This folder has other files in it. Pick an empty one, or make a new one."),
            (mixed, "This folder has a cache and other files beside it. Pick the folder with only the cache."),
        ] {
            assert_eq!(look(&dirs, &own, &to), Err(why.to_owned()), "{}", to.display());
        }
        assert!(look(&dirs, &own, &a_file.join("cache")).unwrap_err().starts_with("This folder cannot be written"));
        // A refused folder is not made.
        assert!(!game.join("cache").exists() && !dirs.engine().exists() && !dirs.larp().join("data").exists());
        // One that is not the cache in use is fine where another was chosen.
        let own = format!("{own}cache_dir={}\n", other.display());
        assert_eq!(look(&dirs, &own, &cache), Ok(There::Cache));
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn larps_own_place_is_moved_and_a_chosen_cache_is_copied_and_stays() {
        let (dirs, cache) = home("rename");
        let before = files(&cache);
        // Only larp's own folders go along.
        fs::write(cache.join("mine.txt"), "mine").unwrap();
        let to = dirs.local.join(r"other disk\cache");
        move_to(&dirs, &to, &job(), idle).unwrap();
        assert_eq!(files(&to), before);
        assert_eq!(files(&cache), [("mine.txt".to_owned(), "mine".to_owned())]);
        let own = File::open(dirs.own_file());
        assert_eq!(dirs.cache(&own.text), to);
        // Back to larp's own place. The folder that was chosen may be another install's cache: it stays.
        fs::remove_file(cache.join("mine.txt")).unwrap();
        move_to(&dirs, &dirs.default_cache(), &job(), idle).unwrap();
        assert_eq!(files(&cache), before);
        assert_eq!(files(&to), before);
        assert!(File::open(dirs.own_file()).is("cache_dir", ""));
        // Not into a cache that is there.
        assert_eq!(
            move_to(&dirs, &to, &job(), idle),
            Err(t("There is a cache in that folder already. Nothing was moved."))
        );
        assert_eq!(files(&cache), before);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_copy_takes_larps_folders_and_a_stopped_or_failed_one_leaves_nothing() {
        let (dirs, cache) = home("copy");
        let before = files(&cache);
        // What a copy that was cut off left goes first. The player's own files stay.
        let to = dirs.local.join("d");
        fs::create_dir_all(to.join(STAGING).join("half")).unwrap();
        fs::write(cache.join("mine.txt"), "mine").unwrap();
        copy(&cache, &to, &present(&cache), &job()).unwrap();
        fs::remove_file(cache.join("mine.txt")).unwrap();
        assert_eq!(files(&to), before);
        assert_eq!(files(&cache), before);
        assert!(!to.join(STAGING).exists());
        // Stopped.
        let (work, stopped) = work::job(|| ());
        work.stop();
        let to = dirs.local.join("e");
        assert_eq!(copy(&cache, &to, &present(&cache), &stopped), Err(t("Stopped.")));
        assert!(empty(&to));
        // A file that cannot be read.
        let file = cache.join(r"shaders\ab\cdef.dxil");
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
        let to = dirs.local.join("f");
        assert!(copy(&cache, &to, &present(&cache), &job()).is_err());
        drop(held);
        assert!(empty(&to));
        assert_eq!(files(&cache), before);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_failed_move_leaves_the_old_cache_and_the_setting() {
        let (dirs, cache) = home("fail");
        let before = files(&cache);
        let to = dirs.local.join("new");
        // A folder with an open file in it cannot be renamed. images and pipelines go first, and come back.
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(cache.join(r"shaders\ab\cdef.dxil")).unwrap();
        assert!(move_to(&dirs, &to, &job(), idle).is_err());
        drop(held);
        assert_eq!(files(&cache), before);
        assert!(empty(&to));
        assert_eq!(File::open(dirs.own_file()).get("cache_dir"), None);
        // The game started meanwhile: renamed, then put back.
        assert_eq!(move_to(&dirs, &to, &job(), starts()), Err(t("Close the game first.")));
        assert_eq!(files(&cache), before);
        assert!(empty(&to));
        assert_eq!(File::open(dirs.own_file()).get("cache_dir"), None);
        // The same from a folder that was chosen: copied, then taken out again.
        let chosen = dirs.local.join("chosen");
        copy(&cache, &chosen, &present(&cache), &job()).unwrap();
        choose(&dirs, &mut File::open(dirs.own_file()), &chosen).unwrap();
        assert_eq!(move_to(&dirs, &to, &job(), starts()), Err(t("Close the game first.")));
        assert_eq!(files(&chosen), before);
        assert!(empty(&to));
        assert_eq!(dirs.cache(&File::open(dirs.own_file()).text), chosen);
        choose(&dirs, &mut File::open(dirs.own_file()), &cache).unwrap();
        // The setting that cannot be written (a folder in the way of the file): everything goes back.
        fs::remove_file(dirs.own_file()).unwrap();
        fs::create_dir_all(dirs.own_file().join("in the way")).unwrap();
        assert!(move_to(&dirs, &to, &job(), idle).is_err());
        assert_eq!(files(&cache), before);
        assert!(empty(&to));
        fs::remove_dir_all(dirs.local).unwrap();
    }
}
