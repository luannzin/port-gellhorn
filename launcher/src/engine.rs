//! Getting the engine, `larp.exe`, in one of two ways. Ready-made: a package on the engine release of this launcher's
//! version, taken only when the owner signed the list of what is in it. Or built on the player's PC, what setup.ps1
//! does by hand: larp's source at a fixed commit, this repository's patch, Microsoft's Agility SDK and AMD's FSR. Every
//! step can be stopped, or cut off by a power loss, and is done again or skipped next time. No file of NVIDIA's is
//! fetched or kept: larp's source at that commit has none, a build takes only its own files, and a package with one is
//! refused.

use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

use crate::i18n::{l, t, tf};
use crate::saves::{self, List};
use crate::settings::{self, Dirs, get};
use crate::work::{Job, clean, first_line};
use crate::{net, update, win};

/// The ready-made engine on the engine release of this version, `engine-v<version>`. launcher\package.ps1 makes it.
const PACKAGE: &str = concat!("port-gellhorn-engine-", env!("CARGO_PKG_VERSION"), "-win64.zip");

const REPOSITORY: &str = "https://github.com/gamingwithhomie/larp";
/// Git names a commit after what is in it, so this is also the check of the source. It is larp's release for AMD
/// cards `v1.2.3-amd.2`.
pub const COMMIT: &str = "dfb857461bb539e645abc4ef4e2f17bf2c0bb257";
/// This repository's changes to larp. Empty while there are none, and then nothing is applied.
const PATCH: &str = include_str!("../../patches/larp-rx7600.patch");

/// larp asks Windows for the version of the D3D12Core.dll beside it: 621 here.
const AGILITY: &str = "1.621.0";
/// The two files of it that are used, and their SHA-256.
const AGILITY_FILES: [(&str, &str); 2] = [
    ("D3D12Core.dll", "156098a8827828f378fc62d1a148b44cd062429e7dec14f109540f7b5b2048df"),
    ("d3d12SDKLayers.dll", "c88965578df1e99c12beb178c77aee0c0359c85f0f50e506cb08afe12ec10cdd"),
];
const MICROSOFT: &str = "Microsoft Corporation";
/// AMD's upscaler and frame generation. larp's source has none: these are the files that ReVIctory's source holds at
/// its commit 44406e7, which every run here used. Each is kept only with its SHA-256, and a DLL only with AMD's
/// signature.
const FSR: &str = "2.4.0";
const FSR_FROM: &str = "https://raw.githubusercontent.com/ReTerryDavis/ReVIctory/44406e7aafc7b2185bd691c17f81d053223223b9/bin/fidelityfx-2.4.0";
const FSR_FILES: [(&str, &str); 4] = [
    ("LICENSE.txt", "30ff9c2bbc8c30557785e9c4858eb445374ced643eaa6f7c9f49ef64a90ae689"),
    ("amd_fidelityfx_framegeneration_dx12.dll", "e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6"),
    ("amd_fidelityfx_loader_dx12.dll", "e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb"),
    ("amd_fidelityfx_upscaler_dx12.dll", "aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace"),
];
const AMD: &str = "Advanced Micro Devices";

/// The patch as git wants it, whatever line ends the checkout of this repository has.
pub fn patch() -> String {
    PATCH.replace("\r\n", "\n")
}

/// What an engine of this launcher is made of, whoever built it.
fn recipe() -> String {
    format!("commit={COMMIT}\npatch={}\nagility={AGILITY}\nfsr={FSR}\n", net::hex(&Sha256::digest(patch())))
}

/// What larp's translations depend on in the patch: its changes to the translator (`crates/larp-shader/src`) and to
/// the shader cache's own file, both of which the key of every cached translation takes (`build` in
/// `shader_cache.rs`). Another one means that no translation in the cache is read again.
fn translator(patch: &str) -> String {
    let mut hash = Sha256::new();
    for file in format!("\n{patch}").split("\ndiff --git ").skip(1) {
        if file.starts_with("a/crates/larp-shader/src/") || file.starts_with("a/crates/larp-gpu/src/shader_cache.rs ") {
            hash.update(file);
        }
    }
    net::hex(&hash.finalize())
}

