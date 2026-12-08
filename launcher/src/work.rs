//! One long job on a thread of its own, and what the window shows of it.

use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

use crate::i18n::{t, tf};
use crate::settings::Dirs;
use crate::win;

#[derive(Clone)]
pub struct State {
    /// What it does now, in English (the window translates it).
    pub title: &'static str,
    /// The newest line of a program's output.
    pub line: String,
    pub done: u64,
    pub total: u64,
    began: Instant,
    /// Where `done` stood at `began`: what an earlier run had finished does not count for the time left.
    base: Option<u64>,
    pub ended: Option<Result<(), String>>,
}

impl State {
    pub fn seconds(&self) -> u64 {
        self.began.elapsed().as_secs()
    }

    /// Seconds left at the pace so far, once there is a pace to speak of.
    pub fn left(&self) -> Option<u64> {
        let made = self.done.checked_sub(self.base?)?;
        let took = self.began.elapsed().as_secs_f64();
        (made > 0 && took > 5.0).then(|| ((self.total.saturating_sub(self.done)) as f64 * took / made as f64) as u64)
    }
}

struct Shared {
    state: Mutex<State>,
    stop: AtomicBool,
    group: win::Group,
    repaint: Box<dyn Fn() + Send + Sync>,
}

/// The window's end of a job.
pub struct Work(Arc<Shared>);

/// The job's own end.
pub struct Job(Arc<Shared>);

pub fn job(repaint: impl Fn() + Send + Sync + 'static) -> (Work, Job) {
    let state =
        State { title: "", line: String::new(), done: 0, total: 0, began: Instant::now(), base: None, ended: None };
    let shared = Arc::new(Shared {
        state: Mutex::new(state),
        stop: AtomicBool::new(false),
        group: win::Group::new(),
        repaint: Box::new(repaint),
    });
    (Work(shared.clone()), Job(shared))
}

pub fn start(
    repaint: impl Fn() + Send + Sync + 'static,
    task: impl FnOnce(&Job) -> Result<(), String> + Send + 'static,
) -> Work {
    let (work, job) = job(repaint);
    std::thread::spawn(move || {
        let end = task(&job);
        job.set(|s| s.ended = Some(end));
    });
    work
}

impl Work {
    pub fn state(&self) -> State {
        self.0.state.lock().unwrap().clone()
    }

    pub fn stopped(&self) -> bool {
        self.0.stop.load(Ordering::Relaxed)
    }

    /// Ends the running program and the job with it.
    pub fn stop(&self) {
        self.0.stop.store(true, Ordering::Relaxed);
        self.0.group.end();
    }
}

