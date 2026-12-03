//! Getting the engine, `victory.exe`. It is built on the player's PC: source at a fixed commit, this repository's patch,
//! Microsoft's Agility SDK. Every step can be stopped, or cut off by a power loss, and is done again or skipped next
//! time. What setup.ps1 does by hand.

use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

use crate::i18n::{l, t, tf};
use crate::net;
use crate::settings::{self, Dirs, get};
use crate::win;
use crate::work::{Job, clean, first_line};

/// Where the engine comes from. A ready, signed package would be a second line here; there is none.
#[derive(Clone, Copy, PartialEq)]
pub enum Engine {
    Local,
}

/// How this version of the launcher gets it.
pub const ENGINE: Engine = Engine::Local;

const REPOSITORY: &str = "https://github.com/ReTerryDavis/ReVIctory";
/// Git names a commit after what is in it, so this is also the check of the source.
const COMMIT: &str = "925ac0a32f6a05c31373a2843bc555f57afba4f7";
const PATCH: &str = include_str!("../../patches/rx7600.patch");

const AGILITY: &str = "1.621.0";
const AGILITY_URL: &str =
    "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.621.0/microsoft.direct3d.d3d12.1.621.0.nupkg";
/// The two files of it that are used, and their SHA-256.
const AGILITY_FILES: [(&str, &str); 2] = [
    ("D3D12Core.dll", "156098a8827828f378fc62d1a148b44cd062429e7dec14f109540f7b5b2048df"),
    ("d3d12SDKLayers.dll", "c88965578df1e99c12beb178c77aee0c0359c85f0f50e506cb08afe12ec10cdd"),
];
const MICROSOFT: &str = "Microsoft Corporation";
/// AMD's upscaler and frame generation, as they are in the source.
const FIDELITYFX: &str = r"bin\fidelityfx-2.4.0";
const AMD: &str = "Advanced Micro Devices";

/// The patch as git wants it, whatever line ends the checkout of this repository has.
fn patch() -> String {
    PATCH.replace("\r\n", "\n")
}

/// What an engine built by this launcher is made of.
fn recipe() -> String {
    format!("commit={COMMIT}\npatch={}\nagility={AGILITY}\n", net::hex(&Sha256::digest(patch())))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Missing,
    /// It works, but this launcher has a newer patch.
    Older,
    Ready,
}

pub fn status(dirs: &Dirs) -> Status {
    let made = fs::read_to_string(dirs.engine().join("current").join("engine.txt"));
    match made {
        Ok(text) if dirs.victory().is_file() => {
            if text.starts_with(&recipe()) {
                Status::Ready
            } else {
                Status::Older
            }
        }
        _ => Status::Missing,
    }
}

/// When the engine in use was installed, as `i18n::date` takes it.
pub fn made(dirs: &Dirs) -> Option<String> {
    let text = fs::read_to_string(dirs.engine().join("current").join("engine.txt")).ok()?;
    get(&text, "made").map(str::to_owned)
}

pub fn has_previous(dirs: &Dirs) -> bool {
    dirs.engine().join("previous").join("victory.exe").is_file()
}

/// A program the build needs.
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    /// What it is for.
    pub what: &'static str,
    pub path: Option<PathBuf>,
    /// The line that Microsoft's own installer is started with, after it was shown to the player.
    pub winget: &'static str,
}

pub fn tools() -> [Tool; 3] {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from).unwrap_or_default();
    let on_path = |name: &str| {
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file())
    };
    let there = |p: PathBuf| p.is_file().then_some(p);
    let git = on_path("git.exe").or_else(|| there(var("ProgramFiles").join(r"Git\cmd\git.exe")));
    let cargo = there(var("CARGO_HOME").join(r"bin\cargo.exe"))
        .or_else(|| there(var("USERPROFILE").join(r".cargo\bin\cargo.exe")))
        .or_else(|| on_path("cargo.exe"));
    let installer = var("ProgramFiles(x86)").join(r"Microsoft Visual Studio\Installer\vswhere.exe");
    let mut ask = Command::new(installer);
    ask.args(["-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64"]);
    ask.args(["-latest", "-property", "installationPath"]);
    [
        Tool {
            name: "Git",
            what: l("gets the source code"),
            path: git,
            winget: "winget install --id Git.Git --exact --source winget",
        },
        Tool {
            name: "Rust",
            what: l("turns it into a program"),
            path: cargo,
            winget: "winget install --id Rustlang.Rustup --exact --source winget",
        },
        Tool {
            name: "Visual Studio Build Tools",
            what: l("a part of that, several GB"),
            path: first_line(ask).filter(|p| !p.is_empty()).map(PathBuf::from),
            winget: "winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --source winget --override \
                     \"--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended\"",
        },
    ]
}