/// Since when (seconds since 1970) the translations in the cache are this launcher's translator's: as the engine in
/// use says when it has the same translator, now when it has another. One of a launcher that did not write it down is
/// taken for the same, since the time it was put in place: whatever it is, what was translated before it is older
/// still. With none in use, 0: a cache that is there may be this translator's. No translation is taken for dead that
/// may be this translator's.
fn translations_since(current: &Path, mine: &str) -> u64 {
    let seconds = |t: std::time::SystemTime| t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let stamp = current.join("engine.txt");
    let text = fs::read_to_string(&stamp).unwrap_or_default();
    match get(&text, "translator") {
        Some(id) if id == mine => get(&text, "translations_since").and_then(|s| s.parse().ok()).unwrap_or(0),
        Some(_) => seconds(std::time::SystemTime::now()),
        None => fs::metadata(&stamp).and_then(|m| m.modified()).map_or(0, seconds),
    }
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
        Ok(text) if dirs.exe().is_file() => {
            if text.starts_with(&recipe()) {
                Status::Ready
            } else {
                Status::Older
            }
        }
        _ => Status::Missing,
    }
}

/// What is written down about the engine in use. `made`: when it was put in place, as `i18n::date` takes it. `from`:
/// `package` or `here`.
pub fn said(dirs: &Dirs, key: &str) -> String {
    let text = fs::read_to_string(dirs.engine().join("current").join("engine.txt")).unwrap_or_default();
    get(&text, key).unwrap_or_default().to_owned()
}

