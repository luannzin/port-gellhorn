//! The window: the steps to get ready, then one page each for playing, video, controls, saves, logs and updates.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Align, Context, Layout, Ui, ViewportCommand};

use crate::engine::{self, Status, Tool};
use crate::i18n::{self, l, num, span, t, tenth, tf};
use crate::look::{self, Picture, fault, mono, muted, prose, row, section, soft, strong};
use crate::pc::{self, Pc, State};
use crate::play::{self, Cache};
use crate::saves::{self, Backup, Kind};
use crate::scene::{LAMPS, Shore, View};
use crate::settings::{self, Dirs, File, get};
use crate::update::{self, Update};
use crate::work::{self, Work};
use crate::{report, win};

pub const TITLE: &str = "Port Gellhorn launcher";
/// Measured on the PC of presets\rx7600.txt.
const SHADERS_SECONDS: u64 = 358;
const PIPELINES_A_SECOND: u64 = 83_579 / 858;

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

const SHADERS: &str = l(
    "Shaders are small programs that draw the picture. The game's are made for a console, so each one is translated for Windows.",
);
const WARM: &str =
    l("The card's driver prepares everything the game has used so far. Then it does not stutter while you play.");

/// Getting ready, in order.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Step {
    Welcome,
    Pc,
    Game,
    Engine,
    Shaders,
    FirstPlay,
    Warm,
    Ready,
}

const STEPS: [(Step, &str); LAMPS] = [
    (Step::Pc, l("Your PC")),
    (Step::Game, l("Game")),
    (Step::Engine, l("Engine")),
    (Step::Shaders, l("Shaders")),
    (Step::FirstPlay, l("First play")),
    (Step::Warm, l("Warm up")),
];

/// The first step that is not done. It comes from what is on the disk, so a crash or a power cut loses no step.
fn next_step(own: &str, game: bool, engine: bool, cache: Option<&Cache>) -> Step {
    let said = |key| get(own, key) == Some("1");
    let has = |f: fn(&Cache) -> bool| cache.is_some_and(f);
    let steps = [
        (Step::Welcome, said("welcome")),
        (Step::Pc, said("pc")),
        (Step::Game, game),
        (Step::Engine, engine),
        (Step::Shaders, said("ready") || said("shaders") || has(|c| c.shaders_fresh)),
        (Step::FirstPlay, said("ready") || said("played") || has(|c| c.used_total > 0)),
        (Step::Warm, said("ready") || said("warmed") || has(|c| c.used_total > 0 && c.used_missing == 0)),
    ];
    steps.iter().find(|(_, done)| !done).map_or(Step::Ready, |(step, _)| *step)
}

/// A long job.
#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    /// The engine, ready-made.
    Get,
    /// The engine, from its source code.
    Build,
    Shaders,
    Warm,
}

/// Whether there can be a ready-made engine: it is taken only when the owner signed it. (For pictures of it:
/// `--with-key`, in debug builds.)
fn ready_made() -> bool {
    update::on() || cfg!(debug_assertions) && std::env::args_os().any(|a| a == "--with-key")
}

/// What a file was picked for.
enum For {
    Game,
    Source,
    Import,
    Export(Backup),
}

enum Event {
    Checked([Tool; 3], Option<Cache>),
    Picked(For, PathBuf),
}