/// Starts Microsoft's installer in a window of its own, which stays open.
pub fn install_tool(tool: &Tool) -> std::io::Result<()> {
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    let mut cmd = Command::new("cmd.exe");
    cmd.raw_arg(format!("/k {}", tool.winget)).creation_flags(CREATE_NEW_CONSOLE);
    cmd.spawn().map(drop)
}

fn io(what: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| tf("Cannot write {}: {}", &[&what.display().to_string(), &e.to_string()])
}

pub fn log(dirs: &Dirs) -> PathBuf {
    dirs.own().join("build.log")
}

/// Everything from nothing to an engine that answers. `copy`: a checkout on this PC to take the source from.
pub fn build(dirs: &Dirs, git: &Path, cargo: &Path, copy: Option<&Path>, job: &Job) -> Result<(), String> {
    fs::create_dir_all(dirs.own()).map_err(io(&dirs.own()))?;
    let _ = fs::remove_file(log(dirs));
    source(dirs, git, copy, job)?;
    sdk(&dirs.source(), &dirs.own().join("downloads"), job)?;
    compile(dirs, cargo, job)?;
    job.title("Put it in place");
    install(dirs)
}

/// The source at the fixed commit with the patch on it, in port-gellhorn\source.
fn source(dirs: &Dirs, git: &Path, copy: Option<&Path>, job: &Job) -> Result<(), String> {
    let (here, stamp) = (dirs.source(), dirs.own().join("source.txt"));
    if fs::read_to_string(&stamp).is_ok_and(|s| s == recipe()) && here.join("Cargo.lock").is_file() {
        return Ok(());
    }
    job.title("Get the source");
    let _ = fs::remove_file(&stamp);
    fs::create_dir_all(&here).map_err(io(&here))?;
    let log = log(dirs);
    let git = |args: &[&str]| {
        let mut out = clean(git, dirs);
        out.args(["-c", "core.autocrlf=false", "-c", "core.longpaths=true", "-c", "advice.detachedHead=false"]);
        // A repository that is gone must end in an error and not in a window that asks for a password.
        out.args(["-c", "credential.helper="]).env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never");
        // git finds its own helpers (https among them) beside itself.
        out.env("PATH", std::env::var_os("PATH").unwrap_or_default());
        out.args(args).current_dir(&here);
        out
    };
    let commit = format!("{COMMIT}^{{commit}}");
    if !here.join(".git").is_dir() {
        job.run_shown(git(&["init", "--quiet"]), &log)?;
    }
    if job.run(git(&["cat-file", "-e", &commit]), &log, |_| ()).is_err() {
        job.stopped()?;
        let from = copy.map_or(REPOSITORY.into(), |c| c.to_string_lossy().into_owned());
        job.run_shown(git(&["fetch", "--progress", "--depth", "1", "--no-tags", &from, COMMIT]), &log)?;
    }
    job.run_shown(git(&["reset", "--hard", "--quiet", COMMIT]), &log)?;
    let dlls = format!("bin/agility-{AGILITY}");
    job.run_shown(git(&["clean", "-fdq", "-e", &dlls]), &log)?;
    let mut head = String::new();
    job.run(git(&["rev-parse", "HEAD"]), &log, |line| line.trim().clone_into(&mut head))?;
    if head != COMMIT {
        return Err(tf("The source is {} and not {}.", &[&head, COMMIT]));
    }
    job.title("Apply the patch");
    let file = dirs.own().join("rx7600.patch");
    settings::write(&file, &patch()).map_err(io(&file))?;
    job.run_shown(git(&["apply", "--whitespace=nowarn", &file.to_string_lossy()]), &log)?;
    settings::write(&stamp, &recipe()).map_err(io(&stamp))
}