/// An engine before the one in use that this launcher can play with: one of its own recipe. One of an older launcher
/// would only bring the Engine step back.
pub fn has_previous(dirs: &Dirs) -> bool {
    let previous = dirs.engine().join("previous");
    previous.join("larp.exe").is_file()
        && fs::read_to_string(previous.join("engine.txt")).is_ok_and(|text| text.starts_with(&recipe()))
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

/// The ready-made engine, from the engine release of this launcher's version and from nowhere else: a release apart
/// from the launcher's own, so that the one players see holds only the launcher. Microsoft's files come from Microsoft.
pub fn fetch(dirs: &Dirs, job: &Job) -> Result<(), String> {
    let new = dirs.engine().join("new");
    job.title("Get the engine");
    let at = |name: &str| format!("{}/engine-v{}/{name}", update::RELEASES, env!("CARGO_PKG_VERSION"));
    let text = net::read(&at("engine-manifest.txt"), 1 << 16)?;
    let signature = net::read(&at("engine-manifest.sig"), 64)?;
    let package = package(&text, &signature, &update::KEY)?;
    let zip = dirs.own().join("downloads").join(PACKAGE);
    let got = net::save(&at(PACKAGE), &zip, package.size, |done, _| {
        job.progress(done, package.size);
        job.stopped()
    });
    let done = got.and_then(|()| unpack(&zip, &package, &new));
    // It has done its job, or it is not what it should be.
    let _ = fs::remove_file(&zip);
    done?;
    // Those of the engine in use need no download.
    let _ = copy_files(&dirs.engine().join(r"current\D3D12"), &new.join("D3D12"));
    sdk(&new.join("D3D12"), &dirs.own().join("downloads"), job)?;
    job.title("Put it in place");
    use_new(dirs, "package")
}

/// What the signed list says about the package.
struct Package {
    size: u64,
    sha256: String,
    files: List,
}

/// Only a list that the owner signed, and only one for this launcher: an older package, signed as well, is refused.
fn package(text: &[u8], signature: &[u8], key: &[u8; 32]) -> Result<Package, String> {
    let text = update::checked(text, signature, key)?;
    let files = saves::written(text);
    let ours = get(text, "version") == Some(env!("CARGO_PKG_VERSION"))
        && recipe().lines().all(|want| text.lines().any(|line| line == want))
        && files.contains_key("larp.exe")
        && files.keys().all(|path| plain(path) && !nvidia(path));
    let size = get(text, "size").and_then(|n| n.parse().ok());
    match (ours, size, get(text, "sha256")) {
        (true, Some(size), Some(sha256)) => Ok(Package { size, sha256: sha256.to_owned(), files }),
        _ => Err(t("This engine is not for this version of the launcher. Nothing was installed.")),
    }
}

/// A path that can only be below the folder it is put in.
fn plain(path: &str) -> bool {
    path.split('/').all(|part| {
        !part.is_empty()
            && !part.ends_with('.')
            && !saves::reserved(part)
            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    })
}

/// A file of NVIDIA's (DLSS, Streamline, NVAPI), which no engine of this launcher holds.
fn nvidia(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    path.split('/').any(|part| ["nvngx", "nvapi", "dlss", "streamline", "sl."].iter().any(|n| part.starts_with(n)))
}

/// The files of the list, no other ones, and each only when it is the one it should be.
fn unpack(zip: &Path, package: &Package, to: &Path) -> Result<(), String> {
    let wrong = |name: &str| tf("{} is not the file it should be. It was deleted.", &[name]);
    let broken = |e: &dyn std::fmt::Display| tf("The download {} is broken: {}", &[PACKAGE, &e.to_string()]);
    if !net::is(zip, package.size, &package.sha256) {
        return Err(wrong(PACKAGE));
    }
    let mut zip = zip::ZipArchive::new(fs::File::open(zip).map_err(|e| broken(&e))?).map_err(|e| broken(&e))?;
    if zip.len() != package.files.len() {
        return Err(wrong(PACKAGE));
    }
    remove(to)?;
    for (name, (size, hash)) in &package.files {
        let mut bytes = Vec::new();
        zip.by_name(name).map_err(|e| broken(&e))?.take(*size).read_to_end(&mut bytes).map_err(|e| broken(&e))?;
        if net::hex(&Sha256::digest(&bytes)) != *hash {
            return Err(wrong(name));
        }
        let target = to.join(name);
        fs::create_dir_all(target.parent().unwrap_or(to)).map_err(io(&target))?;
        fs::write(&target, bytes).map_err(io(&target))?;
    }
    Ok(())
}

/// Everything from nothing to an engine that answers. `copy`: a checkout on this PC to take the source from.
pub fn build(dirs: &Dirs, git: &Path, cargo: &Path, copy: Option<&Path>, job: &Job) -> Result<(), String> {
    fs::create_dir_all(dirs.own()).map_err(io(&dirs.own()))?;
    let _ = fs::remove_file(log(dirs));
    source(dirs, git, copy, job)?;
    sdk(&parts(dirs).join("D3D12"), &dirs.own().join("downloads"), job)?;
    fsr(&parts(dirs).join("fsr"), job)?;
    compile(dirs, cargo, job)?;
    job.title("Put it in place");
    install(dirs)
}

/// What a build here takes beside larp's own files: Microsoft's and AMD's, kept between builds.
fn parts(dirs: &Dirs) -> PathBuf {
    dirs.own().join("parts")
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
    // Ignored files stay: the build's own folder, target, so that a build again is short.
    job.run_shown(git(&["clean", "-fdq"]), &log)?;
    let mut head = String::new();
    job.run(git(&["rev-parse", "HEAD"]), &log, |line| line.trim().clone_into(&mut head))?;
    if head != COMMIT {
        return Err(tf("The source is {} and not {}.", &[&head, COMMIT]));
    }
    let patch = patch();
    if !patch.is_empty() {
        job.title("Apply the patch");
        let file = dirs.own().join("larp-rx7600.patch");
        settings::write(&file, &patch).map_err(io(&file))?;
        job.run_shown(git(&["apply", "--whitespace=nowarn", &file.to_string_lossy()]), &log)?;
    }
    settings::write(&stamp, &recipe()).map_err(io(&stamp))
}

fn hash_is(path: &Path, want: &str) -> bool {
    net::sha256(path).is_ok_and(|h| h == want)
}

/// AMD's FSR files, each downloaded only when it is not there yet and kept only when it is the one it should be.
fn fsr(folder: &Path, job: &Job) -> Result<(), String> {
    if FSR_FILES.iter().all(|(name, want)| hash_is(&folder.join(name), want)) {
        return Ok(());
    }
    job.title("Get AMD's FSR");
    for (name, want) in FSR_FILES {
        let (part, to) = (folder.join(format!("{name}.part")), folder.join(name));
        if hash_is(&to, want) {
            continue;
        }
        net::save(&format!("{FSR_FROM}/{name}"), &part, 128 << 20, |done, total| {
            job.progress(done, total);
            job.stopped()
        })?;
        if !hash_is(&part, want) {
            let _ = fs::remove_file(&part);
            return Err(tf("{} is not the file it should be. It was deleted.", &[name]));
        }
        if name.ends_with(".dll") && !win::signer(&part).is_some_and(|s| s.starts_with(AMD)) {
            let _ = fs::remove_file(&part);
            return Err(tf("{} is not signed by {}. It was deleted.", &[name, AMD]));
        }
        fs::rename(&part, &to).map_err(io(&to))?;
    }
    Ok(())
}

/// Microsoft's Agility SDK: Windows 10's own Direct3D 12 stops at shader model 6.5.
fn sdk(folder: &Path, downloads: &Path, job: &Job) -> Result<(), String> {
    if AGILITY_FILES.iter().all(|(name, want)| hash_is(&folder.join(name), want)) {
        return Ok(());
    }
    job.title("Get Microsoft's Agility SDK");
    let package = downloads.join(format!("agility-{AGILITY}.nupkg"));
    if !package.is_file() {
        let part = package.with_extension("part");
        let name = "microsoft.direct3d.d3d12";
        let url = format!("https://api.nuget.org/v3-flatcontainer/{name}/{AGILITY}/{name}.{AGILITY}.nupkg");
        net::save(&url, &part, 512 << 20, |done, total| {
            job.progress(done, total);
            job.stopped()
        })?;
        fs::rename(&part, &package).map_err(io(&package))?;
    }
    let done = unpack_sdk(&package, folder, &AGILITY_FILES, |f| win::signer(f).as_deref() == Some(MICROSOFT));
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
    out.args(["build", "--locked", "--release", "-p", "larp"]).current_dir(dirs.source());
    for name in ["PATH", "CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(value) = std::env::var_os(name) {
            out.env(name, value);
        }
    }
    out.env("CARGO_TERM_COLOR", "never");
    job.run_shown(out, &log(dirs))
}