pub struct App {
    dirs: Dirs,
    own: File,
    overlay: File,
    pc: Pc,
    game_problem: Option<String>,
    engine: Status,
    /// How the player gets the engine: `Get` or `Build`.
    way: What,
    tools: Option<[Tool; 3]>,
    cache: Option<Cache>,
    checking: bool,
    step: Step,
    page: Page,
    work: Option<(What, Work)>,
    /// What went wrong with the last job.
    failed: Option<String>,
    /// The game has just ended: what it used is prepared as soon as it is known what is missing.
    warm_next: bool,
    /// Said on the page it happened on.
    note: Option<Result<String, String>>,
    free: pc::Free,
    running: Vec<u32>,
    /// The player has pressed End the game and is asked whether they mean it.
    ending: bool,
    looked: Instant,
    backups: Vec<Backup>,
    saved: Option<(u64, SystemTime)>,
    name: String,
    deleted: Option<PathBuf>,
    /// Both settings files as they were before a reset.
    before_reset: Option<(String, String)>,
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
            overlay: File::open(dirs.overlay_file()),
            pc: pc::look(&dirs),
            updates: update::watch(&dirs, move || repaint.request_repaint()),
            game_problem: None,
            engine: Status::Missing,
            way: if ready_made() { What::Get } else { What::Build },
            tools: None,
            cache: None,
            checking: false,
            step: Step::Welcome,
            page: Page::Play,
            work: None,
            failed: None,
            warm_next: after_game,
            note: None,
            free: pc::free(),
            running: Vec::new(),
            ending: false,
            looked: Instant::now(),
            backups: Vec::new(),
            saved: None,
            name: String::new(),
            deleted: None,
            before_reset: None,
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
        app.running = win::running("victory.exe");
        if app.running.is_empty()
            && let Err(e) = saves::recover(&app.dirs)
        {
            app.note = Some(Err(e));
        }
        app.refresh();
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
        self.overlay.reload();
        self.engine = engine::status(&self.dirs);
        self.game_problem = match self.own.get("game") {
            Some(game) => pc::game_problem(game.as_ref()),
            None => Some(String::new()),
        };
        self.step =
            next_step(&self.own.text, self.game_problem.is_none(), self.engine != Status::Missing, self.cache.as_ref());
        if self.step == Step::Ready && !self.own.is("ready", "1") {
            self.set("ready", "1");
        }
        self.backups = saves::all(&self.dirs);
        self.saved = saves::now(&self.dirs);
    }

    /// Asks for the tools and the caches in the background.
    fn check(&mut self, ctx: &Context) {
        if self.checking {
            return;
        }
        self.checking = true;
        let (dirs, own, pc, tx, ctx) =
            (self.dirs.clone(), File::open(self.dirs.own_file()), self.pc.clone(), self.tx.clone(), ctx.clone());
        // A running game is not disturbed for this.
        let ask = self.engine != Status::Missing && self.running.is_empty() && self.game_problem.is_none();
        std::thread::spawn(move || {
            let cache = if ask { play::check(&dirs, &own, &pc) } else { None };
            let _ = tx.send(Event::Checked(engine::tools(), cache));
            ctx.request_repaint();
        });
    }

    fn set(&mut self, key: &str, value: &str) {
        if let Err(e) = self.own.set(key, value) {
            self.note = Some(Err(e.to_string()));
        }
    }

    fn set_overlay(&mut self, key: &str, value: &str) {
        if let Err(e) = self.overlay.set(key, value) {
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
            For::Source => (t("Pick Cargo.toml in the copy of ReVIctory"), "Cargo.toml".into(), String::new(), false),
            For::Import => (t("Pick a zip of saves"), format!("{zip}|*.zip"), String::new(), false),
            For::Export(b) => {
                (t("Save the backup as a zip"), format!("{zip}|*.zip"), format!("gellhorn-{}.zip", b.stamp), true)
            }
        };
        let filter = if filter.contains('|') { filter } else { format!("{filter}|{filter}") };
        std::thread::spawn(move || {
            if let Some(path) = win::pick(&title, &filter, &name, save) {
                let _ = tx.send(Event::Picked(what, path));
                ctx.request_repaint();
            }
        });
    }

    /// `copy`: a copy of the source that the player has.
    fn start(&mut self, what: What, copy: Option<PathBuf>, ctx: &Context) {
        if self.work.is_some() {
            return;
        }
        self.failed = None;
        self.note = None;
        let (dirs, own, pc, repaint) =
            (self.dirs.clone(), File::open(self.dirs.own_file()), self.pc.clone(), ctx.clone());
        let tools = self.tools.clone();
        // Those that this PC used; all that are known when none were.
        let used = self.cache.as_ref().is_some_and(|c| c.used_total > 0);
        let work = work::start(
            move || repaint.request_repaint_after(Duration::from_millis(100)),
            move |job| match what {
                What::Get => engine::fetch(&dirs, job),
                What::Build => {
                    let path = |i: usize| tools.as_ref().and_then(|t| t[i].path.clone());
                    let (Some(git), Some(cargo)) = (path(0), path(1)) else {
                        return Err(t("Install the missing tools first."));
                    };
                    engine::build(&dirs, &git, &cargo, copy.as_deref(), job)
                }
                What::Shaders => play::shaders(&dirs, &own, &pc, job),
                What::Warm => play::warm(&dirs, &own, &pc, used, job),
            },
        );
        self.work = Some((what, work));
    }

    /// What happened outside the window since the last frame.
    fn poll(&mut self, ctx: &Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Checked(tools, cache) => {
                    self.tools = Some(tools);
                    self.checking = false;
                    if cache.is_some() {
                        self.cache = cache;
                    }
                    self.refresh();
                    if self.cache.as_ref().is_some_and(|c| c.shaders_fresh && c.used_missing > 0) && self.warm_next {
                        self.start(What::Warm, None, ctx);
                    }
                    self.warm_next = false;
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
                Event::Picked(For::Export(backup), path) => {
                    self.say(saves::export(&backup, &path).map(|()| t("The zip is made.")));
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
            let (what, stopped) = (*what, work.stopped());
            self.work = None;
            match end {
                Ok(()) => {
                    match what {
                        What::Get | What::Build => {}
                        What::Shaders => self.set("shaders", "1"),
                        What::Warm => self.set("warmed", "1"),
                    }
                    self.refresh();
                    // Nothing to ask between the two.
                    if what == self.way && self.step == Step::Shaders {
                        self.start(What::Shaders, None, ctx);
                    } else {
                        self.check(ctx);
                    }
                }
                Err(_) if stopped => self.refresh(),
                Err(e) => {
                    self.failed = Some(e);
                    self.refresh();
                }
            }
        }
        // The memory and the running game, now and then.
        if self.looked.elapsed() > Duration::from_secs(2) {
            self.looked = Instant::now();
            self.free = pc::free();
            let running = win::running("victory.exe");
            if running.is_empty() && !self.running.is_empty() && self.work.is_none() && !self.checking {
                self.refresh();
                self.running.clear();
                self.check(ctx);
            }
            self.running = running;
            self.ending &= self.game_runs();
        }
        // Nothing is drawn behind the game, or in a window that nobody looks at.
        if ctx.input(|i| i.focused) {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    fn say(&mut self, what: Result<String, String>) {
        self.note = Some(what);
        self.refresh();
    }

    /// The game runs, or something of ours that uses the engine.
    fn busy(&self) -> bool {
        self.work.is_some() || self.checking || !self.running.is_empty()
    }

    /// The game runs: the engine runs and it is not for a job of ours.
    fn game_runs(&self) -> bool {
        self.work.is_none() && !self.checking && !self.running.is_empty()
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
            let new = page == Page::Updates && (self.update.is_some() || self.engine == Status::Older);
            let name = t(name);
            let means = if new { format!("{name}, {}", t("something new")) } else { name.clone() };
            if look::tab(ui, self.page == page, &name, &means, new) && self.page != page {
                self.page = page;
                self.note = None;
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
        look::announce(&match &self.note {
            Some(Ok(text)) => ui.label(strong(text)),
            Some(Err(text)) => ui.label(fault(text)),
            None => return,
        });
        ui.add_space(8.0);
    }

    /// What the pages with one hero and no place of their own for it have to say.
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
            "Translate shaders" => SHADERS,
            "Warm up the card" => WARM,
            "Build" => l("The engine is made from its source code. The processor is busy with it for a while."),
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
                    let download = state.title.starts_with("Get ");
                    let size = |n: u64| if download { format!("{} MB", n >> 20) } else { num(n) };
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
                _ => t("You can close this. It goes on where it stopped."),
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
            Step::Shaders => self.get_shaders(ui),
            Step::FirstPlay => self.first_play(ui),
            Step::Warm => self.get_warm(ui),
            Step::Ready => {}
        }
    }

    fn welcome(&mut self, ui: &mut Ui) {
        let lede = t(
            "This gets your PC ready to run your own copy of the game, then starts it. The first time takes half an hour or more, most of it waiting.",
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
            for (name, path) in
                [(l("Saves, logs and caches"), self.dirs.revictory()), (l("The engine and backups"), self.dirs.own())]
            {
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
        if ready_made() && look::quiet(ui, true, text).clicked() {
            self.way = other;
        }
    }

    fn get_engine(&mut self, ui: &mut Ui) {
        let make = self.way == What::Build;
        let disk = pc::gb(self.pc.disk_free) >= pc::DISK_GB;
        let (title, lede) = if make {
            (
                t("Make the engine"),
                t(
                    "The engine is the program that runs the game on Windows. It is made on this PC from source code at one fixed version, with this project's changes. Three free tools are needed for that.",
                ),
            )
        } else {
            (
                t("Get the engine"),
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
            let (has, needs) = (tenth(pc::gb(self.pc.disk_free)), format!("{:.0}", pc::DISK_GB));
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
                t("It downloads the source code from github.com, code libraries from crates.io, one Microsoft package from nuget.org and, if it is missing, the right version of Rust from rust-lang.org. Then it builds, which took 6 minutes on the PC it was tested on. A smaller processor needs longer. The shaders follow by themselves.")
            } else {
                t("It downloads one zip from github.com. The list of what is in it carries the owner's signature, and every file must be exactly as listed. Anything else is deleted. The shaders follow by themselves.")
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

    fn get_shaders(&mut self, ui: &mut Ui) {
        self.hero(ui, &t("Translate shaders"), &t(SHADERS), |app, ui| {
            if look::primary(ui, true, t("Translate")).clicked() {
                app.start(What::Shaders, None, ui.ctx());
            }
        });
        self.said(ui);
        section(ui, "", |ui| {
            ui.label(muted(tf(
                "This took {} on the PC it was tested on. A smaller processor needs longer.",
                &[&span(SHADERS_SECONDS)],
            )));
        });
    }

    fn first_play(&mut self, ui: &mut Ui) {
        let lede = t("The first play is slow, and that is normal. Play for 5 to 10 minutes, then close the game.");
        self.hero(ui, &t("Play for the first time"), &lede, |app, ui| app.play_button(ui));
        self.said(ui);
        self.last_run(ui);
        section(ui, &t("Good to know"), |ui| {
            ui.label(prose(t("The card's driver prepares each thing when it is first needed, so the screen can stay black for minutes and the game stutters after that.")));
            ui.add_space(8.0);
            ui.label(prose(t("This window closes while you play, as the game needs the memory. When the game ends it comes back and prepares what was used, so that the next play is smooth.")));
            ui.add_space(8.0);
            self.memory(ui);
        });
    }

    fn get_warm(&mut self, ui: &mut Ui) {
        self.hero(ui, &t("Warm up the card"), &t(WARM), |app, ui| {
            if look::primary(ui, !app.busy(), t("Warm up")).clicked() {
                app.start(What::Warm, None, ui.ctx());
            }
            if look::button(ui, true, t("Do it later")).clicked() {
                app.done("warmed");
            }
        });
        self.said(ui);
        self.last_run(ui);
        if let Some(cache) = &self.cache {
            let time = span((cache.used_missing / PIPELINES_A_SECOND).max(1));
            let text =
                tf("{} parts are left, about {} on the PC it was tested on.", &[&num(cache.used_missing), &time]);
            section(ui, "", |ui| {
                ui.label(muted(text));
            });
        }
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
        let stale = self.cache.as_ref().is_some_and(|c| !c.shaders_fresh);
        let progress = match self.saved {
            Some((_, when)) => tf("Your progress was saved {} ago.", &[&ago(when)]),
            None => t("There is no save yet. The game makes one as you play."),
        };
        let (title, lede) = match () {
            () if self.game_runs() && self.ending => (t("End the game?"), t("What was not saved in the game is lost.")),
            () if self.game_runs() => {
                let ago = self.running.iter().filter_map(|id| win::age(*id)).max().unwrap_or(0);
                (t("The game is running"), tf("victory.exe has been running for {}.", &[&span(ago)]))
            }
            () if stale => {
                let time = span(SHADERS_SECONDS);
                (
                    t("The shaders are out of date"),
                    tf("Translate them before you play. It took {} on the PC it was tested on.", &[&time]),
                )
            }
            () if self.checking => (t("Checking…"), progress),
            () => (t("Ready to play"), progress),
        };
        self.hero(ui, &title, &lede, |app, ui| {
            if !stale || app.game_runs() {
                app.play_button(ui);
            } else if look::primary(ui, !app.busy(), t("Translate shaders")).clicked() {
                app.start(What::Shaders, None, ui.ctx());
            }
        });
        self.said(ui);
        self.last_run(ui);
        if let Some(cache) = self.cache.clone() {
            section(ui, &t("Prepared"), |ui| {
                row(ui, soft(t("Shaders")), |ui| {
                    let (sign, text) =
                        if stale { (State::Doubt, t("out of date")) } else { (State::Good, t("up to date")) };
                    look::sign(ui, sign, &text);
                    ui.label(mono(text));
                });
                row(ui, soft(t("Warm-up")), |ui| {
                    if cache.used_missing > 0 && look::button(ui, !self.busy(), t("Warm up")).clicked() {
                        self.start(What::Warm, None, ui.ctx());
                    }
                    let ready = num(cache.used_total - cache.used_missing.min(cache.used_total));
                    ui.label(mono(tf("{} of {} parts ready", &[&ready, &num(cache.used_total)])));
                });
            });
        }
        section(ui, &t("How it starts"), |ui| {
            row(ui, soft(t("Intro movie")), |ui| {
                let on = self.own.is("skip_intro", "1");
                let all = [(false, t("show")), (true, t("skip"))];
                if let Some(v) = look::choice(ui, &t("Intro movie"), on, &all) {
                    self.set("skip_intro", if v { "1" } else { "0" });
                }
            });
            row(ui, soft(t("Picture")), |ui| {
                ui.label(mono(self.picture_in_words()));
            });
        });
        section(ui, &t("Your PC"), |ui| {
            let measured = self.pc.measured();
            row(ui, soft(t("Settings")), |ui| {
                ui.label(mono(if measured {
                    t("tested on this card")
                } else {
                    t("the safe ones, nobody tested this card")
                }));
            });
            if measured {
                row(ui, soft(t("Expect")), |ui| {
                    ui.label(mono(t("about 20 frames a second drawn, up to 40 shown")));
                });
            }
            self.memory(ui);
        });
    }

    fn picture_in_words(&self) -> String {
        let value = |key| self.overlay.get(key).or_else(|| settings::shared_default(key)).unwrap_or_default();
        let screen = if self.own.is("full_screen", "1") { t("full screen") } else { t("window") };
        let upscaler = if value("fsr_profile") == "off" {
            t("no upscaler")
        } else {
            format!("FSR {}", if value("fsr_version") == "4" { "4" } else { "3.1" })
        };
        let made = match value("fsr_framegen") {
            "1" => t("frame generation on"),
            _ => t("frame generation off"),
        };
        format!("{screen}, {upscaler}, {made}")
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
            ui.horizontal_wrapped(|ui| {
                self.report_button(ui);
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
            t("The game is running. Change these in its own menu (F1), or close it first.")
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
            section(ui, &t("Picture"), |ui| {
                self.own_row(ui, l("Screen"), "full_screen", "0", &[("1", l("Full screen")), ("0", l("Window"))]);
                self.own_row(
                    ui,
                    l("Console the game sees"),
                    "console",
                    "series-s",
                    &[("series-s", "Series S"), ("series-x", "Series X")],
                );
                self.own_row(
                    ui,
                    l("Detail"),
                    "quality",
                    "lower",
                    &[("lower", l("Lower")), ("console", l("Like the console"))],
                );
                ui.label(muted(t("Full screen covers the main monitor. Lower detail is one step under the console's. Series X and more detail were too slow on the tested card.")));
            });
            section(ui, &t("Frames"), |ui| {
                self.shared_row(
                    ui,
                    l("Upscaler"),
                    "fsr_profile",
                    false,
                    &[("off", l("Off")), ("performance", l("Fast")), ("balanced", l("Middle")), ("quality", l("Sharp"))],
                );
                self.shared_row(ui, l("FSR version"), "fsr_version", true, &[("3", "3.1"), ("4", "4")]);
                self.shared_row(ui, l("Frame generation"), "fsr_framegen", true, &[("0", l("Off")), ("1", l("On"))]);
                self.shared_row(
                    ui,
                    l("Frame limit"),
                    "frame_interval_ms",
                    true,
                    &[("33.333", "30"), ("25.000", "40"), ("16.667", "60"), ("0.000", l("None"))],
                );
                ui.label(muted(t("The upscaler draws a smaller picture and makes it big, which is faster. Frame generation adds a computed picture between every two drawn ones. It needs the upscaler.")));
                ui.label(muted(t("Those with F1 also change while you play, in the menu that F1 opens. The others change at the next start.")));
            });
        });
    }

    /// A setting in the launcher's own file.
    fn own_row(&mut self, ui: &mut Ui, name: &str, key: &str, usual: &str, all: &[(&'static str, &str)]) {
        let now = self.own.get(key).unwrap_or(usual).to_owned();
        if let Some(v) = setting(ui, name, &now, false, all) {
            self.set(key, v);
        }
    }

    /// A setting that the menu in the game has too. Its file is written only while no game runs.
    fn shared_row(&mut self, ui: &mut Ui, name: &str, key: &str, live: bool, all: &[(&'static str, &str)]) {
        let usual = settings::shared_default(key).unwrap_or_default();
        let now = self.overlay.get(key).unwrap_or(usual).to_owned();
        if let Some(v) = setting(ui, name, &now, live, all) {
            if win::running("victory.exe").is_empty() {
                self.set_overlay(key, v);
            } else {
                self.note = Some(Err(t("Close the game first.")));
            }
        }
    }

    fn reset(&mut self) {
        self.refresh();
        self.before_reset = Some((self.own.text.clone(), self.overlay.text.clone()));
        let mut own = self.own.text.clone();
        for (key, usual) in
            [("full_screen", "0"), ("console", "series-s"), ("quality", "lower"), ("keyboard_mouse", "1")]
        {
            own = settings::with(&own, key, usual);
        }
        let overlay = settings::with_shared(&self.overlay.text, true);
        self.write_both(&own, &overlay);
    }

    fn undo_reset(&mut self) {
        if let Some((own, overlay)) = self.before_reset.take() {
            self.write_both(&own, &overlay);
        }
    }

    fn write_both(&mut self, own: &str, overlay: &str) {
        let done = settings::write(&self.dirs.own_file(), own)
            .and_then(|()| settings::write(&self.dirs.overlay_file(), overlay));
        self.say(done.map(|()| t("Done.")).map_err(|e| e.to_string()));
    }

    // --- Controls ---------------------------------------------------------------------------------------------------

    fn controls_page(&mut self, ui: &mut Ui) {
        let lede = t(
            "A gamepad works beside keyboard and mouse. The keys cannot be changed yet, and the game's hints show a gamepad's buttons.",
        );
        self.hero(ui, &t("Controls"), &lede, |_, _| {});
        self.said(ui);
        let mouse = !self.own.is("keyboard_mouse", "0");
        section(ui, &t("How you play"), |ui| {
            let with = [("0", l("Keyboard only")), ("1", l("Keyboard and mouse"))];
            self.own_row(ui, l("Play with"), "keyboard_mouse", "1", &with);
            if mouse {
                ui.label(muted(t("F2, or the key left of 1, gives the mouse to the game. Esc and P give it back to Windows. The wheel does nothing.")));
            }
            ui.label(muted(t("F1 opens the menu in the game. That menu also uses F2, F3, F6 to F9 and F11. What each button does in this game was not checked one by one.")));
        });
        section(ui, &t("Keys"), |ui| {
            let width = (ui.available_width() - 2.0 * 16.0) / 3.0;
            let grid = egui::Grid::new("keys").num_columns(3).spacing([16.0, 10.0]);
            grid.min_row_height(22.0).min_col_width(width).max_col_width(width).show(ui, |ui| {
                for name in [l("What it does"), l("On the keyboard"), l("Gamepad")] {
                    ui.label(muted(t(name)));
                }
                ui.end_row();
                for (pad, keyboard, both, what) in KEYS {
                    ui.label(strong(t(what)));
                    ui.label(mono(t(if mouse { both } else { keyboard })));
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
            Kind::Imported => t("from a zip"),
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
                row(ui, soft(t("Build, shaders and warm-up")), |ui| {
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
            ui.label(muted(t(match self.engine {
                Status::Older => l("This launcher has a newer one."),
                _ => l("It has all the changes of this launcher."),
            })));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let make = self.way == What::Build;
                let enabled = !self.busy() && (!make || self.can_make());
                let pressed = match (self.engine, make) {
                    (Status::Older, true) => look::primary(ui, enabled, t("Make the new engine")),
                    (Status::Older, false) => look::primary(ui, enabled, t("Get the new engine")),
                    (_, true) => look::button(ui, enabled, t("Make the engine again")),
                    (_, false) => look::button(ui, enabled, t("Get the engine again")),
                };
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
        section(ui, &t("About"), |ui| {
            ui.label(prose(t("The only official download is github.com/luannzin/port-gellhorn/releases. Port Gellhorn never gives you the game. Any site, video or chat that offers it under this name is fake.")));
            ui.add_space(8.0);
            ui.label(prose(t("Free software under the GPL, version 3 or later. The engine is ReVIctory by its authors. Typefaces: Instrument Serif, Inter and Geist Mono, under the SIL Open Font License.")));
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

/// One line of settings: the name, the choices, and F1 where the menu in the game changes it too.
fn setting(ui: &mut Ui, name: &str, now: &str, live: bool, all: &[(&'static str, &str)]) -> Option<&'static str> {
    let name = t(name);
    let all: Vec<(&'static str, String)> = all.iter().map(|(v, s)| (*v, t(s))).collect();
    let current = all.iter().map(|(v, _)| *v).find(|v| *v == now).unwrap_or("");
    let mut picked = None;
    row(ui, soft(&name), |ui| {
        picked = look::choice(ui, &name, current, &all);
        if live {
            ui.add_space(8.0);
            look::key(ui, "F1", &t("also changes while you play"));
        }
    });
    picked
}

/// The tables of victory-hle's gameinput.rs: gamepad, keyboard alone, keyboard and mouse, what it is for.
const KEYS: [(&str, &str, &str, &str); 18] = [
    (l("Left stick"), "W A S D", "W A S D", l("Walk, steer")),
    (l("Right stick"), "I J K L", l("Mouse, I J K L"), l("Camera")),
    ("RT", "C", l("Left mouse button"), l("Shoot, attack, gas")),
    ("LT", "Z", l("Right mouse button"), l("Aim, brake, reverse")),
    ("A", "Enter", "Shift, Enter", l("Sprint, confirm")),
    ("B", "Backspace", "R, Backspace", l("Reload, melee, back")),
    ("X", "X", l("Space, X"), l("Jump, climb")),
    ("Y", "Y", "F", l("Enter or leave a vehicle")),
    ("LB", "Q", "Tab", l("Weapon wheel")),
    ("RB", "E", "Q", l("Cover, handbrake")),
    (l("Press left stick"), "F", "Ctrl", l("Crouch, horn")),
    (l("Press right stick"), "H", l("C, H, Caps Lock, middle button"), l("Look behind, special")),
    (l("D-pad up"), l("Up arrow"), l("Up arrow, M"), l("Phone")),
    (l("D-pad down"), l("Down arrow"), l("Down arrow, Z"), l("Minimap, character wheel")),
    (l("D-pad left"), l("Left arrow"), l("Left arrow, G"), l("Throw")),
    (l("D-pad right"), l("Right arrow"), l("Right arrow, E"), l("Interact, talk")),
    ("Menu", "Esc", "Esc, P", l("Pause, map")),
    ("View", "Tab", "V", l("Camera view")),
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
        let cache = |fresh, used_total, used_missing| Cache { shaders_fresh: fresh, used_total, used_missing };
        let mut own = String::new();
        let step = |own: &str, game, engine, cache: Option<Cache>| next_step(own, game, engine, cache.as_ref());
        assert_eq!(step(&own, false, false, None), Step::Welcome);
        own.push_str("welcome=1\n");
        assert_eq!(step(&own, false, false, None), Step::Pc);
        own.push_str("pc=1\n");
        assert_eq!(step(&own, false, false, None), Step::Game);
        assert_eq!(step(&own, true, false, None), Step::Engine);
        assert_eq!(step(&own, true, true, None), Step::Shaders);
        own.push_str("shaders=1\n");
        assert_eq!(step(&own, true, true, None), Step::FirstPlay);
        own.push_str("played=1\n");
        assert_eq!(step(&own, true, true, None), Step::Warm);
        own.push_str("warmed=1\n");
        assert_eq!(step(&own, true, true, None), Step::Ready);
        // A PC that has it all already is asked nothing it need not be.
        let other = "welcome=1\npc=1\n";
        assert_eq!(step(other, true, true, Some(cache(true, 83_602, 0))), Step::Ready);
        assert_eq!(step(other, true, true, Some(cache(true, 83_602, 23))), Step::Warm);
        assert_eq!(step(other, true, true, Some(cache(true, 0, 0))), Step::FirstPlay);
        // Ready stays ready, unless the game or the engine is gone.
        let ready = "welcome=1\npc=1\nready=1\n";
        assert_eq!(step(ready, true, true, Some(cache(false, 10, 10))), Step::Ready);
        assert_eq!(step(ready, false, true, None), Step::Game);
        assert_eq!(step(ready, true, false, None), Step::Engine);
    }
}