fn hash_is(path: &Path, want: &str) -> bool {
    net::sha256(path).is_ok_and(|h| h == want)
}

/// Microsoft's Agility SDK: Windows 10's own Direct3D 12 stops at shader model 6.5.
fn sdk(source: &Path, downloads: &Path, job: &Job) -> Result<(), String> {
    let folder = source.join(format!("bin/agility-{AGILITY}"));
    if AGILITY_FILES.iter().all(|(name, want)| hash_is(&folder.join(name), want)) {
        return Ok(());
    }
    job.title("Get Microsoft's Agility SDK");
    let package = downloads.join(format!("agility-{AGILITY}.nupkg"));
    if !package.is_file() {
        let part = package.with_extension("part");
        net::save(AGILITY_URL, &part, 512 << 20, |done, total| {
            job.progress(done, total);
            job.stopped()
        })?;
        fs::rename(&part, &package).map_err(io(&package))?;
    }
    let done = unpack_sdk(&package, &folder, &AGILITY_FILES, |f| win::signer(f).as_deref() == Some(MICROSOFT));
    // It has done its job, or it is not what it should be.
    let _ = fs::remove_file(&package);
    done
}

/// The wanted files of a package, only when their hash and their signature are right.
fn unpack_sdk(
    package: &Path,
    folder: &Path,
    files: &[(&str, &str)],
    signed: impl Fn(&Path) -> bool,
) -> Result<(), String> {
    let name = package.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let broken = |e: &dyn std::fmt::Display| tf("The download {} is broken: {}", &[&name, &e.to_string()]);
    let file = fs::File::open(package).map_err(|e| broken(&e))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| broken(&e))?;
    fs::create_dir_all(folder).map_err(io(folder))?;
    for (name, want) in files {
        let mut bytes = Vec::new();
        let entry = zip.by_name(&format!("build/native/bin/x64/{name}")).map_err(|e| broken(&e))?;
        entry.take(64 << 20).read_to_end(&mut bytes).map_err(|e| broken(&e))?;
        if net::hex(&Sha256::digest(&bytes)) != *want {
            return Err(tf("{} is not the file it should be. It was deleted.", &[name]));
        }
        let (part, to) = (folder.join(format!("{name}.part")), folder.join(name));
        fs::write(&part, bytes).map_err(io(&part))?;
        if !signed(&part) {
            let _ = fs::remove_file(&part);
            return Err(tf("{} is not signed by {}. It was deleted.", &[name, MICROSOFT]));
        }
        fs::rename(&part, &to).map_err(io(&to))?;
    }
    Ok(())
}

fn compile(dirs: &Dirs, cargo: &Path, job: &Job) -> Result<(), String> {
    job.title("Build");
    let mut out = clean(cargo, dirs);
    out.args(["build", "--locked", "--release", "-p", "victory"]).current_dir(dirs.source());
    for name in ["PATH", "CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(name) {
            out.env(name, value);
        }
    }
    out.env("CARGO_TERM_COLOR", "never");
    job.run_shown(out, &log(dirs))
}

