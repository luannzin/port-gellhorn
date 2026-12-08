//! Port Gellhorn launcher: gets a PC ready for the port, keeps its settings and saves, starts the game and is gone
//! while it runs. launcher\README.md says what each part does.

#![windows_subsystem = "windows"]

mod cache;
mod engine;
mod i18n;
mod look;
mod mark;
mod net;
mod nvidia;
mod pc;
mod play;
mod report;
mod saves;
mod scene;
mod settings;
mod ui;
mod update;
mod win;
mod work;

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use eframe::egui;

use settings::{Dirs, File};

/// The smallest window. A player who has zoomed in to 200 % sees a window of 960 as one of 480.
const MIN: (f32, f32) = (480.0, 420.0);

fn main() -> eframe::Result {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    if has("--version") {
        win::use_terminal();
        let hash = std::env::current_exe().and_then(|exe| net::sha256(&exe)).unwrap_or_default();
        println!("port-gellhorn {} {hash}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    // Another folder in the place of %LOCALAPPDATA%, so that a test touches nothing of the player's.
    let home = args.iter().position(|a| a == "--home").and_then(|i| args.get(i + 1)).cloned();
    let local = home.or_else(|| std::env::var_os("LOCALAPPDATA")).map(PathBuf::from).expect("no LOCALAPPDATA");
    let dirs = Dirs { local };
    if has("--wait") {
        wait(&dirs);
        return Ok(());
    }

    let name = format!("port-gellhorn-window-{}", dirs.local.display()).replace('\\', "/");
    // After an update the old window may need a moment to go.
    let mut tries = if has("--after-update") { 50 } else { 1 };
    while !win::first_with(&name) {
        tries -= 1;
        if tries == 0 {
            win::show_window(ui::TITLE);
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    update::clean_up(&dirs);
    // For pictures of whole pages, and of the smallest window.
    let height = if has("--shots") { 1000.0 } else { 700.0 };
    let width = if has("--narrow") { MIN.0 } else { 960.0 };
    let icon = egui::IconData { rgba: mark::mark(), width: 32, height: 32 };
    let viewport = egui::ViewportBuilder::default()
        .with_title(ui::TITLE)
        .with_app_id("port-gellhorn")
        .with_inner_size([width, height])
        .with_min_inner_size(MIN)
        .with_icon(icon);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    let after_game = has("--after-game");
    eframe::run_native(
        ui::TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, dirs, after_game)))),
    )
}

/// The small process that stays while the game runs. It has no window.
fn wait(dirs: &Dirs) {
    if !win::first_with("port-gellhorn-wait") {
        return;
    }
    i18n::set(File::open(dirs.own_file()).get("lang"));
    if let Err(e) = play::run_game(dirs) {
        let _ = File::open(dirs.own_file()).set("last_error", &e);
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--after-game").arg("--home").arg(&dirs.local).spawn();
    }
}
