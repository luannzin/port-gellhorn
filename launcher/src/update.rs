//! Updates of the launcher from this repository's GitHub releases. The launcher has the patch and the preset in it, so
//! this is also how a newer port arrives: the engine of that version is then fetched, or built again.
//!
//! A release has three files for this: the program, `update.txt` (version, size, SHA-256, notes) and `update.sig`, the
//! owner's Ed25519 signature of update.txt. HTTPS alone is not trusted. From Deskline's update.rs.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use ed25519_dalek::{Signature, VerifyingKey};

use crate::i18n::{t, tf};
use crate::net;
use crate::settings::{Dirs, get};
use crate::work::first_line;

/// The owner's public key, 32 bytes. With zeros a build looks for no updates and for no ready-made engine.
/// The private half is never in the repository: launcher\README.md says how to make the pair and how to sign.
#[rustfmt::skip]
pub const KEY: [u8; 32] = [
    0xe9, 0xf4, 0x50, 0x5a, 0x71, 0xfd, 0x9e, 0xf6, 0xec, 0xd9, 0x8b, 0x5d, 0x59, 0xc8, 0x4a, 0x57,
    0xe8, 0xae, 0xf4, 0x81, 0x51, 0xd9, 0xe5, 0x74, 0xfb, 0xb4, 0xd5, 0x32, 0x79, 0xcd, 0x4c, 0x92,
];

const LATEST: &str = "https://github.com/luannzin/port-gellhorn/releases/latest/download";
pub const RELEASES: &str = "https://github.com/luannzin/port-gellhorn/releases/download";
const FILE: &str = "port-gellhorn.exe";
/// Where an update moves the program it replaced (it may still be running).
const OLD: &str = "port-gellhorn.old.exe";
const EVERY: Duration = Duration::from_secs(6 * 3600);
const MOST_BYTES: u64 = 100 << 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub version: String,
    size: u64,
    sha256: String,
    pub notes: String,
    /// The checked download, once there is one.
    pub file: PathBuf,
}

/// False in a build without the owner's key. A ready-made engine is also taken only when the owner signed it.
pub fn on() -> bool {
    KEY != [0; 32]
}

/// Looks now and every six hours. A newer version is downloaded and checked, and installed when the player says so.
pub fn watch(dirs: &Dirs, repaint: impl Fn() + Send + 'static) -> Receiver<Result<Update, String>> {
    let (tx, rx) = channel();
    let downloads = dirs.own().join("downloads");
    if on() {
        std::thread::spawn(move || {
            loop {
                let found = look(&downloads);
                let done = matches!(found, Ok(Some(_)));
                if let Some(said) = found.transpose() {
                    let _ = tx.send(said);
                    repaint();
                }
                if done {
                    return;
                }
                std::thread::sleep(EVERY);
            }
        });
    }
    rx
}

fn look(downloads: &Path) -> Result<Option<Update>, String> {
    let text = net::read(&format!("{LATEST}/update.txt"), 1 << 16)?;
    let signature = net::read(&format!("{LATEST}/update.sig"), 64)?;
    let Some(mut update) = signed(&text, &signature, &KEY, env!("CARGO_PKG_VERSION"))? else { return Ok(None) };
    update.file = downloads.join(format!("{}-{FILE}", update.version));
    if check(&update).is_err() {
        net::save(&format!("{RELEASES}/v{}/{FILE}", update.version), &update.file, MOST_BYTES, |_, _| Ok(()))?;
    }
    if let Err(e) = check(&update).and_then(|()| answers(&update)) {
        let _ = std::fs::remove_file(&update.file);
        return Err(e);
    }
    Ok(Some(update))
}

fn bad() -> String {
    t("This download is not signed by the owner. Nothing was installed.")
}

/// A text that the owner signed.
pub fn checked<'a>(text: &'a [u8], signature: &[u8], key: &[u8; 32]) -> Result<&'a str, String> {
    let key = VerifyingKey::from_bytes(key).map_err(|_| bad())?;
    let signature = Signature::from_slice(signature).map_err(|_| bad())?;
    key.verify_strict(text, &signature).map_err(|_| bad())?;
    std::str::from_utf8(text).map_err(|_| bad())
}

