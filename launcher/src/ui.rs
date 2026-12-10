//! The window: the steps to get ready, then one page each for playing, video, controls, saves, logs and updates.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Align, Context, Layout, Ui, ViewportCommand};

use crate::cache::{self, There};
use crate::engine::{self, Status, Tool};
use crate::i18n::{self, l, num, span, t, tenth, tf};
use crate::look::{self, Picture, fault, mono, muted, prose, row, section, soft, strong};
use crate::pc::{self, Pc, State};
use crate::play;
use crate::saves::{self, Backup, Kind};
use crate::scene::{LAMPS, Shore, View};
use crate::settings::{self, Dirs, File, get};
use crate::update::{self, Update};
use crate::work::{self, Work};
use crate::{nvidia, report, win};

pub const TITLE: &str = "Port Gellhorn launcher";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Page {
    Play,
    Video,
    Controls,
    Saves,
    Logs,
    Updates,
}

const PAGES: [(Page, &str); 6] = [
    (Page::Play, l("Play")),
    (Page::Video, l("Video")),
    (Page::Controls, l("Controls")),
    (Page::Saves, l("Saves")),
    (Page::Logs, l("Logs")),
    (Page::Updates, l("Updates")),
];

/// Getting ready, in order.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Step {
    Welcome,
    Pc,
    Game,
    Engine,
    FirstPlay,
    Ready,
}

const STEPS: [(Step, &str); LAMPS] = [
    (Step::Pc, l("Your PC")),
    (Step::Game, l("Game")),
    (Step::Engine, l("Engine")),
    (Step::FirstPlay, l("First play")),
];

/// The first step that is not done. It comes from what is on the disk, so a crash or a power cut loses no step. An
/// engine of an older launcher counts as none: this launcher's settings are for its own engine and may break another.
fn next_step(own: &str, game: bool, engine: Status) -> Step {
    let said = |key| get(own, key) == Some("1");
    let steps = [
        (Step::Welcome, said("welcome")),
        (Step::Pc, said("pc")),
        (Step::Game, game),
        (Step::Engine, engine == Status::Ready),
        (Step::FirstPlay, said("ready") || said("played")),
    ];
    steps.iter().find(|(_, done)| !done).map_or(Step::Ready, |(step, _)| *step)
}

/// A long job: the engine, or the shader cache.
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    /// Ready-made.
    Get,
    /// From its source code.
    Build,
    /// The shader cache into another folder.
    Move,
}

/// What a file or folder was picked for.
enum For {
    Game,
    Source,
    Import,
    /// Another port's folder, to bring its saves in.
    Port,
    Export(Backup),
    Cache,
    /// Another settings.ini to take the game's settings from.
    Settings,
}

enum Event {
    Checked([Tool; 3]),
    Picked(For, PathBuf),
    /// The bytes in a cache folder.
    Measured(PathBuf, u64),
    /// Other ports' saves found on this PC (`saves::other_ports`).
    Ports(Vec<(PathBuf, SystemTime)>),
    /// NVIDIA's shader heap as larp.exe read it, and what a change of it said.
    Heap(Option<nvidia::Heap>, Option<Result<String, String>>),
}

pub struct App {
    dirs: Dirs,
    own: File,
    /// larp's settings.ini, which its menu in the game (F10) writes too.
    larp: File,
    pc: Pc,
    /// NVIDIA's shader heap for larp.exe, once read.
    heap: Option<nvidia::Heap>,
    game_problem: Option<String>,
    engine: Status,
    /// How the player gets the engine.
    way: What,
    tools: Option<[Tool; 3]>,
    checking: bool,
    step: Step,
    page: Page,
    work: Option<(What, Work)>,
    /// What went wrong with the last job.
    failed: Option<String>,
    /// Said on the page it happened on.
    note: Option<Result<String, String>>,
    free: pc::Free,
    /// The game's processes. An engine that runs for a job or a check of ours is not among them.
    running: Vec<u32>,
    /// The player has pressed End the game and is asked whether they mean it.
    ending: bool,
    looked: Instant,
    backups: Vec<Backup>,
    /// Other ports' saves found where they keep them (`saves::other_ports`).
    other_ports: Vec<(PathBuf, SystemTime)>,
    saved: Option<(u64, SystemTime)>,
    name: String,
    /// The player's own variables as typed, until saved.
    extra: String,
    deleted: Option<PathBuf>,
    /// Both settings files as they were before a reset.
    before_reset: Option<(String, String)>,
    /// The shader cache's folder, and its bytes once they are counted.
    cache_size: Option<(PathBuf, Option<u64>)>,
    /// A folder picked for the cache, and what is in it, until the player says what to do there.
    cache_pick: Option<(PathBuf, There)>,
    /// What happened to the cache, said under it.
    cache_note: Option<Result<String, String>>,
    updates: Receiver<Result<Update, String>>,
    update: Option<Update>,
    update_problem: Option<String>,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    mark: egui::TextureHandle,
    /// Taken out while a page is drawn on it.
    picture: Option<Picture>,
    #[cfg(debug_assertions)]
    shots: Option<shots::Shots>,
}

