//! larp's shader cache: the shaders it translated, the pipelines the card's driver made of them, and lists of both. The
//! first start makes it, about 2.5 GB in 125,000 files, and takes half an hour for that. The player may keep it in
//! another folder (`cache_dir` in gellhorn.txt), move it there, or use one that another install made: larp makes again
//! what was made for another card or driver, and its translations are good for any card.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf, Prefix};

use crate::i18n::{t, tenth, tf};
use crate::pc;
use crate::saves::{self, cannot};
use crate::settings::{Dirs, File, get};
use crate::win;
use crate::work::Job;

/// Under this much free space a folder is still taken, with a word about it.
pub const LOW_GB: f64 = 5.0;
/// A copy onto another disk is made in this folder first, so that one that was cut off never looks like a cache.
const STAGING: &str = ".port-gellhorn-copy";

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
    // Written and deleted again, as larp will.
    let probe = to.join(".port-gellhorn-probe");
    let written = fs::create_dir_all(to).and_then(|()| fs::write(&probe, "")).and_then(|()| fs::remove_file(&probe));
    let unwritten = |e: std::io::Error| tf("This folder cannot be written: {}", &[&e.to_string()]);
    written.map_err(unwritten)?;
    if holds(to) {
        return Ok(There::Cache);
    }
    // Anything else would move along with the cache the next time.
    let mut other = fs::read_dir(to).map_err(unwritten)?.flatten().filter(|e| e.file_name() != STAGING);
    if other.next().is_some() {
        return Err(t("This folder has other files in it. Pick an empty one, or make a new one."));
    }
    Ok(There::Empty)
}

/// Makes `to` the cache in use. larp's own place is no choice at all.
pub fn choose(dirs: &Dirs, own: &mut File, to: &Path) -> Result<(), String> {
    let value = if key(to) == key(&dirs.default_cache()) { String::new() } else { to.to_string_lossy().into_owned() };
    own.set("cache_dir", &value).map_err(|e| e.to_string())
}

/// Moves the cache in use into `to`, which `look` finds empty, and uses it there. On one disk each of its folders is
/// renamed; onto another every file is copied and checked, and only then the old cache is deleted. What goes wrong
/// before that leaves the old cache where it was, and in use.
pub fn move_to(dirs: &Dirs, to: &Path, job: &Job) -> Result<(), String> {
    job.title("Move the shader cache");
    if saves::busy() {
        return Err(t("Close the game first."));
    }
    let mut own = File::open(dirs.own_file());
    let from = dirs.cache(&own.text);
    if look(dirs, &own.text, to)? == There::Cache {
        return Err(t("This folder has other files in it. Pick an empty one, or make a new one."));
    }
    let names = top(&from);
    let mut renamed = 0;
    for name in &names {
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
        copy(&from, to, job)?;
    }
    if let Err(e) = choose(dirs, &mut own, to) {
        if copied {
            clear(to, &names)
        } else {
            put_back(&from, to, &names)
        }
        return Err(e);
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
    // Empty now. larp makes again a folder it needs.
    let _ = fs::remove_dir(&from);
    Ok(())
}

/// Copies every file below `from` into `to`: into a folder of its own there first, each file's size checked, then each
/// top folder renamed into place. Stopped or failed, it leaves nothing in `to`. `from` stays as it is.
pub fn copy(from: &Path, to: &Path, job: &Job) -> Result<(), String> {
    let done = fill(from, to, &to.join(STAGING), job);
    if done.is_err() {
        clear(to, &top(from));
    }
    done
}

fn fill(from: &Path, to: &Path, part: &Path, job: &Job) -> Result<(), String> {
    // What a copy that was cut off left.
    if part.exists() {
        fs::remove_dir_all(part).map_err(cannot(part))?;
    }
    fs::create_dir_all(part).map_err(cannot(part))?;
    let files = saves::walk(from).map_err(cannot(from))?;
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
        if fs::metadata(&target).map_err(cannot(&target))?.len() != size {
            return Err(tf("The copy of {} is not the same. It does not count.", &[&path.display().to_string()]));
        }
        done += size;
        job.progress(done, total);
    }
    for entry in fs::read_dir(part).map_err(cannot(part))?.flatten() {
        fs::rename(entry.path(), to.join(entry.file_name())).map_err(cannot(to))?;
    }
    fs::remove_dir(part).map_err(cannot(part))
}