/// What a release says about itself, when the owner signed it and it is newer than `current`.
fn signed(text: &[u8], signature: &[u8], key: &[u8; 32], current: &str) -> Result<Option<Update>, String> {
    let text = checked(text, signature, key)?;
    let field = |key: &str| get(text, key).ok_or_else(bad);
    let update = Update {
        version: field("version")?.to_owned(),
        size: field("size")?.parse().map_err(|_| bad())?,
        sha256: field("sha256")?.to_owned(),
        notes: field("notes")?.to_owned(),
        file: PathBuf::new(),
    };
    Ok(newer(&update.version, current).then_some(update))
}

/// Whether `version` ("1.2.3") is newer. What is not a plain version never is, which also keeps it safe in a file name
/// and in an address.
fn newer(version: &str, current: &str) -> bool {
    let parse = |v: &str| {
        let plain = v.split('.').map(|n| n.parse::<u32>().ok().filter(|_| n.bytes().all(|b| b.is_ascii_digit())));
        plain.collect::<Option<Vec<_>>>().filter(|v| v.len() == 3)
    };
    matches!((parse(version), parse(current)), (Some(new), Some(old)) if new > old)
}

/// The size and the hash of the download.
fn check(update: &Update) -> Result<(), String> {
    if net::is(&update.file, update.size, &update.sha256) {
        return Ok(());
    }
    Err(tf("{} is not the file it should be. It was deleted.", &[FILE]))
}

/// The new program starts and says that it is that version.
fn answers(update: &Update) -> Result<(), String> {
    let mut ask = Command::new(&update.file);
    ask.arg("--version");
    let said = first_line(ask).unwrap_or_default();
    if said.split_whitespace().nth(1) == Some(update.version.as_str()) {
        return Ok(());
    }
    Err(tf("The new version does not start. {} stays.", &[env!("CARGO_PKG_VERSION")]))
}

/// Puts the new program in this one's place and starts it. The window then closes.
pub fn install(dirs: &Dirs, update: &Update) -> Result<(), String> {
    // It lay on the disk since it was checked.
    check(update)?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    swap(&exe, &update.file)?;
    let mut new = Command::new(&exe);
    new.arg("--after-update").arg("--home").arg(&dirs.local);
    new.spawn().map(drop).map_err(|e| e.to_string())
}

/// Windows lets a running program be renamed but not written over.
fn swap(exe: &Path, new: &Path) -> Result<(), String> {
    let old = exe.with_file_name(OLD);
    let _ = std::fs::remove_file(&old);
    let cannot = |e: std::io::Error| tf("Cannot replace {}: {}", &[FILE, &e.to_string()]);
    std::fs::rename(exe, &old).map_err(cannot)?;
    std::fs::copy(new, exe).map(drop).map_err(|e| {
        let _ = std::fs::rename(&old, exe);
        cannot(e)
    })
}