/// Puts what was built here in place: larp.exe, the replacement shaders its build compiled beside the source (they do
/// not follow the build's folder), and Microsoft's and AMD's files.
fn install(dirs: &Dirs) -> Result<(), String> {
    let (target, new) = (dirs.source().join("target"), dirs.engine().join("new"));
    remove(&new)?;
    for (from, to) in [(parts(dirs).join("D3D12"), "D3D12"), (parts(dirs).join("fsr"), "fsr")] {
        copy_files(&from, &new.join(to))?;
    }
    copy_files(&target.join("shader-replace"), &new.join("shader-replace"))?;
    let exe = new.join("larp.exe");
    fs::copy(target.join(r"release\larp.exe"), &exe).map_err(io(&exe))?;
    use_new(dirs, "here")
}

/// Puts `engine\new` into `engine\current`, and what was there into `engine\previous`. Only one that answers, and only
/// with DLLs that are signed by those who make them.
fn use_new(dirs: &Dirs, from: &str) -> Result<(), String> {
    let engine = dirs.engine();
    let [new, current, previous] = ["new", "current", "previous"].map(|n| engine.join(n));
    for (folder, maker) in [("D3D12", MICROSOFT), ("fsr", AMD)] {
        for file in fs::read_dir(new.join(folder)).map_err(io(&new))?.flatten().map(|f| f.path()) {
            let dll = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("dll"));
            if dll && !win::signer(&file).is_some_and(|s| s.starts_with(maker)) {
                let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
                remove(&new)?;
                return Err(tf("{} is not signed by {}. It was deleted.", &[&name, maker]));
            }
        }
    }
    let mut ask = clean(&new.join("larp.exe"), dirs);
    ask.arg("--version");
    if !first_line(ask).is_some_and(|l| l.starts_with("larp")) {
        return Err(t("The new engine does not start. The old one stays."));
    }
    let mine = translator(&patch());
    let since = translations_since(&current, &mine);
    let stamp =
        format!("{}made={}\nfrom={from}\ntranslator={mine}\ntranslations_since={since}\n", recipe(), win::stamp());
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