impl App {
    pub fn new(ctx: &Context, dirs: Dirs, after_game: bool) -> App {
        look::install(ctx);
        let art = egui::ColorImage::from_rgba_unmultiplied([32, 32], &crate::mark::mark());
        let mark = ctx.load_texture("mark", art, egui::TextureOptions::NEAREST);
        let (tx, rx) = channel();
        let repaint = ctx.clone();
        let mut app = App {
            own: File::open(dirs.own_file()),
            larp: File::ini(dirs.larp_settings()),
            pc: pc::look(&dirs),
            heap: None,
            updates: update::watch(&dirs, move || repaint.request_repaint()),
            game_problem: None,
            engine: Status::Missing,
            way: if update::on() { What::Get } else { What::Build },
            tools: None,
            checking: false,
            step: Step::Welcome,
            page: Page::Play,
            work: None,
            failed: None,
            note: None,
            free: pc::free(),
            running: Vec::new(),
            ending: false,
            looked: Instant::now(),
            backups: Vec::new(),
            other_ports: Vec::new(),
            saved: None,
            name: String::new(),
            extra: String::new(),
            deleted: None,
            before_reset: None,
            cache_size: None,
            cache_pick: None,
            cache_note: None,
            update: None,
            update_problem: None,
            tx,
            rx,
            mark,
            picture: Some(Picture::new(ctx)),
            #[cfg(debug_assertions)]
            shots: shots::Shots::asked(),
            dirs,
        };
        i18n::set(app.own.get("lang"));
        engine::recover(&app.dirs);
        app.running = win::running("larp.exe");
        if app.running.is_empty()
            && let Err(e) = saves::recover(&app.dirs)
        {
            app.note = Some(Err(e));
        }
        // Other ports' saves, looked for once: it can take seconds on a big disk.
        let (tx, repaint, dirs) = (app.tx.clone(), ctx.clone(), app.dirs.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Event::Ports(saves::other_ports(&dirs)));
            repaint.request_repaint();
        });
        app.refresh();
        app.extra = app.own.get("extra").unwrap_or_default().to_owned();
        app.check(ctx);
        if after_game && app.own.get("last_error").is_some_and(|e| !e.is_empty()) {
            app.note = app.own.get("last_error").map(|e| Err(e.to_owned()));
            app.set("last_error", "");
        }
        app
    }

    /// Reads again what is on the disk.
    fn refresh(&mut self) {
        self.own.reload();
        self.larp.reload();
        self.engine = engine::status(&self.dirs);
        self.game_problem = match self.own.get("game") {
            Some(game) => pc::game_problem(game.as_ref()),
            None => Some(String::new()),
        };
        self.step = next_step(&self.own.text, self.game_problem.is_none(), self.engine);
        if self.step == Step::Ready && !self.own.is("ready", "1") {
            self.set("ready", "1");
        }
        self.backups = saves::all(&self.dirs);
        self.saved = saves::now(&self.dirs);
    }

    /// Asks for the tools, and on NVIDIA for the shader heap, in the background.
    fn check(&mut self, ctx: &Context) {
        if self.checking {
            return;
        }
        self.checking = true;
        let (tx, ctx, dirs, nvidia) = (self.tx.clone(), ctx.clone(), self.dirs.clone(), nvidia::has(&self.pc));
        std::thread::spawn(move || {
            if nvidia {
                let _ = tx.send(Event::Heap(nvidia::heap(&dirs), None));
            }
            let _ = tx.send(Event::Checked(engine::tools()));
            ctx.request_repaint();
        });
    }

    /// Sets NVIDIA's shader heap (`None`: back to the driver's own), from an administrator prompt Windows asks for.
    /// Marked as a check, so that larp.exe running for it is not taken for the game.
    fn change_heap(&mut self, mb: Option<u32>, ctx: &Context) {
        if self.checking {
            return;
        }
        self.checking = true;
        let (tx, ctx, dirs) = (self.tx.clone(), ctx.clone(), self.dirs.clone());
        std::thread::spawn(move || {
            let said = nvidia::change(&dirs, mb);
            let _ = tx.send(Event::Heap(nvidia::heap(&dirs), Some(said)));
            ctx.request_repaint();
        });
    }

    fn set(&mut self, key: &str, value: &str) {
        if let Err(e) = self.own.set(key, value) {
            self.note = Some(Err(e.to_string()));
        }
    }

    /// A setting of the launcher that is a step done.
    fn done(&mut self, key: &str) {
        self.set(key, "1");
        self.refresh();
    }

    fn pick(&self, what: For, ctx: &Context) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        let zip = t("Zip file");
        let (title, filter, name, save) = match &what {
            For::Game => (t("Pick game_scarlett_master.exe"), "game_scarlett_master.exe".into(), String::new(), false),
            For::Source => (t("Pick Cargo.toml in the copy of larp"), "Cargo.toml".into(), String::new(), false),
            For::Import => (t("Pick a zip of saves"), format!("{zip}|*.zip"), String::new(), false),
            For::Port => (t("Pick the other port's folder"), String::new(), String::new(), false),
            For::Export(b) => {
                (t("Save the backup as a zip"), format!("{zip}|*.zip"), format!("gellhorn-{}.zip", b.stamp), true)
            }
            For::Cache => (t("Pick a folder for the shader cache"), String::new(), String::new(), false),
            For::Settings => (t("Pick a settings file"), format!("{}|*.ini;*.txt", t("Settings")), String::new(), false),
        };
        let filter = if filter.contains('|') { filter } else { format!("{filter}|{filter}") };
        std::thread::spawn(move || {
            let path = match what {
                For::Cache | For::Port => win::pick_folder(&title),
                _ => win::pick(&title, &filter, &name, save),
            };
            if let Some(path) = path {
                let _ = tx.send(Event::Picked(what, path));
                ctx.request_repaint();
            }
        });
    }

    /// `folder`: a copy of the source that the player has, or where the cache goes.
    fn start(&mut self, what: What, folder: Option<PathBuf>, ctx: &Context) {
        if self.work.is_some() {
            return;
        }
        self.failed = None;
        self.note = None;
        self.cache_pick = None;
        self.cache_note = None;
        let (dirs, repaint) = (self.dirs.clone(), ctx.clone());
        let tools = self.tools.clone();
        let work = work::start(
            move || repaint.request_repaint_after(Duration::from_millis(100)),
            move |job| match what {
                What::Get => engine::fetch(&dirs, job),
                What::Build => {
                    let path = |i: usize| tools.as_ref().and_then(|t| t[i].path.clone());
                    let (Some(git), Some(cargo)) = (path(0), path(1)) else {
                        return Err(t("Install the missing tools first."));
                    };
                    engine::build(&dirs, &git, &cargo, folder.as_deref(), job)
                }
                What::Move => match &folder {
                    Some(to) => cache::move_to(&dirs, to, job, saves::busy),
                    None => Ok(()),
                },
            },
        );
        self.work = Some((what, work));
    }

    /// What happened outside the window since the last frame.
    fn poll(&mut self, ctx: &Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Checked(tools) => {
                    self.tools = Some(tools);
                    self.checking = false;
                    self.refresh();
                }
                Event::Picked(For::Game, path) => match pc::game_problem(&path) {
                    None => {
                        self.set("game", &path.to_string_lossy());
                        self.note = None;
                        self.refresh();
                        self.check(ctx);
                    }
                    Some(problem) => self.note = Some(Err(problem)),
                },
                Event::Picked(For::Source, path) => {
                    self.start(What::Build, path.parent().map(PathBuf::from), ctx);
                }
                Event::Picked(For::Import, path) => {
                    let done = saves::import(&self.dirs, &path);
                    self.say(done.map(|_| t("Imported. Press Restore to use it.")));
                }
                Event::Picked(For::Port, path) => {
                    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    self.bring_in(&path, &name);
                }
                Event::Picked(For::Export(backup), path) => {
                    self.say(saves::export(&backup, &path).map(|()| t("The zip is made.")));
                }
                Event::Picked(For::Cache, path) => self.look_at(path),
                Event::Picked(For::Settings, path) => self.import_settings(&path),
                Event::Ports(found) => self.other_ports = found,
                Event::Measured(path, bytes) => {
                    if let Some((dir, size)) = &mut self.cache_size
                        && *dir == path
                    {
                        *size = Some(bytes);
                    }
                }
                Event::Heap(heap, said) => {
                    self.heap = heap;
                    if let Some(said) = said {
                        self.checking = false;
                        self.note = Some(said);
                    }
                }
            }
        }
        match self.updates.try_recv() {
            Ok(Ok(update)) => self.update = Some(update),
            Ok(Err(problem)) => self.update_problem = Some(problem),
            Err(_) => {}
        }
        if let Some((what, work)) = &self.work
            && let Some(end) = work.state().ended
        {
            let (what, stopped, title) = (*what, work.stopped(), work.state().title);
            self.work = None;
            match end {
                // The cache's word is said under it.
                _ if what == What::Move => {
                    self.cache_size = None;
                    let done = if title == "Copy the shader cache" {
                        t("The cache is copied and in use. The old folder stays as it was.")
                    } else {
                        t("The cache is moved.")
                    };
                    if !stopped {
                        self.cache_note = Some(end.map(|()| done));
                    }
                    self.refresh();
                }
                Ok(()) => {
                    self.refresh();
                    self.check(ctx);
                }
                Err(_) if stopped => self.refresh(),
                Err(e) => {
                    self.failed = Some(e);
                    self.refresh();
                }
            }
        }
        // A settings file dropped on the window.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        for path in dropped.iter().filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ini"))) {
            self.import_settings(path);
        }
        // The memory and the running game, now and then.
        if self.looked.elapsed() > Duration::from_secs(2) {
            self.looked = Instant::now();
            self.free = pc::free();
            if self.work.is_none() && !self.checking {
                let before = std::mem::replace(&mut self.running, win::running("larp.exe"));
                if self.running.is_empty() && !before.is_empty() {
                    // The game has made more of it.
                    self.cache_size = None;
                    self.refresh();
                    self.check(ctx);
                }
            }
            self.ending &= self.game_runs();
        }
        // Nothing is drawn behind the game, or in a window that nobody looks at.
        if ctx.input(|i| i.focused) {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    /// Another port's saves in place of these, in one step: what is here now is kept as a backup first.
    fn bring_in(&mut self, dir: &Path, name: &str) {
        let done = saves::import_folder(&self.dirs, dir, name).and_then(|backup| saves::restore(&self.dirs, &backup));
        self.say(done.map(|()| t("Your saves are in. What was here before is kept as a backup.")));
    }

    fn say(&mut self, what: Result<String, String>) {
        self.note = Some(what);
        self.refresh();
    }

    /// The game runs, or something of ours that uses the engine.
    fn busy(&self) -> bool {
        self.work.is_some() || self.checking || self.game_runs()
    }

    fn game_runs(&self) -> bool {
        !self.running.is_empty()
    }

    fn play(&mut self, ctx: &Context) {
        match play::start_waiting(&self.dirs) {
            Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
            Err(e) => self.note = Some(Err(e)),
        }
    }

    // --- The bar and the picture ------------------------------------------------------------------------------------

    fn bar(&mut self, ui: &mut Ui) {
        let frame = egui::Frame::new().fill(look::DEEP).inner_margin(egui::Margin::symmetric(0, 8));
        egui::Panel::top("bar").frame(frame).show_separator_line(false).show(ui, |ui| {
            look::shell(ui, |ui| {
                ui.horizontal_top(|ui| {
                    look::mark(ui, &self.mark, 32.0);
                    ui.add_space(8.0);
                    let size = egui::vec2(ui.available_width() - 72.0, 32.0);
                    let layout = Layout::left_to_right(Align::Center).with_main_wrap(true);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(22.0, 0.0);
                        if self.step < Step::Ready { self.steps(ui) } else { self.tabs(ui) }
                    });
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        for (lang, name, means) in [("pt", "PT", "Português"), ("en", "EN", "English")] {
                            if look::tab(ui, i18n::portuguese() == (lang == "pt"), name, means, false) {
                                i18n::set(Some(lang));
                                self.set("lang", lang);
                            }
                        }
                    });
                });
            });
        });
    }

    fn tabs(&mut self, ui: &mut Ui) {
        for (page, name) in PAGES {
            let new = page == Page::Updates && self.update.is_some();
            let name = t(name);
            let means = if new { format!("{name}, {}", t("something new")) } else { name.clone() };
            if look::tab(ui, self.page == page, &name, &means, new) && self.page != page {
                self.page = page;
                self.note = None;
                self.cache_note = None;
            }
        }
    }

    fn steps(&self, ui: &mut Ui) {
        if self.step == Step::Welcome {
            return look::step(ui, "Port Gellhorn", false, false, "Port Gellhorn");
        }
        for (step, name) in STEPS {
            let state = match step {
                s if s < self.step => t("done"),
                s if s == self.step => t("now"),
                _ => t("later"),
            };
            let name = t(name);
            look::step(ui, &name, step < self.step, step == self.step, &format!("{name}: {state}"));
        }
    }

    /// The picture of the page. While it gets ready, the sun goes down step by step and the lamps go on.
    fn view(&self) -> View {
        let view = |across, up, lamps, shore| View { across, up, lamps, shore };
        if self.step < Step::Ready {
            let done = (self.step as usize).saturating_sub(1);
            return view(0.78, 1.7 - 0.24 * done as f32, Some(done), Shore::Palms);
        }
        match self.page {
            Page::Play => view(0.78, if self.game_runs() { -1.2 } else { 0.26 }, Some(LAMPS), Shore::Palms),
            Page::Video => view(0.76, 0.9, None, Shore::Poles),
            Page::Controls => view(0.80, 0.5, None, Shore::Cranes),
            Page::Saves => view(0.80, 0.1, Some(LAMPS), Shore::Palms),
            Page::Logs => view(0.74, -0.35, None, Shore::Poles),
            Page::Updates => view(0.78, 1.3, None, Shore::Cranes),
        }
    }

    /// The picture with the title of the page, a line under it, and what can be done.
    fn hero(&mut self, ui: &mut Ui, title: &str, lede: &str, add: impl FnOnce(&mut App, &mut Ui)) {
        let Some(mut picture) = self.picture.take() else { return };
        let tall = self.step < Step::Ready || self.page == Page::Play || self.work.is_some();
        look::hero(ui, &mut picture, self.view(), tall, (title, lede), |ui| add(self, ui));
        self.picture = Some(picture);
    }

    fn note(&self, ui: &mut Ui) {
        tell(ui, self.note.as_ref());
    }

    /// What went wrong with the last job, and the note, on the pages that have no other place for them.
    fn said(&mut self, ui: &mut Ui) {
        if let Some(failed) = self.failed.clone() {
            section(ui, &t("That did not work."), |ui| {
                look::announce(&ui.add(egui::Label::new(mono(failed)).wrap()));
                ui.label(prose(t("Try it once more: what is done stays done.")));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let log = engine::log(&self.dirs);
                    if log.is_file() && look::button(ui, true, t("Open the whole log")).clicked() {
                        win::open(log);
                    }
                    self.report_button(ui);
                });
            });
        }
        if self.note.is_some() {
            section(ui, "", |ui| self.note(ui));
        }
    }

    // --- A running job ----------------------------------------------------------------------------------------------

    /// The job that runs, if one does. True while one runs.
    fn job(&mut self, ui: &mut Ui) -> bool {
        let Some((what, work)) = &self.work else { return false };
        let (what, state) = (*what, work.state());
        let about = t(match state.title {
            "Build" => l("The engine is made from its source code. The processor is busy with it for a while."),
            "Move the shader cache" => l("Each file is copied to the other disk. Only then is the old cache deleted."),
            "Copy the shader cache" => l("Each file is copied. The old folder stays as it is."),
            _ => l("This is done once."),
        });
        self.hero(ui, &t(state.title), &about, |app, ui| {
            if look::button(ui, true, t("Stop")).clicked()
                && let Some((_, work)) = &app.work
            {
                work.stop();
            }
        });
        section(ui, "", |ui| {
            look::meter(ui, (state.total > 0).then(|| state.done as f32 / state.total as f32));
            look::line(ui, muted(tf("{} so far", &[&span(state.seconds())])), |ui| {
                if state.total > 0 {
                    let bytes = state.title.starts_with("Get ") || what == What::Move;
                    let size = |n: u64| if bytes { format!("{} MB", n >> 20) } else { num(n) };
                    ui.label(mono(tf("{} of {}", &[&size(state.done), &size(state.total)])));
                }
                if let Some(left) = state.left() {
                    ui.label(muted(tf("about {} left", &[&span(left)])));
                }
            });
            if !state.line.is_empty() {
                ui.add(egui::Label::new(mono(&state.line)).truncate());
                ui.add_space(8.0);
            }
            ui.label(muted(match what {
                What::Get => t("If you close this, the download starts over next time."),
                What::Build => t("You can close this. What is done stays done."),
                What::Move => t("If you close this or stop it, the cache stays where it was."),
            }));
        });
        true
    }

    fn report_button(&mut self, ui: &mut Ui) {
        if look::button(ui, true, t("Make a report")).clicked() {
            let made = report::make(&self.dirs, &self.own, &self.pc);
            if let Ok(path) = &made {
                win::open(format!("/select,{}", path.display()));
            }
            self.note = Some(made.map(|_| t("The report is made. Look into it before you send it to anyone.")));
        }
    }

    // --- Getting ready ----------------------------------------------------------------------------------------------

    fn ready(&mut self, ui: &mut Ui) {
        if self.job(ui) {
            return;
        }
        match self.step {
            Step::Welcome => self.welcome(ui),
            Step::Pc => self.your_pc(ui),
            Step::Game => self.game(ui),
            Step::Engine => self.get_engine(ui),
            Step::FirstPlay => self.first_play(ui),
            Step::Ready => {}
        }
    }

    fn welcome(&mut self, ui: &mut Ui) {
        let lede = t(
            "This gets your PC ready to run your own copy of the game, then starts it. The first time takes a while, most of it waiting.",
        );
        self.hero(ui, &t("Greetings from Port Gellhorn"), &lede, |app, ui| {
            if look::primary(ui, true, t("Start")).clicked() {
                app.done("welcome");
            }
        });
        section(ui, &t("Before you start"), |ui| {
            for text in [
                l(
                    "There are no game files here, and nothing here gets them for you. You show it the folder you have. It only reads that folder.",
                ),
                l(
                    "The engine, the program that runs the game, is free software with public source code. Every download is checked before it is used.",
                ),
                l("Nothing is sent anywhere. There is no account and nobody counts anything."),
                l("You can close this at any time. It goes on where it stopped."),
            ] {
                ui.label(prose(t(text)));
                ui.add_space(8.0);
                look::hairline(ui);
                ui.add_space(8.0);
            }
        });
        section(ui, &t("What it keeps"), |ui| {
            for (name, path) in [
                (l("Saves and the game's settings"), self.dirs.larp()),
                (l("Shader cache"), self.dirs.cache(&self.own.text)),
                (l("Logs and the launcher's settings"), self.dirs.revictory()),
                (l("The engine and backups"), self.dirs.own()),
            ] {
                row(ui, soft(t(name)), |ui| {
                    ui.add(egui::Label::new(mono(short(&path))).truncate());
                });
            }
        });
    }

    fn your_pc(&mut self, ui: &mut Ui) {
        let lede = t("What the game needs, and what is here. This changes nothing.");
        self.hero(ui, &t("Your PC"), &lede, |app, ui| {
            if look::primary(ui, app.pc.able(), t("Continue")).clicked() {
                app.done("pc");
            }
            if look::button(ui, true, t("Check again")).clicked() {
                app.pc = pc::look(&app.dirs);
            }
        });
        section(ui, "", |ui| {
            for r in self.pc.rows() {
                let means = match r.state {
                    State::Good => t("good"),
                    State::Doubt => t("may not be enough"),
                    State::Bad => t("stops the game"),
                };
                look::line(ui, soft(t(r.name)), |ui| {
                    look::sign(ui, r.state, &means);
                    ui.add(egui::Label::new(mono(&r.value)).truncate());
                });
                if !r.note.is_empty() {
                    ui.label(muted(r.note));
                    ui.add_space(8.0);
                }
                look::hairline(ui);
            }
            ui.add_space(16.0);
            if look::quiet(ui, true, t("Open Windows' settings")).clicked() {
                win::open("ms-settings:about");
            }
        });
    }

    fn game(&mut self, ui: &mut Ui) {
        let lede = t(
            "Show where your copy is: the file game_scarlett_master.exe in its folder. It must be version 1.0.2.1. Nothing in that folder is changed.",
        );
        self.hero(ui, &t("Your game"), &lede, |app, ui| {
            if look::primary(ui, true, t("Pick the file")).clicked() {
                app.pick(For::Game, ui.ctx());
            }
        });
        section(ui, "", |ui| {
            if let (Some(game), Some(problem)) = (self.own.get("game"), &self.game_problem) {
                ui.add(egui::Label::new(mono(short(game.as_ref()))).truncate());
                ui.label(fault(problem));
                ui.add_space(8.0);
            }
            self.note(ui);
        });
    }

    /// The tools for making the engine here are all there.
    fn can_make(&self) -> bool {
        self.tools.as_ref().is_some_and(|all| all.iter().all(|t| t.path.is_some()))
    }

    /// The switch between the two ways to get the engine, where there are two.
    fn other_way(&mut self, ui: &mut Ui) {
        let (other, text) = match self.way {
            What::Get => (What::Build, t("Make it on this PC instead")),
            _ => (What::Get, t("Get the ready-made one instead")),
        };
        if update::on() && look::quiet(ui, true, text).clicked() {
            self.way = other;
        }
    }

    fn get_engine(&mut self, ui: &mut Ui) {
        let make = self.way == What::Build;
        let disk = pc::gb(self.pc.disk_free) >= pc::needed_gb(make);
        let older = self.engine == Status::Older;
        let (title, lede) = if make {
            (
                t(if older { l("Make the new engine") } else { l("Make the engine") }),
                t(
                    "The engine is the program that runs the game on Windows. It is made on this PC from source code at one fixed version, with this project's changes. Three free tools are needed for that.",
                ),
            )
        } else {
            (
                t(if older { l("Get the new engine") } else { l("Get the engine") }),
                t(
                    "The engine is the program that runs the game on Windows. It comes ready-made from this project's page.",
                ),
            )
        };
        self.hero(ui, &title, &lede, |app, ui| {
            if look::primary(ui, disk && (!make || app.can_make()), title.clone()).clicked() {
                app.start(app.way, None, ui.ctx());
            }
            if make && !app.can_make() && look::button(ui, !app.checking, t("Check again")).clicked() {
                app.check(ui.ctx());
            }
        });
        if !disk {
            let (has, needs) = (tenth(pc::gb(self.pc.disk_free)), format!("{:.0}", pc::needed_gb(make)));
            let text = tf("Only {} GB are free on this disk. {} GB are needed.", &[&has, &needs]);
            section(ui, "", |ui| {
                ui.label(fault(text));
            });
        }
        self.said(ui);
        if make {
            self.tools(ui);
        }
        section(ui, &t("What happens"), |ui| {
            ui.label(prose(if make {
                t("It downloads the source code from github.com, code libraries from crates.io, one Microsoft package from nuget.org, AMD's FSR files from github.com and, if it is missing, the right version of Rust from rust-lang.org. Every download that is not source code is checked against a fixed hash and its maker's signature. Then it builds. A smaller processor needs longer.")
            } else {
                t("It downloads one zip from github.com and one Microsoft package from nuget.org. The list of what is in the zip carries the owner's signature, and every file must be exactly as listed. Anything else is deleted.")
            }));
            ui.add_space(8.0);
            if make && self.can_make() {
                ui.label(muted(t(
                    "For when the source code is no longer online. The copy must hold the same fixed version.",
                )));
                if look::quiet(ui, disk, t("Use a copy of the source on this PC")).clicked() {
                    self.pick(For::Source, ui.ctx());
                }
            }
            self.other_way(ui);
        });
    }

    fn tools(&mut self, ui: &mut Ui) {
        section(ui, &t("Tools"), |ui| {
            let Some(tools) = self.tools.clone() else {
                ui.label(muted(t("Looking for the tools…")));
                return;
            };
            for tool in &tools {
                look::line(ui, soft(tool.name), |ui| match &tool.path {
                    Some(_) => {
                        look::sign(ui, State::Good, &t("good"));
                        ui.label(mono(t("there")));
                    }
                    None => {
                        if look::of(look::button(ui, true, t("Install")), tool.name).clicked()
                            && let Err(e) = engine::install_tool(tool)
                        {
                            self.note = Some(Err(e.to_string()));
                        }
                        ui.label(muted(t(tool.what)));
                    }
                });
                if tool.path.is_none() {
                    ui.add(egui::Label::new(mono(tool.winget)).wrap());
                }
                look::hairline(ui);
            }
            if !self.can_make() {
                ui.label(prose(t("Install opens a window with Microsoft's own installer (winget) and the line above. It asks you before it changes anything. It takes 5 to 30 minutes, depending on your connection.")));
            }
        });
    }

    fn first_play(&mut self, ui: &mut Ui) {
        let lede = t("The first start is slow, and that is normal. Wait at the game's menu until it moves on.");
        self.hero(ui, &t("Play for the first time"), &lede, |app, ui| app.play_button(ui));
        self.said(ui);
        self.last_run(ui);
        section(ui, &t("Good to know"), |ui| {
            ui.label(prose(t("On the first start the engine prepares, at the menu, everything the card needs to draw the game. It keeps what it made, so later starts are quicker.")));
            ui.add_space(8.0);
            ui.label(prose(t(
                "This window closes while you play, as the game needs the memory. When the game ends it comes back.",
            )));
            ui.add_space(8.0);
            self.memory(ui);
            self.shader_heap(ui);
        });
        // Before the long first start, so that it is made where it stays.
        self.cache_section(ui);
    }

    // --- Play -------------------------------------------------------------------------------------------------------

    /// Play, or the end of the game that runs.
    fn play_button(&mut self, ui: &mut Ui) {
        if !self.game_runs() {
            if look::primary(ui, !self.busy(), t("Play")).clicked() {
                self.play(ui.ctx());
            }
        } else if !self.ending {
            if look::button(ui, true, t("End the game")).clicked() {
                self.ending = true;
            }
        } else {
            if look::primary(ui, true, t("Keep playing")).clicked() {
                self.ending = false;
            }
            if look::button(ui, true, t("End the game now")).clicked() {
                self.ending = false;
                if !self.running.iter().all(|id| win::end(*id)) {
                    self.note = Some(Err(t("Windows did not let it be ended.")));
                }
            }
        }
    }

    fn play_page(&mut self, ui: &mut Ui) {
        if self.job(ui) {
            return;
        }
        let progress = match self.saved {
            Some((_, when)) => tf("Your progress was saved {} ago.", &[&ago(when)]),
            None => t("There is no save yet. The game makes one as you play."),
        };
        let (title, lede) = match () {
            () if self.game_runs() && self.ending => (t("End the game?"), t("What was not saved in the game is lost.")),
            () if self.game_runs() => {
                let ago = self.running.iter().filter_map(|id| win::age(*id)).max().unwrap_or(0);
                (t("The game is running"), tf("larp.exe has been running for {}.", &[&span(ago)]))
            }
            () if self.checking => (t("Checking…"), progress),
            () => (t("Ready to play"), progress),
        };
        self.hero(ui, &title, &lede, |app, ui| app.play_button(ui));
        self.said(ui);
        self.last_run(ui);
        section(ui, &t("How it starts"), |ui| {
            self.own_row(ui, l("Intro movie"), "skip_intro", "0", &[("0", l("show")), ("1", l("skip"))]);
            row(ui, soft(t("Picture")), |ui| {
                ui.label(mono(self.picture_in_words()));
            });
        });
        section(ui, &t("Your PC"), |ui| {
            let tested = if self.pc.measured() { t("tested on this card") } else { t("nobody tested this card") };
            let profile = t(settings::profile(&self.own.text, &self.pc).name);
            row(ui, soft(t("Settings")), |ui| {
                ui.label(mono(format!("{profile}, {tested}")));
            });
            self.memory(ui);
            self.shader_heap(ui);
        });
    }

    /// NVIDIA's shader heap for larp.exe, and the way to make it big enough.
    fn shader_heap(&mut self, ui: &mut Ui) {
        let Some(heap) = self.heap else { return };
        let enough = heap.mb >= nvidia::ENOUGH_MB;
        row(ui, soft(t("Shader heap")), |ui| {
            let (sign, means) = if enough { (State::Good, t("good")) } else { (State::Bad, t("can lose the card")) };
            look::sign(ui, sign, &means);
            ui.label(mono(tf("{} MiB", &[&heap.mb.to_string()])));
        });
        let ctx = ui.ctx().clone();
        if !enough {
            ui.label(muted(t(
                "NVIDIA's driver keeps the game's compiled shaders in 512 MiB, and they do not fit: after some minutes of play the card is lost (0x887A0005). larp.exe can set more for itself only. Windows asks you first.",
            )));
            let mb = nvidia::advised(&self.pc);
            if look::button(ui, !self.busy(), tf("Set it to {} MiB", &[&mb.to_string()])).clicked() {
                self.change_heap(Some(mb), &ctx);
            }
        } else if heap.ours && look::quiet(ui, !self.busy(), t("Back to the driver's own")).clicked() {
            self.change_heap(None, &ctx);
        }
    }

    fn picture_in_words(&self) -> String {
        let screen = if self.own.is("full_screen", "1") { t("full screen") } else { t("window") };
        let fsr = self.larp.get("upscaler").or_else(|| settings::shared_default("upscaler")) == Some("fsr");
        let upscaler = match settings::upscaler(&self.larp.text) {
            "off" => t("the game's own upscaler"),
            _ if fsr => format!("FSR {}", if self.own.is("fsr_version", "4") { "4" } else { "3.1" }),
            other => other.to_owned(),
        };
        let generation = self.larp.get("frame_generation").or_else(|| settings::shared_default("frame_generation"));
        let made = match generation {
            None | Some("off") => t("frame generation off"),
            _ => t("frame generation on"),
        };
        let rays = if settings::ray_tracing(&self.own.text) { t("ray tracing on") } else { t("ray tracing off") };
        let size = match settings::console(&self.own.text) {
            "series-s" => settings::size(&self.own.text, &self.pc),
            _ => "3840x2160",
        };
        format!("{screen} {size}, {upscaler}, {made}, {rays}")
    }

    fn memory(&self, ui: &mut Ui) {
        let enough = self.free.gb >= pc::FREE_RAM_GB;
        row(ui, soft(t("Free memory")), |ui| {
            let (sign, means) = if enough { (State::Good, t("good")) } else { (State::Doubt, t("may not be enough")) };
            look::sign(ui, sign, &means);
            let (has, uses) = (tenth(self.free.gb), tenth(pc::FREE_RAM_GB));
            ui.label(mono(tf("{} GB, the game uses {}", &[&has, &uses])));
        });
        if !enough && !self.free.biggest.is_empty() {
            let list: Vec<String> = self
                .free
                .biggest
                .iter()
                .map(|(n, b)| format!("{} {} GB", n.trim_end_matches(".exe"), tenth(pc::gb(*b))))
                .collect();
            ui.label(muted(tf("Closing programs helps. The biggest now: {}.", &[&list.join(", ")])));
        }
    }

    /// How the last run ended, when that was not the normal way.
    fn last_run(&mut self, ui: &mut Ui) {
        let backup = self.own.get("last_backup").filter(|p| !p.is_empty()).map(str::to_owned);
        let code = self.own.get("last_exit").filter(|c| *c != "0x00000000").map(str::to_owned);
        if backup.is_none() && code.is_none() {
            return;
        }
        section(ui, &t("The last run"), |ui| {
            if let Some(problem) = backup {
                ui.label(fault(tf("The saves were not backed up: {}", &[&problem])));
            }
            let Some(code) = code else { return };
            ui.label(prose(tf("The last run ended with {}. {}", &[&code, &t(play::meaning(&code))])));
            // What the launcher changed by itself (`settings::after_lost_card`).
            let change = match self.own.get("last_change") {
                Some("rt_hold") => l("It happened as the world showed, so ray tracing now waits there a little longer: the light is wrong for the first ten seconds. There is nothing to do: just play again."),
                Some("ray_tracing") => l("It happened again as the world showed, so ray tracing is off now: rooms look too bright and pink, but the game goes on. Video turns it back on."),
                Some("steady") if self.own.is("steady", "1") => l("So the engine now copies and resets on the threads that draw, not on workers of their own, and keeps fewer texture levels: steadier, a little slower. There is nothing to do: just play again."),
                Some("steady") if self.own.is("steady", "2") => l("It happened again, so the engine now also keeps what the card's driver says when it loses the card: about 3 ms slower a frame. A report helps us find the cause."),
                _ => "",
            };
            if !change.is_empty() {
                ui.label(prose(t(change)));
            }
            ui.horizontal_wrapped(|ui| {
                self.report_button(ui);
                if self.own.get("steady").is_some_and(|s| s != "0") && look::quiet(ui, true, t("Back to the fast way")).clicked() {
                    self.set("steady", "0");
                    self.set("last_change", "");
                }
                if look::quiet(ui, true, t("Hide this")).clicked() {
                    self.set("last_exit", "0x00000000");
                }
            });
        });
    }

    // --- Video ------------------------------------------------------------------------------------------------------

    fn video_page(&mut self, ui: &mut Ui) {
        let locked = self.game_runs();
        let lede = if locked {
            t("The game is running. Change these in its own menu (F10), or close it first.")
        } else {
            String::new()
        };
        self.hero(ui, &t("Video"), &lede, |app, ui| {
            if look::button(ui, !locked, t("Use the recommended settings")).clicked() {
                app.reset();
            }
            if app.before_reset.is_some() && look::button(ui, !locked, t("Undo")).clicked() {
                app.undo_reset();
            }
        });
        self.said(ui);
        ui.add_enabled_ui(!locked, |ui| {
            section(ui, &t("Quality"), |ui| {
                let auto = tf("For this PC: {}", &[&t(settings::auto(&self.pc).name)]);
                let mut all = vec![("auto", auto.as_str())];
                all.extend(settings::PROFILES.iter().map(|p| (p.key, p.name)));
                let now = self.own.get("profile").filter(|k| all.iter().any(|(key, _)| key == k)).unwrap_or("auto");
                if let Some(v) = setting(ui, l("Profile"), now, false, &all) {
                    self.set("profile", v);
                    let profile = settings::profile(&self.own.text, &self.pc);
                    self.change_larp(|text| settings::with_profile(text, profile));
                }
                let texture = [
                    ("full", l("Full")),
                    ("1 level down", l("1 level down")),
                    ("2 levels down", l("2 levels down")),
                    ("3 levels down", l("3 levels down")),
                ];
                self.shared_row(ui, l("Texture detail"), "texture_detail", &texture);
                self.own_row(ui, l("Ray tracing"), "ray_tracing", "on", &[("on", l("On")), ("off", l("Off"))]);
                row(ui, soft(t("Settings file")), |ui| {
                    if look::button(ui, true, t("Import settings…")).clicked() {
                        self.pick(For::Settings, &ui.ctx().clone());
                    }
                });
                ui.label(muted(t("A profile sets the picture's size, texture detail and the world's detail for a kind of PC, from Potato, the least the game can show, up to Ultra. Choosing one sets them all again; F10 changes them while you play.")));
                ui.label(muted(t("Import settings takes the game's settings from another larp settings.ini, a friend's or one of yours, or from one dropped on this window. The size of the picture on the screen and larp's own folders stay the launcher's. Undo puts the ones before back.")));
                ui.label(muted(t("Ray tracing lights rooms by real light that bounces, and the game is made for it: off, its light comes out wrong, rooms too bright and pink and the sky dark purple, though the card keeps about half a gigabyte more free. If an AMD card is lost as the world shows, the launcher first lets ray tracing wait there longer, and turns it off by itself the next time. It changes at the next start.")));
            });
            section(ui, &t("Picture"), |ui| {
                self.own_row(ui, l("Screen"), "full_screen", "0", &[("1", l("Full screen")), ("0", l("Window"))]);
                self.own_row(
                    ui,
                    l("Console the game sees"),
                    "console",
                    "series-s",
                    &[("series-s", "Series S"), ("series-x", "Series X")],
                );
                if settings::console(&self.own.text) == "series-s" {
                    let size = settings::size(&self.own.text, &self.pc);
                    self.own_row(ui, l("Picture size"), "size", size, &settings::SIZES.map(|s| (s, s)));
                }
                ui.label(muted(t("Full screen covers the main monitor. The game keeps the detail of the console it sees. Series S draws 1920x1080 or 2560x1440: 2560x1440 by itself on a monitor that big, from the RX 7600's profile up. Series X draws its own 3840x2160. The size changes at the next start.")));
            });
            section(ui, &t("Frames"), |ui| {
                let all = [("off", l("Off")), ("performance", l("Fast")), ("balanced", l("Middle")), ("quality", l("Sharp"))];
                let now = settings::upscaler(&self.larp.text).to_owned();
                // A profile's size beyond these four shows only while it is chosen.
                let more =
                    [("potato", l("Potato")), ("ultra performance", l("Fastest")), ("ultra quality", l("Sharpest"))];
                let all: Vec<_> = all.into_iter().chain(more.into_iter().filter(|(v, _)| *v == now)).collect();
                if let Some(v) = setting(ui, l("Upscaler"), &now, true, &all) {
                    self.change_larp(|text| settings::with_upscaler(text, v));
                }
                self.own_row(ui, l("FSR version"), "fsr_version", "3", &[("3", "3.1"), ("4", "4")]);
                self.shared_row(ui, l("Frame generation"), "frame_generation", &[("off", l("Off")), ("2x", l("On"))]);
                self.shared_row(ui, l("Frame limit"), "frame_rate", &[("30", "30"), ("40", "40"), ("60", "60")]);
                ui.label(muted(t("The upscaler draws a smaller picture and makes it big, which is faster. Off leaves it to the game's own. Frame generation adds a computed picture between every two drawn ones.")));
                ui.label(muted(t("A limit the PC holds every frame is smoother than a higher one it misses.")));
                ui.label(muted(t("Those with F10 can also be changed in the game, in the menu that F10 opens. The others change at the next start.")));
                look::key(ui, "F11", &t("in the game turns frame generation on and off"));
            });
            section(ui, &t("By hand"), |ui| {
                ui.label(muted(t("Nothing here is needed to play: it is for those who know larp. Its own variables for the next start, as NAME=value apart by spaces, from its environment-variables.md. They win over the profile. Those that F10 keeps, or that set the picture's size, are left out.")));
                ui.horizontal_wrapped(|ui| {
                    ui.set_row_height(48.0);
                    let label = ui.label(soft(t("Variables")));
                    let field = egui::TextEdit::singleline(&mut self.extra).desired_width(420.0).char_limit(600);
                    let field = field.hint_text("LARP_KEPT_MIPS_MB=256").min_size(egui::vec2(0.0, 48.0));
                    look::follow(ui.add(field.align(egui::Align2::LEFT_CENTER))).labelled_by(label.id);
                    let saved = self.own.get("extra").unwrap_or_default();
                    if look::button(ui, self.extra.trim() != saved, t("Save")).clicked() {
                        let typed = self.extra.trim().to_owned();
                        self.set("extra", &typed);
                    }
                });
                let used: Vec<String> = settings::extra(&self.own.text).map(|(n, v)| format!("{n}={v}")).collect();
                let used = if used.is_empty() { t("none") } else { used.join(" ") };
                row(ui, soft(t("In use")), |ui| {
                    ui.label(mono(used));
                });
            });
        });
    }

    /// A setting in the launcher's own file.
    fn own_row(&mut self, ui: &mut Ui, name: &str, key: &str, usual: &str, all: &[(&'static str, &str)]) {
        let now = self.own.get(key).filter(|v| !v.is_empty()).unwrap_or(usual).to_owned();
        if let Some(v) = setting(ui, name, &now, false, all) {
            self.set(key, v);
        }
    }

    /// A setting that the menu in the game (F10) has too, in larp's settings.ini.
    fn shared_row(&mut self, ui: &mut Ui, name: &str, key: &str, all: &[(&'static str, &str)]) {
        let usual = settings::usual(key, settings::profile(&self.own.text, &self.pc)).unwrap_or_default();
        let now = self.larp.get(key).unwrap_or(usual).to_owned();
        if let Some(v) = setting(ui, name, &now, true, all) {
            self.change_larp(|text| settings::ini_with(text, key, v));
        }
    }

    /// settings.ini is written only while no game runs: the game writes it too.
    fn change_larp(&mut self, change: impl FnOnce(&str) -> String) {
        let done = if win::running("larp.exe").is_empty() {
            self.larp.change(change).map_err(|e| e.to_string())
        } else {
            Err(t("Close the game first."))
        };
        if let Err(e) = done {
            self.note = Some(Err(e));
        }
    }

    fn reset(&mut self) {
        self.refresh();
        self.before_reset = Some((self.own.text.clone(), self.larp.text.clone()));
        let mut own = self.own.text.clone();
        let usual = [
            ("full_screen", "0"),
            ("console", "series-s"),
            ("size", ""),
            ("keyboard_mouse", "1"),
            ("fsr_version", "3"),
            ("profile", "auto"),
            ("ray_tracing", "on"),
            ("extra", ""),
        ];
        for (key, usual) in usual {
            own = settings::with(&own, key, usual);
        }
        let profile = settings::profile(&own, &self.pc);
        let larp = settings::with_shared(&self.larp.text, true, settings::console(&own), profile);
        self.write_both(&own, &larp);
        self.extra.clear();
    }

    /// Takes the game's settings from another settings.ini into larp's; Undo puts the one before back.
    fn import_settings(&mut self, path: &Path) {
        if !win::running("larp.exe").is_empty() {
            self.note = Some(Err(t("Close the game first.")));
            return;
        }
        let read = match std::fs::metadata(path) {
            Ok(m) if m.len() > settings::IMPORT_MOST => Err(t("That file is too big for a settings file.")),
            Ok(_) => std::fs::read(path).map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        let file = match read.and_then(|bytes| String::from_utf8(bytes).map_err(|_| t("That file is not text."))) {
            Ok(file) => file,
            Err(e) => {
                self.note = Some(Err(e));
                return;
            }
        };
        self.refresh();
        let profile = settings::profile(&self.own.text, &self.pc);
        let (text, taken, left) =
            settings::import(&self.larp.text, &file, settings::console(&self.own.text), profile);
        if taken.is_empty() {
            self.note = Some(Err(t("Nothing in that file is a setting of the game's.")));
            return;
        }
        self.before_reset = Some((self.own.text.clone(), self.larp.text.clone()));
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut said = tf("{} settings taken from {}.", &[&taken.len().to_string(), &name]);
        if !left.is_empty() {
            said.push(' ');
            said.push_str(&tf("Left out: {}.", &[&left.join(", ")]));
        }
        let done = settings::write(&self.dirs.larp_settings(), &text);
        self.say(done.map(|()| said).map_err(|e| e.to_string()));
    }

    fn undo_reset(&mut self) {
        self.refresh();
        if let Some((own, larp)) = self.before_reset.take() {
            let own = undone(&own, &self.own.text);
            self.write_both(&own, &larp);
            self.extra = settings::get(&own, "extra").unwrap_or_default().to_owned();
        }
    }

    fn write_both(&mut self, own: &str, larp: &str) {
        let done = settings::write(&self.dirs.own_file(), own)
            .and_then(|()| settings::write(&self.dirs.larp_settings(), larp));
        self.say(done.map(|()| t("Done.")).map_err(|e| e.to_string()));
    }

    // --- Controls ---------------------------------------------------------------------------------------------------

    fn controls_page(&mut self, ui: &mut Ui) {
        let lede = t("A gamepad works beside keyboard and mouse. These are the usual keys.");
        self.hero(ui, &t("Controls"), &lede, |_, _| {});
        self.said(ui);
        section(ui, &t("How you play"), |ui| {
            let with = [("1", l("Keyboard and mouse")), ("0", l("Gamepad first"))];
            self.own_row(ui, l("Play with"), "keyboard_mouse", "1", &with);
            ui.label(muted(if self.own.is("keyboard_mouse", "0") {
                t("A gamepad that is used comes first. Keyboard and mouse work again when it rests.")
            } else {
                t("The game's hints show keys. In the driver's seat W is gas, S brakes, Shift and Ctrl lean, and the right and left mouse buttons press LB and RB.")
            }));
            ui.label(muted(t(
                "Left-click in the game to look with the mouse. F10 or Alt+Tab give it back to Windows.",
            )));
            ui.label(muted(t("F10 opens the engine's menu in the game, F11 turns frame generation on and off, F9 shows how fast it runs, and Alt+Enter switches to a window without borders.")));
        });
        section(ui, &t("Keys"), |ui| {
            let width = (ui.available_width() - 2.0 * 16.0) / 3.0;
            let grid = egui::Grid::new("keys").num_columns(3).spacing([16.0, 10.0]);
            grid.min_row_height(22.0).min_col_width(width).max_col_width(width).show(ui, |ui| {
                for name in [l("What it does"), l("Keyboard and mouse"), l("Gamepad")] {
                    ui.label(muted(t(name)));
                }
                ui.end_row();
                for (pad, keys, what) in KEYS {
                    ui.label(strong(t(what)));
                    ui.label(mono(t(keys)));
                    ui.label(soft(t(pad)));
                    ui.end_row();
                }
            });
        });
    }

    // --- Saves ------------------------------------------------------------------------------------------------------

    fn saves_page(&mut self, ui: &mut Ui) {
        let locked = self.busy();
        let now = match &self.saved {
            Some((bytes, when)) => tf("{} KB, saved {} ago", &[&num(bytes.div_ceil(1024)), &ago(*when)]),
            None => t("There is no save yet. The game makes one as you play."),
        };
        self.hero(ui, &t("Saves"), &now, |_, _| {});
        section(ui, &t("New backup"), |ui| {
            if locked {
                ui.label(muted(t("The game is running or something is being prepared. Saves wait until that ends.")));
            }
            ui.horizontal_wrapped(|ui| {
                ui.set_row_height(48.0);
                let label = ui.label(soft(t("Name")));
                let field = egui::TextEdit::singleline(&mut self.name).desired_width(220.0).char_limit(60);
                let field = field.min_size(egui::vec2(0.0, 48.0)).align(egui::Align2::LEFT_CENTER);
                look::follow(ui.add(field)).labelled_by(label.id);
                if look::primary(ui, !locked && self.saved.is_some(), t("Back up now")).clicked() {
                    let name = std::mem::take(&mut self.name);
                    let made = saves::back_up(&self.dirs, Kind::Named, name.trim());
                    self.say(made.map(|_| t("The backup is made and checked.")));
                }
            });
            self.note(ui);
            if let Some(gone) = self.deleted.clone() {
                look::line(ui, strong(t("The backup is deleted.")), |ui| {
                    if look::button(ui, true, t("Undo")).clicked() {
                        let back = saves::bring_back(&self.dirs, &gone);
                        self.deleted = None;
                        self.say(back.map(|()| t("It is back.")));
                    }
                });
            }
        });
        section(ui, &t("From another port"), |ui| {
            ui.label(muted(t("Played on larp or another port? Bring those saves here. What is here now is kept as a backup first, and Undo the last restore puts it back.")));
            ui.add_space(8.0);
            for (dir, when) in self.other_ports.clone() {
                let name = saves::port_name(&dir);
                look::line(ui, strong(tf("{}, saved {} ago", &[&name, &ago(when)])), |ui| {
                    if look::primary(ui, !locked, t("Bring them in")).clicked() {
                        self.bring_in(&dir, &name);
                    }
                });
                // Below the user's folder, which says nothing new and names their account.
                let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
                ui.label(muted(dir.strip_prefix(&home).unwrap_or(&dir).display().to_string()));
                ui.add_space(8.0);
            }
            if look::button(ui, !locked, t("Pick the other port's folder")).clicked() {
                self.pick(For::Port, ui.ctx());
            }
        });
        section(ui, &t("Backups"), |ui| {
            if self.backups.is_empty() {
                ui.label(muted(t("None yet. One is made before and after each play.")));
            }
            for backup in self.backups.clone() {
                self.backup_row(ui, &backup, locked);
                look::hairline(ui);
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(undo) = saves::undo(&self.dirs)
                    && look::button(ui, !locked, t("Undo the last restore")).clicked()
                {
                    let done = saves::restore(&self.dirs, &undo);
                    self.say(done.map(|()| t("The last restore is undone.")));
                }
                if look::button(ui, true, t("Import a zip")).clicked() {
                    self.pick(For::Import, ui.ctx());
                }
                if look::quiet(ui, true, t("Open the folder")).clicked() {
                    let dir = self.dirs.own().join("backups");
                    let _ = std::fs::create_dir_all(&dir);
                    win::open(dir);
                }
            });
            ui.add_space(8.0);
            ui.label(muted(t("A restore first keeps a copy of what is there. The last 20 automatic backups stay, and all others. Zips leave out your own settings.")));
            ui.label(muted(t("Save states as in an emulator are not possible: the game runs directly on Windows, and Windows cannot store and rebuild a running program.")));
        });
    }

    fn backup_row(&mut self, ui: &mut Ui, backup: &Backup, locked: bool) {
        let kind = match backup.kind {
            Kind::Automatic => t("automatic"),
            Kind::Named => t("by hand"),
            Kind::BeforeRestore => t("before a restore"),
            Kind::Imported => t("imported"),
        };
        let name = if backup.name.is_empty() { soft(kind) } else { strong(&backup.name) };
        let size = num(backup.bytes.div_ceil(1024));
        ui.add_space(4.0);
        ui.add(egui::Label::new(name).truncate());
        let when = i18n::date(&backup.stamp);
        look::line(ui, mono(format!("{when}  {size} KB")), |ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            if look::of(look::quiet(ui, !locked, t("Delete")), &when).clicked() {
                match saves::delete(&self.dirs, backup) {
                    Ok(gone) => {
                        self.deleted = Some(gone);
                        self.note = None;
                        self.refresh();
                    }
                    Err(e) => self.note = Some(Err(e)),
                }
            }
            if look::of(look::quiet(ui, true, t("Save as zip")), &when).clicked() {
                self.pick(For::Export(backup.clone()), ui.ctx());
            }
            if look::of(look::quiet(ui, !locked, t("Restore")), &when).clicked() {
                let done = saves::restore(&self.dirs, backup);
                self.say(done.map(|()| t("Restored. What was there before is kept as a backup.")));
            }
        });
    }

    // --- Logs -------------------------------------------------------------------------------------------------------

    fn logs_page(&mut self, ui: &mut Ui) {
        self.hero(ui, &t("Logs"), "", |_, _| {});
        section(ui, &t("Report a problem"), |ui| {
            ui.label(prose(t("Makes one zip that helps to find a fault: your PC's parts, the settings and the end of the newest logs. Names and folders are taken out, and copies of memory are never in it. It stays on your disk until you send it yourself.")));
            ui.add_space(8.0);
            self.report_button(ui);
            self.note(ui);
        });
        self.last_run(ui);
        section(ui, &t("On this PC"), |ui| {
            for log in play::logs(&self.dirs) {
                let name = log.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let when = i18n::date(name.trim_start_matches("gellhorn-").trim_end_matches(".log"));
                row(ui, soft(tf("Play of {}", &[&when])), |ui| {
                    if look::of(look::quiet(ui, true, t("Open")), &when).clicked() {
                        win::open(&log);
                    }
                });
            }
            if engine::log(&self.dirs).is_file() {
                row(ui, soft(t("Engine build")), |ui| {
                    if look::quiet(ui, true, t("Open")).clicked() {
                        win::open(engine::log(&self.dirs));
                    }
                });
            }
            ui.add_space(8.0);
            if look::button(ui, true, t("Open the folder")).clicked() {
                let _ = std::fs::create_dir_all(self.dirs.logs());
                win::open(self.dirs.logs());
            }
            ui.label(muted(t("The last 10 logs of the game stay.")));
        });
    }

    // --- The shader cache -------------------------------------------------------------------------------------------

    /// Where the shader cache is and how big it is, and a way to keep it in another folder.
    fn cache_section(&mut self, ui: &mut Ui) {
        let dir = self.dirs.cache(&self.own.text);
        self.measure(&dir, ui.ctx());
        section(ui, &t("Shader cache"), |ui| {
            row(ui, soft(t("Folder")), |ui| {
                ui.add(egui::Label::new(mono(short(&dir))).truncate());
            });
            row(ui, soft(t("Size")), |ui| {
                ui.label(mono(match self.cache_size.as_ref().and_then(|(_, size)| *size) {
                    Some(bytes) => format!("{} GB", tenth(pc::gb(bytes))),
                    None => t("measuring…"),
                }));
            });
            row(ui, soft(t("Free disk")), |ui| {
                ui.label(mono(format!("{} GB", tenth(pc::gb(win::disk_free(&dir))))));
            });
            ui.add_space(8.0);
            ui.label(prose(t("The engine keeps here the shaders and pipelines it makes on the first start, about 2.5 GB. It can be on another disk, or be a cache that another install of the engine made.")));
            ui.add_space(8.0);
            ui.label(muted(t(
                "AMD's driver keeps a cache of its own, DxcCache, in your AppData folder. It stays where it is.",
            )));
            ui.add_space(8.0);
            let enabled = !self.busy();
            if self.game_runs() {
                ui.label(muted(t("Close the game first.")));
                ui.add_space(8.0);
            }
            match self.cache_pick.clone() {
                Some((to, there)) => self.cache_choice(ui, &to, there, enabled),
                None => {
                    ui.horizontal_wrapped(|ui| {
                        if look::button(ui, enabled, t("Change folder…")).clicked() {
                            self.pick(For::Cache, ui.ctx());
                        }
                        let default = self.dirs.default_cache();
                        if dir != default && look::button(ui, enabled, t("Back to the default folder")).clicked() {
                            self.look_at(default);
                        }
                    });
                }
            }
            ui.add_space(8.0);
            tell(ui, self.cache_note.as_ref());
        });
    }

    /// What to do with the folder that was picked.
    fn cache_choice(&mut self, ui: &mut Ui, to: &Path, there: There, enabled: bool) {
        row(ui, soft(t("New folder")), |ui| {
            ui.add(egui::Label::new(mono(short(to))).truncate());
        });
        ui.label(prose(match there {
            There::Cache => t("A cache is there already. It is used as it is."),
            There::Empty => t("The folder is empty."),
        }));
        let free = pc::gb(win::disk_free(to));
        if free < cache::LOW_GB {
            look::line(ui, soft(t("Free disk")), |ui| {
                look::sign(ui, State::Doubt, &t("may not be enough"));
                ui.label(prose(tf(
                    "Only {} GB are free there. The cache takes about 2.5 GB, and more as you play.",
                    &[&tenth(free)],
                )));
            });
        }
        // A folder that the player chose may be another install's cache too.
        let kept = cache::kept(&self.dirs, &self.own.text);
        if there == There::Empty && kept {
            ui.label(prose(t("A move copies the cache there. The old folder stays as it is, as another install may use it. Delete it yourself when nothing needs it.")));
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            match there {
                There::Cache => {
                    if look::primary(ui, enabled, t("Use the cache that is there")).clicked() {
                        self.use_folder(to, t("The cache there is in use now."));
                    }
                }
                There::Empty => {
                    let name = if kept { t("Copy my cache there") } else { t("Move my cache there") };
                    if look::primary(ui, enabled, name).clicked() {
                        self.start(What::Move, Some(to.to_owned()), ui.ctx());
                    }
                    if look::button(ui, enabled, t("Start empty there")).clicked() {
                        let old = self.dirs.cache(&self.own.text);
                        let done = if cache::holds(&old) {
                            tf(
                                "The cache starts empty there. The old one stays in {} until you delete it.",
                                &[&short(&old)],
                            )
                        } else {
                            t("Done.")
                        };
                        self.use_folder(to, done);
                    }
                }
            }
            if look::button(ui, true, t("Cancel")).clicked() {
                self.cache_pick = None;
            }
        });
    }

    /// Whether the cache may go into the folder that was picked, and what is there.
    fn look_at(&mut self, to: PathBuf) {
        self.cache_note = None;
        self.cache_pick = None;
        match cache::look(&self.dirs, &self.own.text, &to) {
            Ok(there) => self.cache_pick = Some((to, there)),
            Err(e) => self.cache_note = Some(Err(e)),
        }
    }

    /// Makes `to` the cache in use as it is, after a last look at it.
    fn use_folder(&mut self, to: &Path, done: String) {
        let chosen =
            cache::look(&self.dirs, &self.own.text, to).and_then(|_| cache::choose(&self.dirs, &mut self.own, to));
        self.cache_pick = None;
        self.cache_size = None;
        self.cache_note = Some(chosen.map(|()| done));
        self.refresh();
    }

    /// Counts the cache's bytes in the background, once for each folder.
    fn measure(&mut self, dir: &Path, ctx: &Context) {
        if self.cache_size.as_ref().is_some_and(|(measured, _)| measured == dir) {
            return;
        }
        self.cache_size = Some((dir.to_owned(), None));
        let (tx, ctx, dir) = (self.tx.clone(), ctx.clone(), dir.to_owned());
        std::thread::spawn(move || {
            let bytes = cache::size(&dir);
            let _ = tx.send(Event::Measured(dir, bytes));
            ctx.request_repaint();
        });
    }

    // --- Updates ----------------------------------------------------------------------------------------------------

    fn updates_page(&mut self, ui: &mut Ui) {
        if self.job(ui) {
            return;
        }
        self.hero(ui, &t("Updates"), "", |_, _| {});
        self.said(ui);
        section(ui, &t("Launcher"), |ui| {
            row(ui, soft(t("This version")), |ui| {
                ui.label(mono(env!("CARGO_PKG_VERSION")));
            });
            match self.update.clone() {
                Some(new) => {
                    ui.label(strong(tf("Version {} is here and checked.", &[&new.version])));
                    ui.label(prose(&new.notes));
                    ui.add_space(8.0);
                    if look::primary(ui, !self.busy(), t("Restart to update")).clicked() {
                        match update::install(&self.dirs, &new) {
                            Ok(()) => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
                            Err(e) => self.note = Some(Err(e)),
                        }
                    }
                }
                None if !update::on() => {
                    ui.label(muted(t("This build does not look for updates: the owner's key is not in it yet.")));
                }
                None => {
                    ui.label(muted(t(
                        "It looks now and every 6 hours. A new version is taken only when the owner signed it.",
                    )));
                }
            }
            if let Some(problem) = &self.update_problem {
                ui.label(fault(problem));
            }
        });
        section(ui, &t("Engine"), |ui| {
            row(ui, soft(t("In use since")), |ui| {
                ui.label(mono(i18n::date(&engine::said(&self.dirs, "made"))));
            });
            row(ui, soft(t("It was made")), |ui| {
                let package = engine::said(&self.dirs, "from") == "package";
                ui.label(mono(if package { t("by this project") } else { t("on this PC") }));
            });
            // An engine of an older launcher never gets here: the Engine step comes back for it.
            ui.label(muted(t("It has all the changes of this launcher.")));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let make = self.way == What::Build;
                let enabled = !self.busy() && (!make || self.can_make());
                let again = if make { t("Make the engine again") } else { t("Get the engine again") };
                let pressed = look::button(ui, enabled, again);
                if pressed.clicked() {
                    self.start(self.way, None, ui.ctx());
                }
                if engine::has_previous(&self.dirs)
                    && look::button(ui, !self.busy(), t("Go back to the one before")).clicked()
                {
                    let done = engine::go_back(&self.dirs);
                    self.say(done.map(|()| t("Done.")));
                    self.check(ui.ctx());
                }
            });
            self.other_way(ui);
        });
        if self.way == What::Build && !self.can_make() {
            self.tools(ui);
        }
        self.cache_section(ui);
        section(ui, &t("About"), |ui| {
            ui.label(prose(t("The only official download is github.com/luannzin/port-gellhorn/releases. Port Gellhorn never gives you the game. Any site, video or chat that offers it under this name is fake.")));
            ui.add_space(8.0);
            ui.label(prose(t("Free software under the GPL, version 3 or later. The engine is larp by its authors, with AMD's FSR. Typefaces: Instrument Serif, Inter and Geist Mono, under the SIL Open Font License.")));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                for (name, address) in [
                    (l("Open the official page"), "https://github.com/luannzin/port-gellhorn"),
                    (l("Open AMD's drivers"), "https://www.amd.com/en/support"),
                ] {
                    if look::quiet(ui, true, t(name)).on_hover_text(address).clicked() {
                        win::open(address);
                    }
                }
            });
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        #[cfg(debug_assertions)]
        self.take_shots(ui.ctx());
        self.bar(ui);
        egui::CentralPanel::default().frame(egui::Frame::new().fill(look::NIGHT)).show(ui, |ui| {
            let name = PAGES.iter().find(|p| p.0 == self.page).map_or("", |p| p.1);
            let ready = self.step == Step::Ready;
            look::column(ui, if ready { name } else { "ready" }, |ui| {
                match self.page {
                    _ if !ready => self.ready(ui),
                    Page::Play => self.play_page(ui),
                    Page::Video => self.video_page(ui),
                    Page::Controls => self.controls_page(ui),
                    Page::Saves => self.saves_page(ui),
                    Page::Logs => self.logs_page(ui),
                    Page::Updates => self.updates_page(ui),
                }
                look::hairline(ui);
                ui.add_space(8.0);
                ui.label(muted(t(
                    "An unofficial project by fans. Rockstar Games and Take-Two have nothing to do with it.",
                )));
                ui.add_space(24.0);
            });
        });
    }
}