/// Puts the built engine into `engine\current`, and what was there into `engine\previous`. Only one that answers.
fn install(dirs: &Dirs) -> Result<(), String> {
    let (built, engine) = (dirs.source().join(r"target\release"), dirs.engine());
    let [new, current, previous] = ["new", "current", "previous"].map(|n| engine.join(n));
    remove(&new)?;
    copy_files(&built.join("D3D12"), &new.join("D3D12"))?;
    copy_files(&dirs.source().join(FIDELITYFX), &new.join("fidelityfx"))?;
    for file in fs::read_dir(new.join("fidelityfx")).map_err(io(&new))?.flatten().map(|f| f.path()) {
        let dll = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll"));
        if dll && !win::signer(&file).is_some_and(|s| s.starts_with(AMD)) {
            let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            remove(&new)?;
            return Err(tf("{} is not signed by {}. It was deleted.", &[&name, AMD]));
        }
    }
    let exe = new.join("victory.exe");
    fs::copy(built.join("victory.exe"), &exe).map_err(io(&exe))?;
    let mut ask = clean(&exe, dirs);
    ask.arg("--version");
    if !first_line(ask).is_some_and(|l| l.starts_with("victory")) {
        return Err(t("The new engine does not start. The old one stays."));
    }
    let [y, m, d, h, min, s] = win::now();
    let stamp = format!("{}made={y:04}{m:02}{d:02}-{h:02}{min:02}{s:02}\n", recipe());
    settings::write(&new.join("engine.txt"), &stamp).map_err(io(&new))?;
    remove(&previous)?;
    if current.exists() {
        fs::rename(&current, &previous).map_err(io(&current))?;
    }
    fs::rename(&new, &current).map_err(io(&current))
}

fn remove(dir: &Path) -> Result<(), String> {
    if dir.exists() { fs::remove_dir_all(dir).map_err(io(dir)) } else { Ok(()) }
}

fn copy_files(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(io(to))?;
    let missing = |e: std::io::Error| tf("Cannot read {}: {}", &[&from.display().to_string(), &e.to_string()]);
    for file in fs::read_dir(from).map_err(missing)?.flatten().filter(|f| f.path().is_file()) {
        fs::copy(file.path(), to.join(file.file_name())).map_err(io(to))?;
    }
    Ok(())
}

/// Swaps the engine in use with the one before it.
pub fn go_back(dirs: &Dirs) -> Result<(), String> {
    let engine = dirs.engine();
    let [new, current, previous] = ["new", "current", "previous"].map(|n| engine.join(n));
    remove(&new)?;
    for (from, to) in [(&current, &new), (&previous, &current), (&new, &previous)] {
        fs::rename(from, to).map_err(io(from))?;
    }
    Ok(())
}