/// A folder with its folders, but no download that was cut off (`.part`).
fn copy_files(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(io(to))?;
    let missing = |e: std::io::Error| tf("Cannot read {}: {}", &[&from.display().to_string(), &e.to_string()]);
    for entry in fs::read_dir(from).map_err(missing)?.flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        if path.is_dir() {
            copy_files(&path, &to.join(&name))?;
        } else if !name.to_string_lossy().ends_with(".part") {
            fs::copy(&path, to.join(&name)).map_err(io(to))?;
        }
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
    use ed25519_dalek::{Signer, SigningKey};

    /// The fake of examples\fake_larp.rs, which `cargo test` builds too. It plays git and cargo as well.
    fn fake() -> PathBuf {
        let here = std::env::current_exe().unwrap();
        here.ancestors().nth(2).unwrap().join(r"examples\fake_larp.exe")
    }

    fn files(dir: &Path, list: &[(&str, &str)]) {
        for (name, text) in list {
            let path = dir.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    /// Only the translator's files and the cache's own make another translator; an engine says since when its own
    /// translations are, and carries the time over to the next one of the same translator.
    #[test]
    fn the_translator_and_since_when_its_translations_are() {
        let fake = |shader: &str, other: &str| {
            format!(
                "diff --git a/crates/larp-shader/src/emit/lower.rs b/crates/larp-shader/src/emit/lower.rs\n+{shader}\n\
                 diff --git a/crates/larp-gpu/src/queue.rs b/crates/larp-gpu/src/queue.rs\n+{other}\n"
            )
        };
        assert_eq!(translator(&fake("a", "b")), translator(&fake("a", "c")));
        assert_ne!(translator(&fake("a", "b")), translator(&fake("x", "b")));
        assert_ne!(translator(&patch()), translator(""));
        let dir = folder("since");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        // None in use: nothing is taken for dead.
        assert_eq!(translations_since(&dir, "mine"), 0);
        fs::write(dir.join("engine.txt"), "translator=mine\ntranslations_since=1000\n").unwrap();
        assert_eq!(translations_since(&dir, "mine"), 1000);
        assert!(translations_since(&dir, "another") >= now);
        // Of a launcher that did not write it down: since it was put in place.
        fs::write(dir.join("engine.txt"), "made=20261210-120000\n").unwrap();
        let past = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
        fs::File::options().write(true).open(dir.join("engine.txt")).unwrap().set_modified(past).unwrap();
        assert!((now - 7201..=now - 7199).contains(&translations_since(&dir, "mine")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_build_that_is_cut_off_goes_on() {
        let dirs = Dirs { local: folder("engine") };
        let job = work::job(|| ()).1;
        let program = fake();
        // What Microsoft and AMD would bring, and a download of theirs that was cut off. (No DLLs, so that no
        // signatures are needed.)
        let src = dirs.source();
        files(&parts(&dirs).join("fsr"), &[("LICENSE.txt", ""), ("amd_fidelityfx_loader_dx12.dll.part", "cut")]);
        files(&parts(&dirs).join("D3D12"), &[("LICENSE.txt", "")]);

        // git fails: its own words come out, and nothing counts as done.
        files(&src, &[("fake.txt", "git-fails=1\n")]);
        let error = source(&dirs, &program, None, &job).unwrap_err();
        assert!(error.contains("fatal: the repository is gone"), "{error}");
        assert!(!dirs.own().join("source.txt").exists());

        // The source is there, the compiler fails.
        files(&src, &[("fake.txt", &format!("cargo-fails=1\nhead={COMMIT}\n")), ("Cargo.lock", "")]);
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
        assert_eq!((said(&dirs, "made").len(), said(&dirs, "from").as_str()), (15, "here"));
        let current = dirs.engine().join("current");
        assert!(current.join(r"shader-replace\heap-2097152\0123456789abcdef.pixel.dxil").is_file());
        assert!(current.join(r"fsr\LICENSE.txt").is_file());
        assert!(!current.join(r"fsr\amd_fidelityfx_loader_dx12.dll.part").exists());

        // An engine that does not answer never replaces one that does.
        fs::write(src.join(r"target\release\larp.exe"), "broken").unwrap();
        assert!(install(&dirs).is_err());
        assert_eq!(status(&dirs), Status::Ready);

        // A newer one does, and the old one can come back, but only one of this launcher is offered.
        compile(&dirs, &program, &job).unwrap();
        install(&dirs).unwrap();
        assert!(has_previous(&dirs));
        fs::write(dirs.engine().join(r"previous\engine.txt"), "commit=old\n").unwrap();
        assert!(!has_previous(&dirs));
        go_back(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Older);
        go_back(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Ready);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn only_a_list_of_the_owners_for_this_launcher_counts() {
        // A key only for this test.
        let pair = SigningKey::from_bytes(&[9; 32]);
        let key = pair.verifying_key().to_bytes();
        let read = |text: &str| package(text.as_bytes(), &pair.sign(text.as_bytes()).to_bytes(), &key);
        let good =
            format!("version={}\n{}size=7\nsha256=ab\nfile cd 3 larp.exe\n", env!("CARGO_PKG_VERSION"), recipe());
        let got = read(&good).unwrap();
        assert_eq!((got.size, got.sha256.as_str(), got.files.len()), (7, "ab", 1));
        for (old, new) in [
            (env!("CARGO_PKG_VERSION"), "0.0.9"),
            (COMMIT, "another"),
            ("patch=", "patch=0"),
            ("size=7", "size=seven"),
            ("sha256=ab\n", ""),
            ("fsr=", "fsr=0"),
            ("larp.exe", "larp.txt"),
        ] {
            assert!(read(&good.replacen(old, new, 1)).is_err(), "{new}");
        }
        // NVIDIA's files, which no engine here holds.
        for path in
            ["dlss/nvngx_dlss.dll", "nvngx_dlssg.dll", "streamline/sl.interposer.dll", "sl.common.dll", "nvapi64.dll"]
        {
            assert!(read(&format!("{good}file cd 3 {path}\n")).is_err(), "{path}");
        }
        assert!(read(&format!("{good}file cd 3 shader-replace/heap-2097152/0123456789abcdef.pixel.dxil\n")).is_ok());
        for path in ["../evil.dll", "D3D12/../../evil.dll", "C:/evil.dll", r"D3D12\evil.dll", "/evil.dll", "a//b"] {
            assert!(read(&format!("{good}file cd 3 {path}\n")).is_err(), "{path}");
        }
        for path in ["D3D12/aux.dll", "a/b.", "a b", "evil.dll:stream", "é"] {
            assert!(read(&format!("{good}file cd 3 {path}\n")).is_err(), "{path}");
        }
        // Signed by someone else, or changed after it was signed.
        let other = SigningKey::from_bytes(&[8; 32]).sign(good.as_bytes()).to_bytes();
        assert!(package(good.as_bytes(), &other, &key).is_err());
        let signature = pair.sign(good.as_bytes()).to_bytes();
        assert!(package(good.replace("cd", "ce").as_bytes(), &signature, &key).is_err());
    }

    #[test]
    fn a_ready_made_engine_is_checked_and_put_in_place() {
        use std::io::Write;
        let dirs = Dirs { local: folder("package") };
        let file = dirs.local.join("package.zip");
        let exe = fs::read(fake()).unwrap();
        let good: [(&str, &[u8]); 3] = [("larp.exe", &exe), ("D3D12/LICENSE.txt", b"one"), ("fsr/LICENSE.txt", b"two")];
        let list = |entries: &[(&str, &[u8])]| -> List {
            entries.iter().map(|(n, b)| (n.to_string(), (b.len() as u64, net::hex(&Sha256::digest(b))))).collect()
        };
        // What is in the zip, and what the list says is in it.
        let get = |entries: &[(&str, &[u8])], files: List| {
            let mut zip = zip::ZipWriter::new(fs::File::create(&file).unwrap());
            for (name, bytes) in entries {
                zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                zip.write_all(bytes).unwrap();
            }
            zip.finish().unwrap();
            let (size, sha256) = (fs::metadata(&file).unwrap().len(), net::sha256(&file).unwrap());
            let package = Package { size, sha256, files };
            unpack(&file, &package, &dirs.engine().join("new")).and_then(|()| use_new(&dirs, "package"))
        };
        let with = |name: &'static str, bytes: &'static [u8]| [good.to_vec(), vec![(name, bytes)]].concat();

        // One byte more, one file more, one file less.
        let mut other = list(&good);
        other.get_mut("larp.exe").unwrap().0 -= 1;
        assert!(get(&good, other).is_err());
        assert!(get(&with("evil.dll", b"x"), list(&good)).is_err());
        assert!(get(&good, list(&with("missing.txt", b"x"))).is_err());
        // All as the list says, but Microsoft or AMD did not sign it.
        for name in ["D3D12/D3D12Core.dll", "fsr/amd_fidelityfx_upscaler_dx12.dll"] {
            let error = get(&with(name, b"x"), list(&with(name, b"x"))).unwrap_err();
            assert!(error.contains(if name.starts_with('D') { MICROSOFT } else { AMD }), "{error}");
        }
        // It does not start.
        let broken = [("larp.exe", &b"broken"[..]), good[1], good[2]];
        assert!(get(&broken, list(&broken)).is_err());
        // The zip is another one than the list is for.
        let package = Package { size: fs::metadata(&file).unwrap().len(), sha256: "ab".into(), files: list(&good) };
        assert!(unpack(&file, &package, &dirs.engine().join("new")).is_err());
        assert_eq!(status(&dirs), Status::Missing);

        get(&good, list(&good)).unwrap();
        assert_eq!((status(&dirs), said(&dirs, "from").as_str()), (Status::Ready, "package"));
        // A bad one later leaves it alone; a good one later keeps it for going back.
        assert!(get(&broken, list(&broken)).is_err());
        assert!(status(&dirs) == Status::Ready && !has_previous(&dirs));
        get(&good, list(&good)).unwrap();
        assert!(has_previous(&dirs));
        fs::remove_dir_all(dirs.local).unwrap();
    }

    #[test]
    fn a_swap_that_is_cut_off_leaves_an_engine() {
        for there in ["new previous", "previous", "new", "current new", "current previous"] {
            let dirs = Dirs { local: folder("swap") };
            for name in there.split(' ') {
                files(&dirs.engine().join(name), &[("larp.exe", ""), ("engine.txt", "")]);
            }
            recover(&dirs);
            assert!(dirs.exe().is_file(), "{there}");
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

    /// What package.ps1 made is what the launcher takes, with the owner's signature when there is one. The folder is in
    /// PACKAGE: `cargo test -- --ignored what_package_ps1_made`.
    #[test]
    #[ignore = "needs a folder that package.ps1 made, downloads from nuget.org"]
    fn what_package_ps1_made() {
        let made = PathBuf::from(std::env::var_os("PACKAGE").unwrap());
        let text = fs::read(made.join("engine-manifest.txt")).unwrap();
        let pair = SigningKey::from_bytes(&[9; 32]);
        let (signature, key) = match fs::read(made.join("engine-manifest.sig")) {
            Ok(signature) => (signature, update::KEY),
            Err(_) => (pair.sign(&text).to_bytes().to_vec(), pair.verifying_key().to_bytes()),
        };
        let package = package(&text, &signature, &key).unwrap();
        let dirs = Dirs { local: folder("made") };
        assert!(!package.files.keys().any(|name| name.starts_with("D3D12")));
        let new = dirs.engine().join("new");
        unpack(&made.join(PACKAGE), &package, &new).unwrap();
        sdk(&new.join("D3D12"), &dirs.own().join("downloads"), &work::job(|| ()).1).unwrap();
        use_new(&dirs, "package").unwrap();
        assert_eq!(status(&dirs), Status::Ready);
        fs::remove_dir_all(dirs.local).unwrap();
    }

    /// The whole way for real, as on a player's PC: `cargo test -- --ignored --nocapture a_real_build`. An empty folder
    /// in REAL is used in the place of a temporary one, and kept for `port-gellhorn.exe --home`.
    #[test]
    #[ignore = "downloads from github.com and nuget.org, builds for minutes, needs 2 GB of disk"]
    fn a_real_build() {
        let kept = std::env::var_os("REAL").map(PathBuf::from);
        let dirs = Dirs { local: kept.clone().unwrap_or_else(|| folder("real")) };
        // The PC is in use while this runs.
        files(&dirs.own(), &[(r".cargo\config.toml", "[build]\njobs = 8\n")]);
        let [git, cargo, _] = tools().map(|t| t.path.unwrap());
        let (work, job) = work::job(|| ());
        let began = std::time::Instant::now();
        let said = |what: &str| eprintln!("{what}: {} s", began.elapsed().as_secs());
        source(&dirs, &git, None, &job).unwrap();
        said("source");
        sdk(&parts(&dirs).join("D3D12"), &dirs.own().join("downloads"), &job).unwrap();
        fsr(&parts(&dirs).join("fsr"), &job).unwrap();
        said("sdk and fsr");
        compile(&dirs, &cargo, &job).unwrap();
        said(&format!("build ({})", work.state().line));
        install(&dirs).unwrap();
        assert_eq!(status(&dirs), Status::Ready);
        // Once more: nothing is left to do.
        build(&dirs, &git, &cargo, None, &job).unwrap();
        said("again");
        assert!(has_previous(&dirs));
        if kept.is_none() {
            fs::remove_dir_all(dirs.local).unwrap();
        }
    }

    #[test]
    fn the_engine_is_the_one_of_setup_ps1() {
        let patch = patch();
        assert!((patch.is_empty() || patch.starts_with("diff --git ")) && !patch.contains('\r'));
        let setup = include_str!("../../setup.ps1");
        for (name, value) in [("commit", COMMIT), ("agility", AGILITY), ("fsr", FSR), ("fsrFrom", FSR_FROM)] {
            assert!(setup.contains(&format!("${name} = '{value}'")), "setup.ps1 has another {name}");
        }
        for (name, hash) in AGILITY_FILES.iter().chain(&FSR_FILES) {
            assert!(setup.contains(&format!("'{name}' = '{hash}'")), "setup.ps1 has another {name}");
        }
    }
}