/// Deletes what an update left: the old program, which may take a moment to end, and the download.
pub fn clean_up(dirs: &Dirs) {
    let downloads = dirs.own().join("downloads");
    let Ok(exe) = std::env::current_exe() else { return };
    std::thread::spawn(move || {
        for file in std::fs::read_dir(downloads).into_iter().flatten().flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if name.strip_suffix(&format!("-{FILE}")).is_some_and(|v| !newer(v, env!("CARGO_PKG_VERSION"))) {
                let _ = std::fs::remove_file(file.path());
            }
        }
        let old = exe.with_file_name(OLD);
        for _ in 0..60 {
            if !old.exists() || std::fs::remove_file(&old).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::folder;
    use ed25519_dalek::{Signer, SigningKey};

    // A key only for these tests, from a fixed seed. It signs nothing else.
    fn pair() -> SigningKey {
        SigningKey::from_bytes(&[7; 32])
    }

    const TEXT: &str = "version=0.2.0\nfile=port-gellhorn.exe\nsize=3\nsha256=abc\nnotes=Faster.\n";

    #[test]
    fn only_the_owner_can_update_and_only_upwards() {
        let pair = pair();
        let key = pair.verifying_key().to_bytes();
        let good = pair.sign(TEXT.as_bytes()).to_bytes();
        let update = signed(TEXT.as_bytes(), &good, &key, "0.1.0").unwrap().unwrap();
        assert_eq!((update.version.as_str(), update.notes.as_str()), ("0.2.0", "Faster."));
        // With the same key, README.md's openssl line makes the same signature.
        let openssl = "a70d67547a43d55b039134ee461e66e1b1773ab7269b86e8c03c7168394699776db09481adc1ba67663934d88c8590b\
                       42efc120c6230d8a9c4e5af7dcf5a6d05";
        assert_eq!(net::hex(&good), openssl);
        // The same and an older one.
        assert_eq!(signed(TEXT.as_bytes(), &good, &key, "0.2.0"), Ok(None));
        assert_eq!(signed(TEXT.as_bytes(), &good, &key, "0.10.0"), Ok(None));
        // One letter changed, another key, a cut signature, the key that is not there yet.
        assert!(signed(TEXT.replace("0.2.0", "0.3.0").as_bytes(), &good, &key, "0.1.0").is_err());
        let other = SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes();
        assert!(signed(TEXT.as_bytes(), &good, &other, "0.1.0").is_err());
        assert!(signed(TEXT.as_bytes(), &good[..63], &key, "0.1.0").is_err());
        assert!(signed(TEXT.as_bytes(), &[0; 64], &[0; 32], "0.1.0").is_err());
        // Signed, but not all there.
        let short = "version=0.2.0\n";
        assert!(signed(short.as_bytes(), &pair.sign(short.as_bytes()).to_bytes(), &key, "0.1.0").is_err());
        // The test's key is not the one that ships.
        assert_ne!(KEY, key);
        assert!(VerifyingKey::from_bytes(&KEY).is_ok());
    }

    /// Before a release is published: launchers that are out there take its update. The folder is in PACKAGE (README.md,
    /// "Make a release").
    #[test]
    #[ignore = "needs the files of a release, signed by the owner"]
    fn what_the_owner_signed() {
        let made = PathBuf::from(std::env::var_os("PACKAGE").unwrap());
        let read = |name: &str| std::fs::read(made.join(name)).unwrap();
        let mut update = signed(&read("update.txt"), &read("update.sig"), &KEY, "0.0.0").unwrap().unwrap();
        assert_eq!(update.version, env!("CARGO_PKG_VERSION"));
        update.file = made.join(FILE);
        check(&update).unwrap();
        answers(&update).unwrap();
        // (What is in this list is checked by `what_package_ps1_made`, which also takes one that is not signed yet.)
        checked(&read("engine-manifest.txt"), &read("engine-manifest.sig"), &KEY).unwrap();
    }

    #[test]
    fn versions() {
        assert!(newer("0.1.10", "0.1.9"));
        for bad in ["0.1.9", "0.1.8", "v0.2.0", "0.2.0-beta", "0.2", "0.2.0.1", "0.2/../../x", "+1.2.3", ""] {
            assert!(!newer(bad, "0.1.9"), "{bad}");
        }
    }

    #[test]
    fn a_wrong_download_is_refused() {
        let dir = folder("update");
        let file = dir.join("new.exe");
        std::fs::write(&file, "new").unwrap();
        let sha256 = net::sha256(&file).unwrap();
        let update = Update { version: "0.2.0".into(), size: 3, sha256, notes: String::new(), file: file.clone() };
        assert!(check(&update).is_ok());
        std::fs::write(&file, "ne").unwrap();
        assert!(check(&update).is_err());
        std::fs::write(&file, "bad").unwrap();
        assert!(check(&update).is_err());
        // It does not start, so it is not put in place either.
        assert!(answers(&update).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_swap_keeps_the_old_one_aside() {
        let dir = folder("update-swap");
        let (exe, new) = (dir.join(FILE), dir.join("0.2.0-port-gellhorn.exe"));
        std::fs::write(&exe, "old").unwrap();
        std::fs::write(&new, "new").unwrap();
        swap(&exe, &new).unwrap();
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(dir.join(OLD)).unwrap(), "old");
        // The new one cannot be copied: the old one is back.
        assert!(swap(&exe, &dir.join("not there")).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
