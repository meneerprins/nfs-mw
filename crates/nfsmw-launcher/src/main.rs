//! The launcher: finds the player's own game files, sets what matters before the first start, keeps the mods, looks for updates and
//! starts the game (docs/launcher.md). It is a program of its own beside `nfsmw`, so it opens at once and still opens when the game does
//! not.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actions;
mod app;
mod choices;
mod config;
mod game_files;
mod import;
mod job;
mod library;
mod mod_files;
mod order;
mod pad;
mod paths;
mod play;
mod safe_path;
mod shot;
mod ui;
mod updates;

use eframe::egui::{ViewportBuilder, vec2};

fn main() -> anyhow::Result<()> {
    let shot = shot::Shot::from_arguments(std::env::args().skip(1))?;
    let Some(paths) = paths::Paths::find() else { anyhow::bail!("this system has no folder for settings") };
    let window = ViewportBuilder::default()
        .with_title("Most Wanted Launcher")
        .with_icon(ui::art::icon())
        .with_decorations(false)
        .with_min_inner_size(vec2(1080.0, 680.0))
        .with_inner_size(vec2(1280.0, 760.0));
    let (window, centered) = match &shot {
        Some(shot) => (shot.window(window), false),
        None => (window, true),
    };
    let options = eframe::NativeOptions { viewport: window, centered, ..Default::default() };
    let run = eframe::run_native(
        "nfsmw-launcher",
        options,
        Box::new(move |created| Ok(Box::new(app::App::new(&created.egui_ctx, paths, shot)))),
    );
    run.map_err(|error| anyhow::anyhow!("the window did not open: {error}"))
}