impl Job {
    fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.0.state.lock().unwrap());
        (self.0.repaint)();
    }

    pub fn title(&self, title: &'static str) {
        self.set(|s| {
            (s.title, s.done, s.total, s.base) = (title, 0, 0, None);
            s.line.clear();
            s.began = Instant::now();
        });
    }

    pub fn progress(&self, done: u64, total: u64) {
        self.set(|s| {
            (s.done, s.total) = (done, total);
            s.base.get_or_insert(done);
        });
    }

    pub fn stopped(&self) -> Result<(), String> {
        if self.0.stop.load(Ordering::Relaxed) { Err(t("Stopped.")) } else { Ok(()) }
    }

    /// Runs a program with no window. Every line it prints goes to `log` and to `on_line`. A bad end is an error that
    /// says its first line with an error in it.
    pub fn run(&self, mut program: Command, log: &Path, mut on_line: impl FnMut(&str)) -> Result<(), String> {
        self.stopped()?;
        let name = Path::new(program.get_program()).file_name().unwrap_or_default().to_string_lossy().into_owned();
        let cannot = |e: std::io::Error| tf("Cannot run {}: {}", &[&name, &e.to_string()]);
        let mut log =
            open_log(log).map_err(|e| tf("Cannot write {}: {}", &[&log.display().to_string(), &e.to_string()]))?;
        let _ = writeln!(log, "> {program:?}");
        let (reader, writer) = std::io::pipe().map_err(cannot)?;
        program.stdin(Stdio::null()).stdout(writer.try_clone().map_err(cannot)?).stderr(writer);
        // What is done here may take an hour; the PC stays usable.
        program.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
        let mut child = program.spawn().map_err(cannot)?;
        self.0.group.add(&child);
        // Stopped between the question above and here.
        if self.stopped().is_err() {
            self.0.group.end();
        }
        // The last writing end in this process goes with it, so that the reading below ends.
        drop(program);
        let (mut bad, mut last) = (None, String::new());
        let mut reader = BufReader::new(reader);
        let mut raw = Vec::new();
        while reader.read_until(b'\n', &mut raw).is_ok_and(|n| n > 0) {
            let line = String::from_utf8_lossy(&raw).trim_end().to_owned();
            raw.clear();
            let _ = writeln!(log, "{line}");
            let lower = line.trim_start().to_lowercase();
            if bad.is_none() && ["error", "fatal:", "failed"].iter().any(|w| lower.starts_with(w)) {
                bad = Some(line.trim().to_owned());
            }
            on_line(&line);
            if !line.trim().is_empty() && !line.starts_with("PROGRESS ") {
                last = line.trim().to_owned();
            }
        }
        let status = child.wait().map_err(cannot)?;
        self.stopped()?;
        if status.success() {
            return Ok(());
        }
        let code = format!("0x{:08X}", status.code().unwrap_or(-1) as u32);
        Err(format!("{} {}", bad.unwrap_or(last), tf("{} ended with {}.", &[&name, &code])).trim().to_owned())
    }

    /// `run`, with the newest line shown in the window.
    pub fn run_shown(&self, program: Command, log: &Path) -> Result<(), String> {
        self.run(program, log, |line| self.set(|s| line.trim().clone_into(&mut s.line)))
    }
}

fn open_log(path: &Path) -> std::io::Result<std::fs::File> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::OpenOptions::new().create(true).append(true).open(path)
}

/// A program of ours to run, with only the Windows basics of this PC's environment. (The old launcher handed the game
/// every variable there was, and the game's crash reporter has been seen to send them all away.)
pub fn clean(program: &Path, dirs: &Dirs) -> Command {
    const BASICS: [&str; 22] = [
        "SystemRoot",
        "windir",
        "SystemDrive",
        "ComSpec",
        "TEMP",
        "TMP",
        "APPDATA",
        "USERPROFILE",
        "ProgramData",
        "ALLUSERSPROFILE",
        "PUBLIC",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "CommonProgramFiles",
        "CommonProgramFiles(x86)",
        "CommonProgramW6432",
        "DriverData",
        "NUMBER_OF_PROCESSORS",
        "PROCESSOR_ARCHITECTURE",
        "PROCESSOR_IDENTIFIER",
        "OS",
    ];
    let mut out = Command::new(program);
    out.env_clear();
    for name in BASICS {
        if let Some(value) = std::env::var_os(name) {
            out.env(name, value);
        }
    }
    out.env("LOCALAPPDATA", &dirs.local);
    if let Some(windows) = std::env::var_os("SystemRoot").map(PathBuf::from) {
        out.env("PATH", std::env::join_paths([windows.join("System32"), windows]).unwrap_or_default());
    }
    out
}

/// The first line a program prints, when it answers within half a minute.
pub fn first_line(program: Command) -> Option<String> {
    output(program)?.lines().next().map(|l| l.trim().to_owned())
}

/// What a program prints (64 KiB at most), when it answers within half a minute and ends well.
pub fn output(mut program: Command) -> Option<String> {
    program.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW);
    let mut child = program.spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::Read::read_to_string(&mut std::io::Read::take(&mut out, 1 << 16), &mut text);
        let _ = tx.send(text);
    });
    let text = rx.recv_timeout(Duration::from_secs(30));
    if text.is_err() {
        let _ = child.kill();
    }
    let good = child.wait().is_ok_and(|s| s.success());
    text.ok().filter(|_| good)
}