/// The names in `dir`, none when it is not there.
fn top(dir: &Path) -> Vec<OsString> {
    fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name()).collect()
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
        fs::create_dir_all(other.join(r"pipelines\blobs-windows-v1-other-card-plain")).unwrap();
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
            (dirs.local.join("empty"), "This folder has other files in it. Pick an empty one, or make a new one."),
            (dirs.local.clone(), "This folder has other files in it. Pick an empty one, or make a new one."),
        ] {
            assert_eq!(look(&dirs, &own, &to), Err(why.to_owned()), "{}", to.display());
        }
        assert!(look(&dirs, &own, &a_file.join("cache")).unwrap_err().starts_with("This folder cannot be written"));
        // A refused folder is not made.
        assert!(!game.join("cache").exists() && !dirs.engine().exists());
        // One that is not the cache in use is fine where another was chosen.
        let own = format!("{own}cache_dir={}\n", other.display());
        assert_eq!(look(&dirs, &own, &cache), Ok(There::Cache));
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_move_on_one_disk_renames_and_comes_back() {
        let (dirs, cache) = home("rename");
        let before = files(&cache);
        let to = dirs.local.join(r"other disk\cache");
        move_to(&dirs, &to, &job()).unwrap();
        assert_eq!(files(&to), before);
        assert!(!cache.exists());
        let own = File::open(dirs.own_file());
        assert_eq!(dirs.cache(&own.text), to);
        // Back to larp's own place.
        move_to(&dirs, &dirs.default_cache(), &job()).unwrap();
        assert_eq!(files(&cache), before);
        assert!(!to.exists());
        assert!(File::open(dirs.own_file()).is("cache_dir", ""));
        // Not into a cache that is there.
        fs::create_dir_all(to.join("shaders")).unwrap();
        fs::write(to.join(r"shaders\x"), "theirs").unwrap();
        assert!(move_to(&dirs, &to, &job()).is_err());
        assert_eq!(files(&cache), before);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_copy_is_checked_and_a_stopped_or_failed_one_leaves_nothing() {
        let (dirs, cache) = home("copy");
        let before = files(&cache);
        // What a copy that was cut off left goes first.
        let to = dirs.local.join("d");
        fs::create_dir_all(to.join(STAGING).join("half")).unwrap();
        copy(&cache, &to, &job()).unwrap();
        assert_eq!(files(&to), before);
        assert_eq!(files(&cache), before);
        assert!(!to.join(STAGING).exists());
        // Stopped.
        let (work, stopped) = work::job(|| ());
        work.stop();
        let to = dirs.local.join("e");
        assert_eq!(copy(&cache, &to, &stopped), Err(t("Stopped.")));
        assert!(empty(&to));
        // A file that cannot be read.
        let file = cache.join(r"shaders\ab\cdef.dxil");
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
        let to = dirs.local.join("f");
        assert!(copy(&cache, &to, &job()).is_err());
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
        assert!(move_to(&dirs, &to, &job()).is_err());
        drop(held);
        assert_eq!(files(&cache), before);
        assert!(empty(&to));
        assert_eq!(File::open(dirs.own_file()).get("cache_dir"), None);
        // The setting that cannot be written (a folder in the way of the file): everything goes back.
        fs::create_dir_all(dirs.own_file().join("in the way")).unwrap();
        assert!(move_to(&dirs, &to, &job()).is_err());
        assert_eq!(files(&cache), before);
        assert!(empty(&to));
        fs::remove_dir_all(dirs.local).unwrap();
    }
}