/// The launcher's settings `before` a reset, with the shader cache where it is `now`: it may have moved since, and the
/// folder it left may be gone.
fn undone(before: &str, now: &str) -> String {
    settings::with(before, "cache_dir", get(now, "cache_dir").unwrap_or(""))
}

/// What was done, or why it was not, read out to a screen reader too.
fn tell(ui: &mut Ui, what: Option<&Result<String, String>>) {
    look::announce(&match what {
        Some(Ok(text)) => ui.label(strong(text)),
        Some(Err(text)) => ui.label(fault(text)),
        None => return,
    });
    ui.add_space(8.0);
}

/// How long that is ago, in whole minutes from the first one on.
fn ago(when: SystemTime) -> String {
    span((when.elapsed().unwrap_or_default().as_secs() / 60).max(1) * 60)
}

/// A path with the profile's folder said shorter.
fn short(path: &std::path::Path) -> String {
    match std::env::var_os("LOCALAPPDATA").and_then(|l| path.strip_prefix(l).ok().map(PathBuf::from)) {
        Some(rest) => format!(r"%LOCALAPPDATA%\{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// One line of settings: the name, the choices, and F10 where the menu in the game changes it too.
fn setting(ui: &mut Ui, name: &str, now: &str, live: bool, all: &[(&'static str, &str)]) -> Option<&'static str> {
    let name = t(name);
    let all: Vec<(&'static str, String)> = all.iter().map(|(v, s)| (*v, t(s))).collect();
    let mut picked = None;
    row(ui, soft(&name), |ui| {
        picked = look::choice(ui, &name, now, &all);
        if live {
            ui.add_space(8.0);
            look::key(ui, "F10", &t("also in the game's menu"));
        }
    });
    picked
}

/// The table of larp's docs/controls-and-input.md: gamepad, keyboard and mouse, what it is for.
const KEYS: [(&str, &str, &str); 17] = [
    (l("Left stick"), "W A S D", l("Walk, steer")),
    (l("Right stick"), l("Mouse, I J K L"), l("Camera")),
    ("RT", l("Left mouse button, X"), l("Shoot, gas")),
    ("LT", l("Right mouse button, Z"), l("Aim, brake, reverse")),
    ("A", "Shift, Enter", l("Sprint, confirm")),
    ("X", l("Space"), l("Jump, handbrake")),
    ("B", "R, Backspace", l("Reload, back")),
    ("Y", "F", l("Enter or leave a vehicle")),
    (l("D-pad right"), "E", l("Interact, talk")),
    ("LB", l("Tab, mouse button 4"), l("Weapon wheel")),
    ("RB", l("Q, mouse button 5"), l("Cover")),
    (l("D-pad left and right"), l("Mouse wheel"), l("Change weapon")),
    (l("Press left stick"), "Ctrl", l("Crouch")),
    (l("Press right stick"), l("C, middle button"), l("Look behind")),
    (l("D-pad"), l("1 to 4, arrows"), l("Phone")),
    ("View", "V", l("Camera view")),
    ("Menu", "Esc, P, M", l("Pause, map")),
];

/// Pictures of every page in both languages, for looking at them. Only in debug builds: `--shots FOLDER`.
#[cfg(debug_assertions)]
mod shots {
    use super::*;

    pub struct Shots {
        dir: PathBuf,
        left: Vec<(Page, &'static str)>,
        frame: u32,
    }

    impl Shots {
        pub fn asked() -> Option<Shots> {
            let mut args = std::env::args_os().skip_while(|a| a != "--shots").skip(1);
            let pages = PAGES.iter().rev().flat_map(|(page, _)| [(*page, "pt"), (*page, "en")]).collect();
            Some(Shots { dir: args.next()?.into(), left: pages, frame: 0 })
        }
    }

    impl App {
        pub fn take_shots(&mut self, ctx: &Context) {
            let Some(shots) = &mut self.shots else { return };
            ctx.request_repaint();
            ctx.all_styles_mut(|style| style.animation_time = 0.0);
            let ready = self.step == Step::Ready;
            if !ready {
                shots.left.retain(|(page, _)| *page == Page::Play);
            }
            let Some((page, lang)) = shots.left.last().copied() else {
                return ctx.send_viewport_cmd(ViewportCommand::Close);
            };
            // Background checks and fonts settle first.
            shots.frame += 1;
            if self.checking && shots.frame < 600 {
                shots.frame = shots.frame.min(1);
            }
            self.page = page;
            i18n::set(Some(lang));
            if shots.frame == 20 {
                let name = if ready { format!("{page:?}") } else { format!("{:?}", self.step) };
                let file = shots.dir.join(format!("{name}-{lang}.bmp"));
                std::fs::create_dir_all(&shots.dir).unwrap();
                ctx.request_screenshot(move |image| std::fs::write(file, bmp(&image)).unwrap());
            }
            if shots.frame == 40 {
                shots.left.pop();
                shots.frame = 1;
            }
        }
    }

    fn bmp(image: &egui::ColorImage) -> Vec<u8> {
        let [w, h] = image.size;
        let mut out = b"BM".to_vec();
        for n in
            [54 + (w * h * 4) as u32, 0, 54, 40, w as u32, (h as u32).wrapping_neg(), 1 | 32 << 16, 0, 0, 0, 0, 0, 0]
        {
            out.extend(n.to_le_bytes());
        }
        out.extend(image.pixels.iter().flat_map(|p| [p.b(), p.g(), p.r(), 255]));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_goes_on_where_it_was() {
        let mut own = String::new();
        let step =
            |own: &str, game, engine: bool| next_step(own, game, if engine { Status::Ready } else { Status::Missing });
        assert_eq!(step(&own, false, false), Step::Welcome);
        own.push_str("welcome=1\n");
        assert_eq!(step(&own, false, false), Step::Pc);
        own.push_str("pc=1\n");
        assert_eq!(step(&own, false, false), Step::Game);
        assert_eq!(step(&own, true, false), Step::Engine);
        assert_eq!(step(&own, true, true), Step::FirstPlay);
        own.push_str("played=1\n");
        assert_eq!(step(&own, true, true), Step::Ready);
        // Ready stays ready, unless the game or the engine is gone. One who played ReVIctory here is ready already.
        let ready = "welcome=1\npc=1\nready=1\n";
        assert_eq!(step(ready, true, true), Step::Ready);
        assert_eq!(step(ready, false, true), Step::Game);
        assert_eq!(step(ready, true, false), Step::Engine);
        // An engine of an older launcher is not played with this launcher's settings: the new one comes first.
        assert_eq!(next_step(ready, true, Status::Older), Step::Engine);
    }

    #[test]
    fn undoing_a_reset_leaves_the_shader_cache_where_it_is() {
        let before = "console=series-x\ncache_dir=D:\\old\n";
        assert_eq!(get(&undone(before, "console=series-s\ncache_dir=E:\\new\n"), "cache_dir"), Some(r"E:\new"));
        assert_eq!(get(&undone(before, "console=series-s\n"), "cache_dir"), Some(""));
        assert_eq!(get(&undone(before, ""), "console"), Some("series-x"));
    }
}