/// Finishes or undoes a swap that was cut off. Called at the start.
pub fn recover(dirs: &Dirs) {
    let engine = dirs.engine();
    let [new, current, previous] = ["new", "current", "previous"].map(|n| engine.join(n));
    // engine.txt is written last, so only a whole engine has one.
    let whole = new.join("engine.txt").is_file();
    let _ = match (current.exists(), previous.exists()) {
        (false, _) if whole => fs::rename(&new, &current),
        (false, true) => fs::rename(&previous, &current),
        (true, false) if whole => fs::rename(&new, &previous),
        _ => Ok(()),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::folder;
    use crate::work;

    /// The fake of examples\fake_victory.rs, which `cargo test` builds too. It plays git and cargo as well.
    fn fake() -> PathBuf {
        let here = std::env::current_exe().unwrap();
        here.ancestors().nth(2).unwrap().join(r"examples\fake_victory.exe")
    }

    fn files(dir: &Path, list: &[(&str, &str)]) {
        for (name, text) in list {
            let path = dir.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    #[test]
    fn a_build_that_is_cut_off_goes_on() {
        let dirs = Dirs { local: folder("engine") };
        let job = work::job(|| ()).1;
        let program = fake();
        // What the source would bring. (No DLLs, so that no signature of AMD's is needed.)
        let src = dirs.source();
        files(&src, &[(r"bin\fidelityfx-2.4.0\LICENSE.txt", ""), (r"target\release\D3D12\D3D12Core.dll", "")]);
        fs::create_dir_all(dirs.own()).unwrap();

        // git fails: its own words come out, and nothing counts as done.
        files(&src, &[("fake.txt", "git-fails=1\n")]);
        let error = source(&dirs, &program, None, &job).unwrap_err();
        assert!(error.contains("fatal: the repository is gone"), "{error}");
        assert!(!dirs.own().join("source.txt").exists());

        // The source is there, the compiler fails.
        files(&src, &[("fake.txt", "cargo-fails=1\n"), ("Cargo.lock", "")]);
        source(&dirs, &program, None, &job).unwrap();
        let error = compile(&dirs, &program, &job).unwrap_err();
        assert!(error.contains("error[E0001]: the first one"), "{error}");
        assert_eq!(status(&dirs), Status::Missing);

        // Again: the source step has nothing to do (git would fail now), the build goes through.
        files(&src, &[("fake.txt", "git-fails=1\n")]);
        source(&dirs, &program, None, &job).unwrap();
        compile(&dirs, &program, &job).unwrap();
        install(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Ready);
        assert!(!has_previous(&dirs));
        assert!(made(&dirs).is_some());

        // An engine that does not answer never replaces one that does.
        fs::write(src.join(r"target\release\victory.exe"), "broken").unwrap();
        assert!(install(&dirs).is_err());
        assert_eq!(status(&dirs), Status::Ready);

        // A newer one does, and the old one can come back.
        compile(&dirs, &program, &job).unwrap();
        install(&dirs).unwrap();
        fs::write(dirs.engine().join(r"previous\engine.txt"), "commit=old\n").unwrap();
        assert!(has_previous(&dirs));
        go_back(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Older);
        go_back(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Ready);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_swap_that_is_cut_off_leaves_an_engine() {
        for there in ["new previous", "previous", "new", "current new", "current previous"] {
            let dirs = Dirs { local: folder("swap") };
            for name in there.split(' ') {
                files(&dirs.engine().join(name), &[("victory.exe", ""), ("engine.txt", "")]);
            }
            recover(&dirs);
            assert!(dirs.victory().is_file(), "{there}");
            fs::remove_dir_all(dirs.local).unwrap();
        }
    }

    #[test]
    fn only_the_right_files_come_out_of_the_package() {
        use std::io::Write;
        let dir = folder("sdk");
        let package = dir.join("package.nupkg");
        let mut zip = zip::ZipWriter::new(fs::File::create(&package).unwrap());
        zip.start_file("build/native/bin/x64/a.dll", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"good").unwrap();
        zip.finish().unwrap();
        let good = net::hex(&Sha256::digest(b"good"));
        let out = dir.join("out");
        assert!(unpack_sdk(&package, &out, &[("a.dll", "00")], |_| true).is_err());
        assert!(unpack_sdk(&package, &out, &[("a.dll", &good)], |_| false).is_err());
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
        assert!(unpack_sdk(&package, &out, &[("b.dll", &good)], |_| true).is_err());
        unpack_sdk(&package, &out, &[("a.dll", &good)], |_| true).unwrap();
        assert!(hash_is(&out.join("a.dll"), &good));
        fs::write(&package, "not a zip").unwrap();
        assert!(unpack_sdk(&package, &out, &[("a.dll", &good)], |_| true).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    /// The whole way for real, as on a player's PC: `cargo test -- --ignored --nocapture a_real_build`.
    #[test]
    #[ignore = "downloads from github.com and nuget.org, builds for minutes, needs 2 GB of disk"]
    fn a_real_build() {
        let dirs = Dirs { local: folder("real") };
        // The PC is in use while this runs.
        files(&dirs.own(), &[(r".cargo\config.toml", "[build]\njobs = 8\n")]);
        let [git, cargo, _] = tools().map(|t| t.path.unwrap());
        let (work, job) = work::job(|| ());
        let began = std::time::Instant::now();
        let said = |what: &str| eprintln!("{what}: {} s", began.elapsed().as_secs());
        source(&dirs, &git, None, &job).unwrap();
        said("source");
        sdk(&dirs.source(), &dirs.own().join("downloads"), &job).unwrap();
        said("sdk");
        compile(&dirs, &cargo, &job).unwrap();
        said(&format!("build ({})", work.state().line));
        install(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Ready);
        // Once more: nothing is left to do.
        build(&dirs, &git, &cargo, None, &job).unwrap();
        said("again");
        assert!(has_previous(&dirs));
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn the_patch_is_the_repositorys_and_ready_for_git() {
        assert!(patch().starts_with("diff --git ") && !patch().contains('\r'));
        assert!(recipe().contains(COMMIT));
    }
}
